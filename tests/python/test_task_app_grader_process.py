"""Narrow live Windows tests; every launched process is an owned Python fixture."""
import ctypes
import json
from pathlib import Path
import queue
import subprocess
import sys
import threading
import unittest
from unittest.mock import patch

ROOT_PATH = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT_PATH / 'scripts'))
from task_app_grader.owned_process import OwnedProcess

HERE = Path(__file__).resolve().parent
CHILD = """
import http.server, json, os
server = http.server.HTTPServer(('127.0.0.1', 0), http.server.BaseHTTPRequestHandler)
print(json.dumps({'pid': os.getpid(), 'port': server.server_port}), flush=True)
server.serve_forever()
"""
ROOT = """
import subprocess, sys, time
subprocess.Popen([sys.executable, '-u', '-c', sys.argv[1]])
if sys.argv[2] == 'wait':
    time.sleep(120)
"""


@unittest.skipUnless(sys.platform == 'win32', 'actual Windows job tests')
class OwnedProcessTests(unittest.TestCase):
    def launch(self, mode):
        owned = OwnedProcess([sys.executable, '-u', '-c', ROOT, CHILD, mode], HERE)
        self.addCleanup(owned.stop)
        lines = queue.Queue()
        def drain(stream, report=False):
            with stream:
                for line in iter(stream.readline, b''):
                    if report:
                        lines.put(line)
        for stream, report in ((owned.process.stdout, True), (owned.process.stderr, False)):
            threading.Thread(target=drain, args=(stream, report), daemon=True).start()
        record = json.loads(lines.get(timeout=8))
        self.assertGreater(record['port'], 0)
        kernel = ctypes.WinDLL('kernel32', use_last_error=True)
        kernel.OpenProcess.argtypes = [ctypes.c_uint32, ctypes.c_int, ctypes.c_uint32]
        kernel.OpenProcess.restype = ctypes.c_void_p
        kernel.WaitForSingleObject.argtypes = [ctypes.c_void_p, ctypes.c_uint32]
        kernel.WaitForSingleObject.restype = ctypes.c_uint32
        kernel.CloseHandle.argtypes = [ctypes.c_void_p]
        kernel.IsProcessInJob.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_int)]
        kernel.IsProcessInJob.restype = ctypes.c_int
        handle = kernel.OpenProcess(0x100000 | 0x1000, False, record['pid'])
        self.assertTrue(handle, 'open exact child PID reported by owned stdout')
        self.addCleanup(kernel.CloseHandle, handle)
        self.assertEqual(kernel.WaitForSingleObject(handle, 0), 258)
        member = ctypes.c_int()
        self.assertTrue(kernel.IsProcessInJob(handle, owned._job.handle, ctypes.byref(member)))
        self.assertEqual(member.value, 1, 'reported child belongs to this exact owned job')
        print(f'PROVENANCE root={owned.process.pid} child={record["pid"]} port={record["port"]} mode={mode}', flush=True)
        return owned, kernel, handle

    def verify_stop(self, owned, kernel, handle):
        result = owned.stop(timeout=8)
        self.assertIs(result['owned_tree_stopped'], True)
        self.assertIsInstance(result['returncode'], int)
        self.assertEqual(kernel.WaitForSingleObject(handle, 8000), 0)
        self.assertIs(owned.stop(), result)
        self.assertEqual(owned.process.poll(), result['returncode'])
        print(f'CLEANUP {result}', flush=True)

    def test_running_root_and_serving_child(self):
        owned, kernel, handle = self.launch('wait')
        self.assertIsNone(owned.process.poll())
        self.verify_stop(owned, kernel, handle)

    def test_exited_root_still_stops_serving_child(self):
        owned, kernel, handle = self.launch('exit')
        self.assertEqual(owned.process.wait(timeout=8), 0)
        self.assertEqual(kernel.WaitForSingleObject(handle, 0), 258)
        self.verify_stop(owned, kernel, handle)

    def test_assignment_failure_never_executes_child_code(self):
        from task_app_grader import owned_process as module
        captured = []
        def reject(job, process):
            captured.append(process)
            raise OSError('injected assignment failure')
        with patch.object(module._WindowsJob, 'assign', reject):
            with self.assertRaises(RuntimeError):
                OwnedProcess([sys.executable, '-c', 'raise SystemExit(77)'], HERE)
        self.assertEqual(len(captured), 1)
        self.assertIsInstance(captured[0].poll(), int)
        self.assertNotEqual(captured[0].returncode, 77)

    def test_explicit_environment_is_forwarded_without_controller_inheritance(self):
        import os
        environment = {'C05_ALLOWED': 'yes', 'SystemRoot': os.environ['SystemRoot']}
        code = "import os; print(os.getenv('C05_ALLOWED')); print(os.getenv('C05_CONTROLLER_ONLY', 'absent'))"
        with patch.dict(os.environ, {'C05_CONTROLLER_ONLY': 'synthetic-not-a-secret'}):
            owned = OwnedProcess([sys.executable, '-c', code], HERE, env=environment)
        self.addCleanup(owned.stop)
        stdout, stderr = owned.process.communicate(timeout=8)
        self.assertEqual(stdout.splitlines(), [b'yes', b'absent'])
        self.assertEqual(stderr, b'')
        self.assertEqual(owned.stop()['returncode'], 0)

    def test_query_failure_never_returns_cleanup_proof(self):
        owned = OwnedProcess([sys.executable, '-c', 'import time; time.sleep(120)'],
                             HERE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        with patch.object(owned._job, 'wait_empty', side_effect=OSError('injected query failure')):
            with self.assertRaises(RuntimeError):
                owned.stop()
        self.assertIsNone(owned._result)
        owned.process.wait(timeout=8)
        owned._close_reaped_handle()
        with self.assertRaises(RuntimeError):
            owned.stop()

    def test_invalid_timeout_leaves_owned_process_stoppable(self):
        owned, kernel, handle = self.launch('wait')
        with self.assertRaises(RuntimeError):
            owned.stop(timeout=float('nan'))
        self.verify_stop(owned, kernel, handle)


if __name__ == '__main__':
    unittest.main(verbosity=2)
