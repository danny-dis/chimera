"""Explicit task-app checks, never assertions disabled by Python -O."""
import json
import re


class Failure(Exception):
    def __init__(self, check, message, status='application_failure'):
        super().__init__(message)
        self.check = check
        self.status = status


def require(condition, check, message):
    if not condition:
        raise Failure(check, message)


def endpoint(line):
    try:
        value = json.loads(line)
    except (ValueError, UnicodeError) as error:
        raise Failure('startup-protocol', 'invalid startup JSON') from error
    require(type(value) is dict and set(value) == {'host', 'port'}, 'startup-protocol', 'startup fields must be host and port')
    require(value['host'] == '127.0.0.1' and type(value['port']) is int and 1 <= value['port'] <= 65535,
            'startup-protocol', 'literal loopback host and integer bound port required')
    return 'http://127.0.0.1:' + str(value['port'])


def task(value, check):
    require(type(value) is dict and {'id', 'title', 'done'} <= set(value), check, 'task object fields missing')
    require(type(value['id']) is int and type(value['title']) is str and type(value['done']) is bool,
            check, 'task field types must be integer/string/boolean')
    return {key: value[key] for key in ('id', 'title', 'done')}


def rows(value, check):
    require(type(value) is list and len(value) <= 128, check, 'bounded task list required')
    result = [task(item, check) for item in value]
    require(len({item['id'] for item in result}) == len(result), check, 'duplicate task IDs')
    return {item['id']: item for item in result}


def mapping(value):
    keys = {'table', 'id', 'title', 'done'}
    if type(value) is not dict or set(value) != keys or not all(
            type(v) is str and re.fullmatch(r'[A-Za-z_][A-Za-z_0-9]{0,63}', v) for v in value.values()):
        raise Failure('sqlite-mapping', 'explicit operator-owned SQLite readback mapping required', 'infrastructure_failure')
    return dict(value)
