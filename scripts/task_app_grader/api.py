"""Implementation-independent HTTP observations and saved-data readback."""
import json
import sqlite3
import urllib.error
import urllib.request
from .protocol import Failure, require, rows, task


def request(url, method='GET', body=None, status=200, check='api-protocol'):
    data = None if body is None else json.dumps(body).encode('utf-8')
    req = urllib.request.Request(url, data=data, method=method, headers={'Content-Type': 'application/json'})
    try:
        try:
            response = urllib.request.build_opener(urllib.request.ProxyHandler({})).open(req, timeout=5)
        except urllib.error.HTTPError as error:
            response = error
        with response:
            require(response.status == status, check, f'HTTP status {response.status}, expected {status}')
            payload = response.read(65537)
            require(len(payload) <= 65536, check, 'HTTP response exceeds profile bound')
    except (OSError, urllib.error.URLError, TimeoutError) as error:
        raise Failure('api-transport', type(error).__name__, 'infrastructure_failure') from error
    try:
        return json.loads(payload)
    except (ValueError, UnicodeError) as error:
        raise Failure(check, 'HTTP response is not JSON') from error


def observed(url, check):
    return rows(request(url + '/api/tasks', check=check), check)


def same(url, expected, check):
    require(observed(url, check) == expected, check, 'saved task values differ')


def exercise(url, nonce):
    require(observed(url, 'api-initial-empty') == {}, 'api-initial-empty', 'fresh database not empty')
    expected = {}
    for index in range(2):
        title = f'{nonce} task {index}'
        created = task(request(url + '/api/tasks', 'POST', {'title': '  ' + title + '  '}, 201, 'api-create-status'), 'api-create-types')
        require(created['id'] not in expected and created['title'] == title and created['done'] is False,
                'api-record-isolation', 'creation returned wrong values or reused an ID')
        expected[created['id']] = created
    identity = next(iter(expected))
    changed = task(request(url + f'/api/tasks/{identity}', 'PATCH', {'done': True}, check='api-update'), 'api-update')
    expected[identity] = dict(expected[identity], done=True)
    require(changed == expected[identity], 'api-update', 'PATCH response differs')
    same(url, expected, 'api-record-isolation')
    for title in ['', '  ', None, 7, True, 'x' * 201]:
        request(url + '/api/tasks', 'POST', {'title': title}, 422, 'api-title-validation')
    for done in ['yes', 1, 0, None]:
        request(url + f'/api/tasks/{identity}', 'PATCH', {'done': done}, 422, 'api-done-validation')
    request(url + f'/api/tasks/{max(expected) + 999999}', 'PATCH', {'done': True}, 404, 'api-missing-id')
    same(url, expected, 'api-validation-preserves-data')
    return expected, ['api-create-status', 'api-create-types', 'api-update', 'api-record-isolation',
                      'api-title-validation', 'api-done-validation', 'api-missing-id', 'api-validation-preserves-data']


def sqlite_readback(path, expected, config):
    try:
        connection = sqlite3.connect(path.as_uri() + '?mode=ro', uri=True)
        try:
            integrity = connection.execute('PRAGMA integrity_check').fetchone()
            require(integrity == ('ok',), 'sqlite-readback', 'database integrity check failed')
            query = 'SELECT "{id}", "{title}", "{done}" FROM "{table}"'.format(**config)
            values = connection.execute(query).fetchmany(129)
        finally:
            connection.close()
    except sqlite3.Error as error:
        raise Failure('sqlite-readback', 'SQLite readback failed: ' + type(error).__name__) from error
    require(len(values) <= 128, 'sqlite-readback', 'unexpected stored row count')
    require(all(type(i) is int and type(t) is str and type(d) is int and d in (0, 1) for i, t, d in values),
            'sqlite-readback', 'stored value types differ')
    actual = {i: {'id': i, 'title': t, 'done': bool(d)} for i, t, d in values}
    require(len(actual) == len(values) and actual == expected, 'sqlite-readback', 'physical stored values differ')
