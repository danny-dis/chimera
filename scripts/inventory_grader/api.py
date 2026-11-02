"""Independent stdlib HTTP and physical-SQLite inventory contract oracle."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
import http.client
import json
from pathlib import Path
import re
import sqlite3
from threading import Barrier
from typing import TypedDict

Item = TypedDict('Item', {'id': int, 'name': str, 'total': int, 'reserved': int, 'available': int})
Reservation = TypedDict('Reservation', {'id': int, 'item_id': int, 'quantity': int, 'status': str})
Expected = TypedDict('Expected', {'items': list[Item], 'reservations': list[Reservation], 'checks': list[str]})


class OracleFailure(Exception):
    def __init__(self, check: str, message: str, status: str = 'application_failure'):
        super().__init__(message)
        self.check, self.status = check, status


def _require(condition: bool, check: str, message: str) -> None:
    if not condition:
        raise OracleFailure(check, message)


def _port(base_url: str) -> int:
    match = re.fullmatch(r'http://127\.0\.0\.1:([0-9]{1,5})', base_url) if type(base_url) is str else None
    if not match or not 1 <= int(match[1]) <= 65535:
        raise OracleFailure('oracle-configuration', 'Expected literal loopback HTTP URL and valid port', 'infrastructure_failure')
    return int(match[1])


def _request(base: str, path: str, method: str = 'GET', body=None, status=(200,), check='api-protocol') -> tuple:
    connection = http.client.HTTPConnection('127.0.0.1', _port(base), timeout=3)
    raw = body if isinstance(body, bytes) else None if body is None and method == 'GET' else json.dumps(body).encode('utf-8')
    try:
        connection.request(method, path, raw, {'Content-Type': 'application/json'})
        response = connection.getresponse()
        _require(response.status in status, check, f'HTTP {response.status}; expected {status}')
        content_type = response.getheader('Content-Type', '').split(';')[0].strip().lower()
        _require(content_type == 'application/json' or content_type.startswith('application/') and content_type.endswith('+json'),
                 check, 'Response Content-Type is not JSON')
        payload = response.read(65537)
        _require(len(payload) <= 65536, check, 'Response exceeds 64KiB bound')
    except (OSError, http.client.HTTPException) as error:
        raise OracleFailure('api-transport', type(error).__name__, 'infrastructure_failure') from error
    finally:
        connection.close()
    try:
        value = json.loads(payload, parse_constant=lambda _: _require(False, check, 'Non-JSON numeric constant'))
    except (ValueError, UnicodeError) as error:
        raise OracleFailure(check, 'Response is not valid JSON') from error
    if response.status >= 400:
        _require(type(value) is dict and type(value.get('error')) is str and bool(value['error'].strip()),
                 check, 'Error response needs a nonempty error string')
    return response.status, value


def _records(value, kind: str, check: str) -> list:
    fields = Item.__annotations__ if kind == 'items' else Reservation.__annotations__
    _require(type(value) is list, check, f'{kind} response is not a list')
    previous = 0
    for row in value:
        _require(type(row) is dict and set(row) == set(fields), check, f'Wrong {kind} field set')
        _require(all(type(row[key]) is typ for key, typ in fields.items()), check, f'Wrong {kind} value types')
        _require(row['id'] > previous, check, f'{kind} IDs must be unique, positive and increasing')
        previous = row['id']
        if kind == 'items':
            _require(1 <= len(row['name']) <= 200 and row['name'] == row['name'].strip()
                     and 0 <= row['reserved'] <= row['total'] <= 100000
                     and row['available'] == row['total'] - row['reserved'], check, 'Invalid item values or derived stock')
        else:
            _require(row['item_id'] > 0 and 1 <= row['quantity'] <= 100000 and row['status'] in ('active', 'released'),
                     check, 'Invalid reservation values')
    return value


def _relations(snapshot: Expected, check: str) -> None:
    identities = {item['id'] for item in snapshot['items']}
    _require(all(row['item_id'] in identities for row in snapshot['reservations']), check, 'Orphan reservation')
    for item in snapshot['items']:
        reserved = sum(row['quantity'] for row in snapshot['reservations'] if row['item_id'] == item['id'] and row['status'] == 'active')
        _require(item['reserved'] == reserved, check, 'Reserved stock differs from active reservations')


def _expected(expected: Expected) -> None:
    try:
        _require(type(expected) is dict and set(expected) == {'items', 'reservations', 'checks'},
                 'oracle-configuration', 'Expected items, reservations and checks')
        _require(type(expected['checks']) is list and all(type(name) is str for name in expected['checks']),
                 'oracle-configuration', 'Expected check names must be strings')
        for kind in ('items', 'reservations'):
            _records(expected[kind], kind, 'oracle-configuration')
        _relations(expected, 'oracle-configuration')
    except OracleFailure as error:
        raise OracleFailure('oracle-configuration', str(error), 'infrastructure_failure') from error


def same(base_url: str, expected: Expected, label: str) -> None:
    _port(base_url)
    _expected(expected)
    actual = {kind: _records(_request(base_url, '/api/' + kind, check=label)[1], kind, label)
              for kind in ('items', 'reservations')}
    _require(all(actual[kind] == expected[kind] for kind in actual), label, 'Saved API records differ')
    _relations(actual, label)


def exercise(base_url: str, nonce: str) -> Expected:
    _port(base_url)
    if type(nonce) is not str or not re.fullmatch('[0-9a-f]{32}', nonce):
        raise OracleFailure('oracle-configuration', 'Nonce must be 32 lowercase hex characters', 'infrastructure_failure')
    expected: Expected = {'items': [], 'reservations': [], 'checks': []}
    same(base_url, expected, 'api-initial-empty')
    specifications = [(nonce + ' stock', 5), (nonce + ' stock', 0), (nonce + ' maximum', 100000),
                      (nonce + 'x' * 168, 1), (nonce + '<img src=x onerror="alert(1)">', 7)]
    for name, quantity in specifications:
        row = _request(base_url, '/api/items', 'POST', {'name': '  ' + name + '  ', 'quantity': quantity},
                       (201,), 'api-create-items')[1]
        _records([row], 'items', 'api-create-items')
        wanted = dict(id=row['id'], name=name, total=quantity, reserved=0, available=quantity)
        _require(row == wanted and all(row['id'] != old['id'] for old in expected['items']),
                 'api-create-items', 'Wrong created item or reused ID')
        expected['items'].append(wanted)
    expected['items'].sort(key=lambda row: row['id'])
    primary = next(row for row in expected['items'] if row['total'] == 5)
    maximum = next(row for row in expected['items'] if row['total'] == 100000)

    def reserve(item: Item, quantity: int) -> Reservation:
        row = _request(base_url, '/api/reservations', 'POST', {'item_id': item['id'], 'quantity': quantity},
                       (201,), 'api-reservation-create')[1]
        accept(row, item, quantity)
        return row

    def accept(row, item: Item, quantity: int) -> None:
        _records([row], 'reservations', 'api-reservation-create')
        _require(row == dict(id=row['id'], item_id=item['id'], quantity=quantity, status='active')
                 and all(row['id'] != old['id'] for old in expected['reservations']),
                 'api-reservation-create', 'Wrong created reservation or reused ID')
        expected['reservations'].append(row)
        expected['reservations'].sort(key=lambda row: row['id'])
        item['reserved'] += quantity
        item['available'] -= quantity

    first = reserve(primary, 3)
    same(base_url, expected, 'api-record-isolation')
    gate = Barrier(2)

    def contend(_):
        gate.wait(timeout=4)
        return _request(base_url, '/api/reservations', 'POST', {'item_id': primary['id'], 'quantity': 2},
                        (201, 409), 'api-concurrent-no-oversell')

    with ThreadPoolExecutor(max_workers=2) as pool:
        contenders = list(pool.map(contend, range(2)))
    _require(sorted(code for code, _ in contenders) == [201, 409], 'api-concurrent-no-oversell', 'Expected exactly one winner and one conflict')
    accept(next(row for code, row in contenders if code == 201), primary, 2)
    same(base_url, expected, 'api-concurrent-no-oversell')
    released = dict(first, status='released')
    first['status'] = 'released'
    primary['reserved'] -= 3
    primary['available'] += 3
    for _ in range(2):
        row = _request(base_url, f"/api/reservations/{first['id']}", 'PATCH', {'status': 'released'},
                       (200,), 'api-release-idempotent')[1]
        _records([row], 'reservations', 'api-release-idempotent')
        _require(row == released, 'api-release-idempotent', 'Release response differs')
        same(base_url, expected, 'api-release-idempotent')
    reserve(primary, 3)
    reserve(maximum, 100000)
    same(base_url, expected, 'api-record-isolation')

    def reject(path: str, method: str, body, code: int, check: str) -> None:
        _request(base_url, path, method, body, (code,), check)
        same(base_url, expected, 'api-errors-preserve-state')

    for name in ['', '  ', 'x' * 201, None, 1, True, [], {}]:
        reject('/api/items', 'POST', {'name': name, 'quantity': 1}, 422, 'api-item-validation')
    for quantity in [-1, 100001, True, False, '1', 1.0, 1.5, None, [], {}]:
        reject('/api/items', 'POST', {'name': nonce, 'quantity': quantity}, 422, 'api-item-validation')
    for body in [{}, {'name': nonce}, {'quantity': 1}, {'name': nonce, 'quantity': 1, 'extra': 0}, [], None, True, 1, 'x']:
        reject('/api/items', 'POST', body, 422, 'api-item-validation')
    for key in ('item_id', 'quantity'):
        for value in [0, -1, True, False, '1', 1.0, 1.5, None, [], {}] + ([100001] if key == 'quantity' else []):
            body = {'item_id': primary['id'], 'quantity': 1, key: value}
            reject('/api/reservations', 'POST', body, 422, 'api-reservation-validation')
    for body in [{}, {'quantity': 1}, {'item_id': primary['id']}, {'item_id': primary['id'], 'quantity': 1, 'extra': 0}, [], True, None]:
        reject('/api/reservations', 'POST', body, 422, 'api-reservation-validation')
    patch_path = f"/api/reservations/{first['id']}"
    for body in [{}, {'status': 'active'}, {'status': None}, {'status': True}, {'status': 1}, {'status': []},
                 {'status': 'released', 'extra': 1}, [], True, None]:
        reject(patch_path, 'PATCH', body, 422, 'api-release-validation')
    for path, method in [('/api/items', 'POST'), ('/api/reservations', 'POST'), (patch_path, 'PATCH')]:
        reject(path, method, b'{broken', 400, 'api-malformed-json')
    missing_item = max(row['id'] for row in expected['items']) + 999999
    missing_reservation = max(row['id'] for row in expected['reservations']) + 999999
    reject('/api/reservations', 'POST', {'item_id': missing_item, 'quantity': 1}, 404, 'api-missing-resource')
    reject(f'/api/reservations/{missing_reservation}', 'PATCH', {'status': 'released'}, 404, 'api-missing-resource')
    reject('/api/reservations', 'POST', {'item_id': primary['id'], 'quantity': 1}, 409, 'api-insufficient-stock')
    for path, method in [('/api/unknown', 'GET'), (f"/api/items/{primary['id']}", 'PATCH'),
                         (f"/api/items/{primary['id']}", 'DELETE')]:
        reject(path, method, {}, 404, 'api-unknown-route')
    expected['checks'] = ['api-initial-empty', 'api-create-items', 'api-reservation-create', 'api-record-isolation',
                          'api-concurrent-no-oversell', 'api-release-idempotent', 'api-item-validation',
                          'api-reservation-validation', 'api-release-validation', 'api-malformed-json',
                          'api-missing-resource', 'api-insufficient-stock', 'api-unknown-route', 'api-errors-preserve-state']
    return expected


def sqlite_readback(path: str | Path, expected: Expected) -> None:
    _expected(expected)
    if not isinstance(path, (str, Path)) or not str(path) or '\x00' in str(path):
        raise OracleFailure('oracle-configuration', 'Invalid SQLite path', 'infrastructure_failure')
    check = 'sqlite-readback'
    try:
        with closing(sqlite3.connect(Path(path).resolve().as_uri() + '?mode=ro', uri=True, timeout=3)) as db:
            _require(db.execute('PRAGMA integrity_check').fetchall() == [('ok',)], check, 'SQLite integrity check failed')
            tables = db.execute("SELECT name FROM sqlite_master WHERE type='table' AND name IN ('items','reservations')").fetchall()
            _require({row[0] for row in tables} == {'items', 'reservations'}, check, 'Expected physical items and reservations tables')
            required = {
                'items': {'id': 'INTEGER', 'name': 'TEXT', 'total': 'INTEGER'},
                'reservations': {'id': 'INTEGER', 'item_id': 'INTEGER', 'quantity': 'INTEGER', 'status': 'TEXT'},
            }
            for table, columns in required.items():
                info = db.execute(f'PRAGMA table_info("{table}")').fetchall()
                schema = {row[1]: (row[2].strip().upper(), row[5]) for row in info}
                _require(all(name in schema and schema[name][0] == kind for name, kind in columns.items()),
                         check, f'Physical {table} schema lacks required column types')
                _require(schema['id'][1] == 1 and sum(primary != 0 for _, primary in schema.values()) == 1,
                         check, f'Physical {table} schema requires id as the sole primary key')
            items = [dict(zip(('id', 'name', 'total'), row)) for row in db.execute('SELECT id,name,total FROM items ORDER BY id')]
            reservations = [dict(zip(('id', 'item_id', 'quantity', 'status'), row))
                            for row in db.execute('SELECT id,item_id,quantity,status FROM reservations ORDER BY id')]
    except sqlite3.Error as error:
        raise OracleFailure(check, 'SQLite readback failed: ' + type(error).__name__) from error
    wanted_items = [{key: row[key] for key in ('id', 'name', 'total')} for row in expected['items']]
    _require(items == wanted_items and reservations == expected['reservations'], check, 'Physical SQLite values differ from HTTP expectations')
    _require(all(type(row['id']) is int and type(row['name']) is str and type(row['total']) is int for row in items),
             check, 'Physical item value types differ')
    _records(reservations, 'reservations', check)
