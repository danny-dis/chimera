"""Live owned-socket fixtures, not inventory product or hostile-process isolation."""
import importlib
import os
from pathlib import Path
import tempfile
import unittest

from task_app_grader.service import Server

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = '''import json, socket, subprocess, sys, time
host = {host!r}
extra = {extra!r}
delegate = {delegate!r}
if delegate and '--child' not in sys.argv:
    subprocess.Popen([sys.executable, '-S', '-E', '-B', __file__, '--child'])
else:
    listener = socket.socket()
    listener.bind((host, 0))
    listener.listen()
    if extra:
        other = socket.socket()
        other.bind(('0.0.0.0', 0))
        other.listen()
    print(json.dumps(dict(host='127.0.0.1', port=listener.getsockname()[1])), flush=True)
time.sleep(60)
'''


class ListenerOracleTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR'))
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        self.app = self.root / 'app'
        self.app.mkdir()
        self.python = Path(os.environ['INVENTORY_APP_PYTHON'])

    def server(self, host='127.0.0.1', extra=False, delegate=False):
        (self.app / 'server.py').write_text(FIXTURE.format(host=host, extra=extra,
                                                       delegate=delegate), encoding='utf-8')
        return Server(self.app, self.python, self.root / 'unused.db', self.root / 'service')

    def oracle(self):
        self.assertTrue((ROOT / 'scripts/inventory_grader/listeners.py').is_file(),
                        'independent owned-listener oracle is missing')
        return importlib.import_module('inventory_grader.listeners')

    def test_literal_loopback_is_observed_on_the_owned_process(self):
        oracle = self.oracle()
        server = self.server()
        with server as url:
            rows = oracle.verify_listeners(server.owner, url)
            self.assertTrue(rows)
            self.assertTrue(all(row['host'] == '127.0.0.1' for row in rows))
            self.assertIn(server.owner.process.pid, {row['pid'] for row in rows})


    def test_owned_child_listener_is_not_mistaken_for_missing_root_listener(self):
        oracle = self.oracle()
        server = self.server(delegate=True)
        with server as url:
            rows = oracle.verify_listeners(server.owner, url)
            self.assertTrue(rows)
            self.assertNotIn(server.owner.process.pid, {row['pid'] for row in rows})
            self.assertTrue(all(row['host'] == '127.0.0.1' for row in rows))

    def test_wildcard_primary_is_rejected_despite_loopback_announcement(self):
        from inventory_grader.api import OracleFailure
        oracle = self.oracle()
        server = self.server(host='0.0.0.0')
        with server as url:
            with self.assertRaises(OracleFailure) as caught:
                oracle.verify_listeners(server.owner, url)
            self.assertEqual(caught.exception.check, 'service-binding')
            self.assertEqual(caught.exception.status, 'application_failure')

    def test_additional_wildcard_listener_is_not_hidden_by_valid_primary(self):
        from inventory_grader.api import OracleFailure
        oracle = self.oracle()
        server = self.server(extra=True)
        with server as url:
            with self.assertRaises(OracleFailure) as caught:
                oracle.verify_listeners(server.owner, url)
            self.assertEqual(caught.exception.check, 'service-binding')
            self.assertEqual(caught.exception.status, 'application_failure')

    def test_unrelated_live_listener_is_not_credited_to_the_owned_service(self):
        import socket
        from inventory_grader.api import OracleFailure
        oracle = self.oracle()
        server = self.server()
        with socket.socket() as foreign:
            foreign.bind(('127.0.0.1', 0))
            foreign.listen()
            url = 'http://127.0.0.1:' + str(foreign.getsockname()[1])
            with server:
                with self.assertRaises(OracleFailure) as caught:
                    oracle.verify_listeners(server.owner, url)
                self.assertEqual(caught.exception.check, 'service-listener-ownership')
                self.assertEqual(caught.exception.status, 'infrastructure_failure')

    def test_exited_owner_and_unavailable_os_measurement_are_infrastructure(self):
        from unittest.mock import patch
        from inventory_grader.api import OracleFailure
        oracle = self.oracle()
        server = self.server()
        with server as url:
            with patch.object(oracle.psutil, 'Process', side_effect=oracle.psutil.AccessDenied()):
                with self.assertRaises(OracleFailure) as caught:
                    oracle.verify_listeners(server.owner, url)
                self.assertEqual(caught.exception.status, 'infrastructure_failure')
            with patch.object(oracle.psutil, 'Process', side_effect=TypeError('oracle defect')):
                with self.assertRaises(TypeError):
                    oracle.verify_listeners(server.owner, url)
        with self.assertRaises(OracleFailure) as caught:
            oracle.verify_listeners(server.owner, url)
        self.assertEqual(caught.exception.status, 'infrastructure_failure')

    def test_invalid_url_is_rejected_before_accessing_the_owner(self):
        from inventory_grader.api import OracleFailure
        oracle = self.oracle()
        with self.assertRaises(OracleFailure) as caught:
            oracle.verify_listeners(object(), 'http://localhost:80')
        self.assertEqual(caught.exception.check, 'oracle-configuration')
        self.assertEqual(caught.exception.status, 'infrastructure_failure')


if __name__ == '__main__':
    unittest.main()
