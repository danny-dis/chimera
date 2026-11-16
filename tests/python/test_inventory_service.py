"""Small service seam checks; process fixtures below are synthetic, not an app."""
import importlib
import importlib.util
from contextlib import closing
import json
import os
from pathlib import Path
import socket
import sqlite3
import tempfile
import unittest

from task_app_grader.protocol import Failure, endpoint
from task_app_grader.service import Server


class ServiceConstructorTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix='ivs-', dir=os.environ['TMPDIR'])
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.output = self.root / 'logs'
        self.args = (self.root / 'app', Path('unused-python'), self.root / 'data.db', self.output)

    def test_legacy_constructor_keeps_ephemeral_port_and_task_parser(self):
        service = Server(*self.args)
        self.assertEqual(service.port, 0)
        self.assertIs(service.endpoint_parser, endpoint)
        self.assertIsNone(service.owner)
        self.assertFalse(self.output.exists())

    def test_explicit_port_and_parser_are_injected_without_output(self):
        parser = lambda line: 'http://127.0.0.1:12345'
        for port in (0, 1, 12345, 65535):
            with self.subTest(port=port):
                service = Server(*self.args, port=port, endpoint_parser=parser)
                self.assertEqual(service.port, port)
                self.assertIs(service.endpoint_parser, parser)
        self.assertFalse(self.output.exists())

    def test_invalid_port_refused_before_output_creation(self):
        for port in (True, False, -1, 65536, '80', 80.0, None):
            with self.subTest(port=port):
                with self.assertRaises(Failure) as caught:
                    Server(*self.args, port=port)
                self.assertEqual(caught.exception.status, 'infrastructure_failure')
                self.assertFalse(self.output.exists())

    def test_noncallable_parser_refused_before_output_creation(self):
        for parser in (None, 'endpoint', 42):
            with self.subTest(parser=parser):
                with self.assertRaises(Failure) as caught:
                    Server(*self.args, endpoint_parser=parser)
                self.assertEqual(caught.exception.status, 'infrastructure_failure')
                self.assertFalse(self.output.exists())


class InventoryParserTests(unittest.TestCase):
    def adapter(self):
        self.assertIsNotNone(importlib.util.find_spec('inventory_grader.service'),
                             'inventory service adapter is missing')
        return importlib.import_module('inventory_grader.service')

    def test_valid_extra_fields_and_port_boundaries_are_allowed(self):
        parser = self.adapter().inventory_endpoint
        for port in (1, 54321, 65535):
            line = ('{"host":"127.0.0.1","port":%d,"ready":true,"meta":{"x":1}}\n' % port).encode()
            self.assertEqual(parser(line), 'http://127.0.0.1:' + str(port))

    def test_invalid_types_hosts_ports_duplicate_and_malformed_json(self):
        from inventory_grader.api import OracleFailure
        parser = self.adapter().inventory_endpoint
        for line in (b'{}', b'[]', b'null', b'{', b'\xff',
                     b'{"host":"localhost","port":80}', b'{"host":"0.0.0.0","port":80}',
                     b'{"host":"::1","port":80}', b'{"host":"127.0.0.1","port":true}',
                     b'{"host":"127.0.0.1","port":"80"}', b'{"host":"127.0.0.1","port":80.0}',
                     b'{"host":"127.0.0.1","port":0}', b'{"host":"127.0.0.1","port":65536}',
                     b'{"host":"127.0.0.1","port":80,"port":81}',
                     b'{"host":"bad","host":"127.0.0.1","port":80}',
                     b'{"host":"127.0.0.1","port":80,"extra":{"x":1,"x":2}}',
                     b'{"host":"127.0.0.1","port":80,"extra":NaN}',
                     b'{"host":"127.0.0.1","port":80,"extra":1e999}'):
            with self.subTest(line=line), self.assertRaises(OracleFailure) as caught:
                parser(line)
            self.assertEqual(caught.exception.check, 'startup-protocol')
            self.assertEqual(caught.exception.status, 'application_failure')

    def test_default_task_parser_still_rejects_inventory_extra_fields(self):
        with self.assertRaises(Failure):
            endpoint(b'{"host":"127.0.0.1","port":80,"ready":true}')

    def test_adapter_composes_real_lifetime_without_creating_output(self):
        module = self.adapter()
        output = Path(os.environ['TMPDIR']) / 'must-not-create-inventory-logs'
        service = module.InventoryService(Path('app'), Path('python'), Path('requested.db'), output, port=12345)
        self.assertIsInstance(service.server, Server)
        self.assertEqual(service.server.port, 12345)
        self.assertIs(service.server.endpoint_parser, module.inventory_endpoint)
        self.assertEqual(service.server.db, Path('requested.db'))
        self.assertIsNone(service.server.owner)


SYNTHETIC_SERVER = '''import argparse, json, socket, sqlite3, sys, time
mode, announced = MODE_REPR, ANNOUNCED_REPR
parser = argparse.ArgumentParser()
parser.add_argument('--port', type=int, required=True)
parser.add_argument('--db', required=True)
args = parser.parse_args()
if mode == 'early-exit':
    raise SystemExit(23)
if mode in ('oversized', 'incomplete'):
    sys.stdout.buffer.write(b'x' * 1025 + b'\\n' if mode == 'oversized' else b'{}')
    sys.stdout.buffer.flush()
    raise SystemExit(0)
listener = socket.socket()
listener.bind(('0.0.0.0' if mode == 'wildcard' else '127.0.0.1', args.port))
listener.listen()
port = listener.getsockname()[1]
connection = sqlite3.connect(args.db)
connection.execute('CREATE TABLE fixture_input (db TEXT, port INTEGER)')
connection.execute('INSERT INTO fixture_input VALUES (?, ?)', (args.db, args.port))
connection.commit()
connection.close()
if mode == 'wrong-port':
    port = port % 65535 + 1
if mode == 'false-announcement':
    port = announced
print(json.dumps(dict(host='127.0.0.1', port=port, fixture=True)), flush=True)
if mode in ('stdout-overflow', 'stderr-overflow'):
    stream = sys.stdout.buffer if mode == 'stdout-overflow' else sys.stderr.buffer
    stream.write(b'x' * 300000)
    stream.flush()
time.sleep(60)
'''


class ServiceProcessTests(unittest.TestCase):
    """Queued real owned-process checks; never run in the light-only slot."""
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix='ivp-', dir=os.environ['TMPDIR'])
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        self.app = self.root / 'app'
        self.app.mkdir()
        self.python = Path(os.environ['INVENTORY_APP_PYTHON']).resolve(strict=True)

    def service(self, mode='good', port=0, announced=0):
        from inventory_grader.service import InventoryService
        source = SYNTHETIC_SERVER.replace('MODE_REPR', repr(mode)).replace('ANNOUNCED_REPR', repr(announced))
        (self.app / 'server.py').write_text(source, encoding='utf-8')
        return InventoryService(self.app, self.python, self.root / 'actual.db', self.root / mode, port=port)

    def free_port(self):
        with socket.socket() as listener:
            listener.bind(('127.0.0.1', 0))
            return listener.getsockname()[1]

    def stopped(self, service):
        server = service.server
        self.assertIsNotNone(server.owner.process.poll())
        self.assertFalse(any(thread.is_alive() for thread in server.threads))
        receipt = json.loads((server.output / 'lifecycle.json').read_bytes())
        self.assertIs(receipt['owned_process_result']['owned_tree_stopped'], True)
        self.assertIs(receipt['log_pipes_complete'], True)
        self.assertEqual(receipt['reader_errors'], [])
        for name in ('stdout', 'stderr'):
            self.assertLessEqual((server.output / (name + '.bin')).stat().st_size, 262144)
        return receipt

    def successful(self, port):
        service = self.service(port=port)
        with service as url:
            self.assertTrue(service.listeners)
            self.assertTrue(all(row['host'] == '127.0.0.1' for row in service.listeners))
            actual_port = int(url.rsplit(':', 1)[1])
            if port:
                self.assertEqual(actual_port, port)
            intent = json.loads((service.server.output / 'intent.json').read_bytes())
            self.assertEqual(intent['command'][-4:], ['--port', str(port), '--db', str(self.root / 'actual.db')])
            with closing(sqlite3.connect(self.root / 'actual.db')) as database:
                self.assertEqual(database.execute('SELECT db, port FROM fixture_input').fetchall(),
                                 [(str(self.root / 'actual.db'), port)])
            self.assertFalse((self.app / 'actual.db').exists())
        self.assertFalse(self.stopped(service)['output_limit_exceeded'])

    def test_ephemeral_port_requested_db_and_successful_stop(self):
        self.successful(0)

    def test_explicit_port_requested_db_and_successful_stop(self):
        self.successful(self.free_port())

    def test_wrong_announced_port_is_rejected_and_stopped(self):
        service = self.service('wrong-port', port=self.free_port())
        with self.assertRaises(Failure) as caught:
            with service:
                self.fail('wrong announced port accepted')
        self.assertEqual(caught.exception.check, 'startup-protocol')
        self.assertEqual(caught.exception.status, 'application_failure')
        self.stopped(service)

    def test_foreign_listener_is_not_credited_and_underlying_service_stops(self):
        from inventory_grader.api import OracleFailure
        with socket.socket() as foreign:
            foreign.bind(('127.0.0.1', 0))
            foreign.listen()
            service = self.service('false-announcement', announced=foreign.getsockname()[1])
            with self.assertRaises(OracleFailure) as caught:
                with service:
                    self.fail('false announcement accepted')
            self.assertEqual(caught.exception.check, 'service-listener-ownership')
            self.assertEqual(caught.exception.status, 'infrastructure_failure')
            self.stopped(service)
            self.assertNotEqual(foreign.fileno(), -1)

    def test_wildcard_failure_keeps_application_status_and_stops(self):
        from inventory_grader.api import OracleFailure
        service = self.service('wildcard')
        with self.assertRaises(OracleFailure) as caught:
            with service:
                self.fail('wildcard binding accepted')
        self.assertEqual(caught.exception.check, 'service-binding')
        self.assertEqual(caught.exception.status, 'application_failure')
        self.stopped(service)

    def test_early_exit_and_incomplete_or_oversized_lines_stop(self):
        for mode in ('early-exit', 'incomplete', 'oversized'):
            with self.subTest(mode=mode):
                service = self.service(mode)
                with self.assertRaises(Failure) as caught:
                    with service:
                        self.fail('invalid startup accepted')
                self.assertEqual(caught.exception.check, 'startup-protocol')
                self.stopped(service)

    def test_stdout_and_stderr_overflow_preserve_bounds_and_cleanup(self):
        for mode in ('stdout-overflow', 'stderr-overflow'):
            with self.subTest(mode=mode):
                # Each synthetic fixture exclusively creates its requested DB.
                if (self.root / 'actual.db').exists():
                    (self.root / 'actual.db').unlink()
                service = self.service(mode)
                with self.assertRaises(Failure) as caught:
                    with service:
                        self.assertTrue(service.server.overflow.wait(timeout=5))
                self.assertEqual(caught.exception.check, 'process-output')
                self.assertEqual(caught.exception.status, 'infrastructure_failure')
                self.assertTrue(self.stopped(service)['output_limit_exceeded'])


if __name__ == '__main__':
    unittest.main(verbosity=2)
