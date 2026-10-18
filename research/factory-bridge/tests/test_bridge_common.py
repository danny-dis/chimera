"""Offline bridge I/O contracts; no model or native Research execution."""
import math
import os
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import bridge_common as b


class JsonTests(unittest.TestCase):
    def test_canonical_preserves_json_types_and_sorted_utf8(self):
        value = {"z": [True, None, 1, 1.0], "é": "日本", "a": False}
        self.assertEqual(b.canonical(value), '{"a":false,"z":[true,null,1,1.0],"é":"日本"}'.encode())
        self.assertEqual(b.parse_json(b.canonical(value)), value)
        self.assertNotEqual(b.canonical(1), b.canonical(1.0))
        for bad in ({1: "coerced"}, (1, 2), float("nan"), float("inf"), "\ud800"):
            with self.subTest(bad=repr(bad)), self.assertRaises(b.BridgeError):
                b.canonical(bad)
        with self.assertRaises(b.BridgeError):
            b.require(False, "rejected")

    def test_strict_json_rejects_duplicates_nonfinite_depth_cardinality(self):
        for raw in (b'{"a":1,"a":2}', b'NaN', b'Infinity', b'1e999', b'"\xff"',
                    b'[' * 70 + b'0' + b']' * 70,
                    b'[' + b'0,' * 100001 + b'0]', b'{"a":1} trailing'):
            with self.subTest(raw=raw[:40]), self.assertRaises(b.BridgeError):
                b.parse_json(raw)


class FileTests(unittest.TestCase):
    def test_large_sparse_binary_pin_streams_beyond_json_limit_and_detects_drift(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = Path(tmp) / 'large.exe'
            with binary.open('wb') as stream:
                stream.seek(25 * 1024 * 1024)
                stream.write(b'end')
            pin = b.file_pin(binary)
            self.assertEqual(pin['byte_len'], 25 * 1024 * 1024 + 3)
            self.assertEqual(b.check_pin(pin), binary)
            with self.assertRaises(b.BridgeError):
                b.read_bytes(binary)
            with binary.open('r+b') as stream:
                stream.seek(0)
                stream.write(b'X')
            with self.assertRaises(b.BridgeError):
                b.check_pin(pin)

    def test_pin_rejects_over_separate_bound_without_reading_gigabytes(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = Path(tmp) / 'oversized.exe'
            from unittest.mock import patch
            binary.write_bytes(b'X' * 101)
            with patch.object(b, 'MAX_PIN_BYTES', 100, create=True):
                with self.assertRaises(b.BridgeError):
                    b.file_pin(binary)

    def test_exclusive_files_bounded_reads_and_pins(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "value.json"
            b.new_json(path, {"n": 1})
            self.assertEqual(b.read_json(path), {"n": 1})
            self.assertEqual(b.read_bytes(path, 7), b'{"n":1}')
            pin = b.file_pin(path)
            self.assertEqual(set(pin), {"path", "sha256", "byte_len"})
            self.assertEqual(pin["sha256"], b.sha256(b'{"n":1}'))
            self.assertRegex(pin["sha256"], r'^sha256:[0-9a-f]{64}$')
            self.assertEqual(b.check_pin(pin), path)
            for operation in (lambda: b.read_bytes(path, 6), lambda: b.read_bytes(Path(tmp)),
                              lambda: b.new_bytes(path, b"replace")):
                with self.assertRaises(b.BridgeError):
                    operation()
            for malformed in ({**pin, "other": 1}, {**pin, "byte_len": True},
                              {**pin, "sha256": pin["sha256"].upper()}, {**pin, "path": "relative"}):
                with self.assertRaises(b.BridgeError):
                    b.check_pin(malformed)
            path.write_bytes(b'{"n":2}')
            with self.assertRaises(b.BridgeError):
                b.check_pin(pin)

    def test_safe_path_rejects_unsafe_forms_and_checks_future_ancestry(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            future = root / "not-yet" / "child"
            self.assertEqual(b.safe_path(future), future)
            with self.assertRaises(b.BridgeError):
                b.safe_path(future, must_exist=True)
            (root / "file").write_bytes(b"x")
            for path in ("relative", "C:relative", r"\\\\server\\share\\x", r"\\\\?\\C:\\x",
                         str(root / "x:stream"), str(root / "trailing."), str(root / "NUL.txt"),
                         str(root / "file" / "child"), str(root / ".." / "escape")):
                with self.subTest(path=path), self.assertRaises(b.BridgeError):
                    b.safe_path(path)

    @unittest.skipUnless(os.name == "nt", "Windows junction qualification")
    def test_windows_junction_ancestor_is_rejected(self):
        import subprocess
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "real").mkdir()
            result = subprocess.run(["cmd.exe", "/d", "/c", "mklink", "/J",
                                     str(root / "link"), str(root / "real")], capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            with self.assertRaises(b.BridgeError):
                b.safe_path(root / "link" / "future")


class CaptureTests(unittest.TestCase):
    def test_literal_dual_pipe_capture_has_intent_receipt_and_minimal_env(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "operation"
            os.environ["OPENAI_API_KEY"] = "never-forward-this"
            result = b.capture([sys.executable, "-c", "import os,sys; print(os.getenv('OPENAI_API_KEY')); print('err',file=sys.stderr)"], out, 10)
            self.assertEqual(result["exit_code"], 0)
            self.assertEqual(result["stdout"].strip(), b"None")
            self.assertEqual(result["stderr"].strip(), b"err")
            self.assertFalse(result["unknown_effect"])
            receipt = b.read_json(out / "process.json")
            self.assertEqual(receipt["stdout"]["sha256"], b.sha256(result["stdout"]))
            self.assertEqual(b.read_bytes(out / "stdout.bin"), result["stdout"])
            self.assertTrue((out / "intent.json").is_file())
            with self.assertRaises(b.BridgeError):
                b.capture([sys.executable, "-c", "pass"], out, 10)

    def test_overflow_retains_bounded_both_streams_without_success(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "overflow"
            result = b.capture([sys.executable, "-c", "import os; os.write(2,b'E'*8000); os.write(1,b'O'*8000)"], out, 10, limit=1024)
            self.assertTrue(result["unknown_effect"])
            self.assertTrue(result["output_limit_exceeded"])
            for name in ("stdout", "stderr"):
                self.assertLessEqual(len(result[name]), 1024)
                self.assertEqual(b.read_bytes(out / (name + ".bin")), result[name])
            self.assertFalse(b.read_json(out / "process.json")["valid"])

    def test_timeout_attempts_cancel_and_retains_early_evidence(self):
        with tempfile.TemporaryDirectory() as tmp:
            out, cancelled = Path(tmp) / "timeout", []
            result = b.capture([sys.executable, "-u", "-c", "import time; print('early'); time.sleep(30)"], out, 3, cancel=lambda: cancelled.append(True))
            self.assertTrue(result["timed_out"])
            self.assertTrue(result["unknown_effect"])
            self.assertEqual(cancelled, [True])
            self.assertIn(b"early", b.read_bytes(out / "stdout.bin"))
            self.assertFalse(b.read_json(out / "process.json")["descendants_stopped"])

    def test_spawn_failure_still_retains_terminal_receipt(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "spawn"
            with self.assertRaises(b.BridgeError):
                b.capture([str(Path(tmp) / "not-a-program.exe")], out, 1)
            receipt = b.read_json(out / "process.json")
            self.assertIsNone(receipt["exit_code"])
            self.assertFalse(receipt["valid"])
            self.assertEqual(b.read_bytes(out / "stderr.bin"), b"")


class CaptureInterruptionTests(unittest.TestCase):
    def test_interrupt_during_spawn_attempts_cancel_and_records_unknown_effect(self):
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as tmp:
            out, cancelled = Path(tmp) / 'spawn-interrupted', []
            with patch.object(b.subprocess, 'Popen', side_effect=KeyboardInterrupt):
                with self.assertRaises(b.BridgeError):
                    b.capture([sys.executable, '-c', 'pass'], out, 10, cancel=lambda: cancelled.append(True))
            self.assertEqual(cancelled, [True])
            receipt = b.read_json(out / 'process.json')
            self.assertTrue(receipt['interrupted'])
            self.assertTrue(receipt['unknown_effect'])
            self.assertFalse(receipt['valid'])
            self.assertEqual(b.read_bytes(out / 'stdout.bin'), b'')

    def test_interrupt_after_spawn_preserves_receipt_and_failed_cancel(self):
        from unittest.mock import patch
        def cancel():
            raise RuntimeError('synthetic cancellation error')
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / 'interrupted'
            with patch.object(b.time, 'sleep', side_effect=KeyboardInterrupt):
                with self.assertRaises(b.BridgeError):
                    b.capture([sys.executable, '-c', 'import time; time.sleep(30)'], out, 10, cancel=cancel)
            receipt = b.read_json(out / 'process.json')
            self.assertTrue(receipt['interrupted'])
            self.assertTrue(receipt['unknown_effect'])
            self.assertIn('synthetic cancellation error', receipt['cancel']['error'])


if __name__ == "__main__":
    unittest.main()
