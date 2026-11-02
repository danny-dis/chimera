"""Oracle tests against an authored localhost fixture, NOT a Factory app."""
from contextlib import closing
import importlib.util
import json
import os
from pathlib import Path
import sqlite3
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import unittest
from unittest.mock import patch

MODULE = Path(__file__).resolve().parents[2] / 'scripts/inventory_grader/api.py'


class Fixture:
    """Deliberately small, test-owned HTTP/SQLite reference and mutation controls."""

    def __init__(self, fault=None):
        self.fault = fault
        self.bodies = []
        self.temp = tempfile.TemporaryDirectory(dir=os.environ['TMPDIR'])
        self.db = Path(self.temp.name) / 'fixture.sqlite'
        self.lock = threading.Lock()
        with closing(sqlite3.connect(self.db)) as db, db:
            db.executescript('CREATE TABLE items(id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT, total INTEGER);'
                             'CREATE TABLE reservations(id INTEGER PRIMARY KEY AUTOINCREMENT, item_id INTEGER, quantity INTEGER, status TEXT);')
            db.execute('INSERT INTO items VALUES(41, ?, 0)', ('seed',))
            db.execute('DELETE FROM items')
        fixture = self

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass

            def do_GET(self):
                self.handle_api()

            do_POST = do_PATCH = do_DELETE = do_GET

            def handle_api(self):
                if fixture.fault == 'redirect':
                    self.send_response(302)
                    self.send_header('Location', 'http://example.invalid/never-follow')
                    self.end_headers()
                    return
                with fixture.lock, closing(sqlite3.connect(fixture.db)) as db, db:
                    db.row_factory = sqlite3.Row
                    raw = self.rfile.read(int(self.headers.get('Content-Length', '0')))
                    fixture.bodies.append((self.command, self.path, raw))
                    status, result = fixture.dispatch(db, self.command, self.path, raw)
                if fixture.fault == 'non_json_constant' and status >= 400:
                    result['bad'] = float('nan')
                if fixture.fault == 'not_json':
                    payload = b'not json'
                else:
                    payload = json.dumps(result).encode()
                self.send_response(status)
                self.send_header('Content-Type', 'text/plain' if fixture.fault == 'content_type' else 'application/json')
                self.send_header('Content-Length', str(len(payload)))
                self.end_headers()
                self.wfile.write(payload)

        self.server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        self.url = f'http://127.0.0.1:{self.server.server_port}'
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()

    def close(self):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=3)
        self.temp.cleanup()

    def items(self, db):
        records = []
        for row in db.execute('SELECT * FROM items ORDER BY id'):
            item = dict(row)
            reserved = db.execute("SELECT COALESCE(SUM(quantity),0) FROM reservations WHERE item_id=? AND status='active'",
                                  (item['id'],)).fetchone()[0]
            item.update(reserved=reserved, available=item['total'] - reserved)
            if self.fault == 'derived':
                item['available'] += 1
            if self.fault == 'bool_response':
                item['id'] = True
            if self.fault == 'extra_field':
                item['extra'] = 'forbidden'
            records.append(item)
        return records[::-1] if self.fault == 'unordered' else records

    def dispatch(self, db, method, path, raw):
        def error(status):
            if self.fault == 'mutating_error' and status == 422:
                db.execute("INSERT INTO items(name,total) VALUES('unexpected',1)")
            return status, {'error': '' if self.fault == 'empty_error' else 'fixture rejection'}

        def integer(value, low, high=100000):
            kind = isinstance(value, int) if self.fault == 'coerced_bool' else type(value) is int
            return kind and low <= value <= high

        if method == 'GET' and path in ('/api/items', '/api/reservations'):
            if path == '/api/items':
                return 200, self.items(db)
            return 200, [dict(r) for r in db.execute('SELECT * FROM reservations ORDER BY id')]
        patch = method == 'PATCH' and path.startswith('/api/reservations/') and path.rsplit('/', 1)[-1].isdigit()
        if not (method == 'POST' and path in ('/api/items', '/api/reservations') or patch):
            return error(404)
        try:
            body = json.loads(raw)
        except (ValueError, UnicodeError):
            return error(400)
        keys = {'status'} if patch else {'name', 'quantity'} if path == '/api/items' else {'item_id', 'quantity'}
        if type(body) is not dict or set(body) != keys:
            return error(422)
        if patch:
            if body['status'] != 'released' or type(body['status']) is not str:
                return error(422)
            identity = int(path.rsplit('/', 1)[-1])
            row = db.execute('SELECT * FROM reservations WHERE id=?', (identity,)).fetchone()
            if not row:
                return error(404)
            db.execute("UPDATE reservations SET status='released' WHERE id=?", (identity,))
            return 200, dict(row, status='released')
        if not integer(body['quantity'], 0 if path == '/api/items' else 1):
            return error(422)
        if path == '/api/items':
            name = body['name']
            if type(name) is not str or not 1 <= len(name.strip()) <= 200:
                return error(422)
            identity = db.execute('INSERT INTO items(name,total) VALUES(?,?)', (name.strip(), body['quantity'])).lastrowid
            return 201, next(r for r in self.items(db) if r['id'] == identity or self.fault == 'bool_response')
        if not integer(body['item_id'], 1, 2**63 - 1):
            return error(422)
        item = next((r for r in self.items(db) if r['id'] == body['item_id']), None)
        if not item:
            return error(404)
        if item['available'] < body['quantity'] and self.fault != 'oversell':
            return error(409)
        identity = db.execute("INSERT INTO reservations(item_id,quantity,status) VALUES(?,?,'active')",
                              (body['item_id'], body['quantity'])).lastrowid
        return 201, dict(id=identity, item_id=body['item_id'], quantity=body['quantity'], status='active')


class OracleTests(unittest.TestCase):
    def setUp(self):
        self.assertTrue(MODULE.is_file(), 'independent inventory oracle is missing')
        spec = importlib.util.spec_from_file_location('inventory_api_oracle', MODULE)
        self.api = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.api)

    def fixture(self, fault=None):
        fixture = Fixture(fault)
        self.addCleanup(fixture.close)
        return fixture

    def test_authored_live_fixture_full_roundtrip(self):
        fixture = self.fixture()
        result = self.api.exercise(fixture.url, 'a' * 32)
        self.assertEqual(set(result), {'items', 'reservations', 'checks'})
        self.assertEqual(len(result['items']), 5)
        self.assertGreaterEqual(min(row['id'] for row in result['items']), 42)
        self.assertEqual(len(result['reservations']), 4)
        self.assertEqual(len(result['checks']), len(set(result['checks'])))
        self.assertIn('api-concurrent-no-oversell', result['checks'])
        self.api.same(fixture.url, result, 'fixture-reload')
        self.api.sqlite_readback(fixture.db, result)
        self.assertTrue(any('<img' in item['name'] for item in result['items']))
        self.assertEqual([r['status'] for r in result['reservations']].count('released'), 1)
        self.assertEqual({path.split('/')[2] for _, path, raw in fixture.bodies if raw == b'null'},
                         {'items', 'reservations'})
        self.assertTrue(any(method == 'PATCH' and raw == b'null' for method, _, raw in fixture.bodies))

    def test_faulty_authored_fixtures_are_rejected(self):
        faults = {'derived': 'api-create-items', 'oversell': 'api-concurrent-no-oversell',
                  'coerced_bool': 'api-item-validation', 'mutating_error': 'api-errors-preserve-state',
                  'bool_response': 'api-create-items', 'extra_field': 'api-create-items',
                  'unordered': 'api-record-isolation', 'content_type': 'api-initial-empty',
                  'not_json': 'api-initial-empty', 'redirect': 'api-initial-empty',
                  'empty_error': 'api-concurrent-no-oversell', 'non_json_constant': 'api-concurrent-no-oversell'}
        for fault, check in faults.items():
            with self.subTest(fault=fault):
                fixture = self.fixture(fault)
                with self.assertRaises(self.api.OracleFailure) as caught:
                    self.api.exercise(fixture.url, 'b' * 32)
                self.assertEqual(caught.exception.status, 'application_failure')
                self.assertEqual(caught.exception.check, check)

    def test_bad_configuration_is_infrastructure_without_http(self):
        empty = {'items': [], 'reservations': [], 'checks': []}
        for url in ['https://127.0.0.1:80', 'http://localhost:80', 'http://127.0.0.2:80',
                    'http://127.0.0.1:0', 'http://127.0.0.1:65536', 'http://127.0.0.1:80/',
                    'http://127.0.0.1:80?x=y', 'http://user@127.0.0.1:80', None]:
            with self.subTest(url=url), self.assertRaises(self.api.OracleFailure) as caught:
                self.api.same(url, empty, 'invalid-config')
            self.assertEqual(caught.exception.status, 'infrastructure_failure')
        for nonce in ['', 'x' * 32, 'a' * 31, 'A' * 32, None, True]:
            with self.subTest(nonce=nonce), self.assertRaises(self.api.OracleFailure) as caught:
                self.api.exercise('http://127.0.0.1:1', nonce)
            self.assertEqual(caught.exception.status, 'infrastructure_failure')
        for expected in [None, {}, {'items': [], 'reservations': []},
                         {'items': [True], 'reservations': [], 'checks': []},
                         {'items': [{'id': 1, 'name': 'fixture', 'total': 1, 'reserved': 1, 'available': 0}],
                          'reservations': [], 'checks': []},
                         {'items': [], 'reservations': [{'id': 1, 'item_id': 99, 'quantity': 1, 'status': 'active'}], 'checks': []}]:
            with self.subTest(expected=expected), self.assertRaises(self.api.OracleFailure) as caught:
                self.api.same('http://127.0.0.1:1', expected, 'invalid-expected')
            self.assertEqual(caught.exception.check, 'oracle-configuration')
            self.assertEqual(caught.exception.status, 'infrastructure_failure')

    def test_readback_rejects_physical_rows_not_only_http(self):
        fixture = self.fixture()
        result = self.api.exercise(fixture.url, 'c' * 32)
        before = fixture.db.read_bytes()
        self.api.sqlite_readback(fixture.db, result)
        self.assertEqual(fixture.db.read_bytes(), before)
        with closing(sqlite3.connect(fixture.db)) as db, db:
            db.execute('UPDATE items SET name=? WHERE id=?', ('tampered', result['items'][0]['id']))
        with self.assertRaises(self.api.OracleFailure) as caught:
            self.api.sqlite_readback(fixture.db, result)
        self.assertEqual(caught.exception.check, 'sqlite-readback')
        self.assertEqual(caught.exception.status, 'application_failure')

    def test_missing_and_corrupt_sqlite_are_not_created_or_accepted(self):
        fixture = self.fixture()
        empty = {'items': [], 'reservations': [], 'checks': []}
        missing = fixture.db.parent / 'missing.sqlite'
        with self.assertRaises(self.api.OracleFailure):
            self.api.sqlite_readback(missing, empty)
        self.assertFalse(missing.exists())
        corrupt = fixture.db.parent / 'corrupt.sqlite'
        corrupt.write_bytes(b'not a SQLite database')
        with self.assertRaises(self.api.OracleFailure):
            self.api.sqlite_readback(corrupt, empty)

    def test_readback_requires_actual_tables_not_views(self):
        fixture = self.fixture()
        empty = {'items': [], 'reservations': [], 'checks': []}
        with closing(sqlite3.connect(fixture.db)) as db, db:
            db.execute('ALTER TABLE items RENAME TO hidden_items')
            db.execute('CREATE VIEW items AS SELECT * FROM hidden_items')
        with self.assertRaises(self.api.OracleFailure) as caught:
            self.api.sqlite_readback(fixture.db, empty)
        self.assertEqual(caught.exception.status, 'application_failure')

    def test_readback_rejects_invalid_declared_schema(self):
        cases = [
            ('items', 'id, name, total'),
            ('items', 'id INTEGER, name TEXT, total INTEGER'),
            ('items', 'id TEXT PRIMARY KEY, name TEXT, total INTEGER'),
            ('items', 'id INTEGER PRIMARY KEY, name BLOB, total INTEGER'),
            ('items', 'id INTEGER PRIMARY KEY, name TEXT, total REAL'),
            ('items', 'id INTEGER PRIMARY KEY, name TEXT'),
            ('items', 'id INTEGER, name TEXT, total INTEGER, PRIMARY KEY(id,name)'),
            ('reservations', 'id INTEGER, item_id INTEGER, quantity INTEGER, status TEXT'),
            ('reservations', 'id INTEGER PRIMARY KEY, item_id REAL, quantity INTEGER, status TEXT'),
            ('reservations', 'id INTEGER PRIMARY KEY, item_id INTEGER, quantity TEXT, status TEXT'),
            ('reservations', 'id INTEGER PRIMARY KEY, item_id INTEGER, quantity INTEGER, status BLOB'),
            ('reservations', 'id INTEGER, item_id INTEGER, quantity INTEGER, status TEXT, PRIMARY KEY(id,item_id)'),
        ]
        for table, columns in cases:
            with self.subTest(table=table, columns=columns):
                fixture = self.fixture()
                with closing(sqlite3.connect(fixture.db)) as db, db:
                    db.execute('DROP TABLE ' + table)
                    db.execute('CREATE TABLE ' + table + '(' + columns + ')')
                with self.assertRaises(self.api.OracleFailure) as caught:
                    self.api.sqlite_readback(fixture.db, {'items': [], 'reservations': [], 'checks': []})
                self.assertEqual((caught.exception.check, caught.exception.status), ('sqlite-readback', 'application_failure'))
                self.assertIn('schema', str(caught.exception))

    def test_readback_accepts_valid_schema_constraints_and_column_order(self):
        fixture = self.fixture()
        with closing(sqlite3.connect(fixture.db)) as db, db:
            db.execute('DROP TABLE items')
            db.execute('CREATE TABLE items(total integer NOT NULL, name text, id integer PRIMARY KEY, note TEXT)')
        before = fixture.db.read_bytes()
        self.api.sqlite_readback(fixture.db, {'items': [], 'reservations': [], 'checks': []})
        self.assertEqual(fixture.db.read_bytes(), before)

    def test_invalid_readback_configuration_is_infrastructure(self):
        empty = {'items': [], 'reservations': [], 'checks': []}
        for path in [None, '', object(), 'bad\x00path']:
            with self.subTest(path=repr(path)), self.assertRaises(self.api.OracleFailure) as caught:
                self.api.sqlite_readback(path, empty)
            self.assertEqual(caught.exception.status, 'infrastructure_failure')

    def test_local_parser_bug_is_not_reclassified_as_transport(self):
        fixture = self.fixture()
        with patch.object(self.api.json, 'loads', side_effect=TypeError('local parser typo')):
            with self.assertRaisesRegex(TypeError, 'local parser typo'):
                self.api.same(fixture.url, {'items': [], 'reservations': [], 'checks': []}, 'parser-bug')

    def test_transport_timeout_is_infrastructure(self):
        with patch.object(self.api.http.client.HTTPConnection, 'request', side_effect=TimeoutError):
            with self.assertRaises(self.api.OracleFailure) as caught:
                self.api.same('http://127.0.0.1:1', {'items': [], 'reservations': [], 'checks': []}, 'timeout')
        self.assertEqual((caught.exception.check, caught.exception.status), ('api-transport', 'infrastructure_failure'))


if __name__ == '__main__':
    unittest.main()
