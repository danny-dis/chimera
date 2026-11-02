"""Read immutable native requests and verify local evidence; never publish."""
import hashlib
from pathlib import Path
import re
import sys

_TRUSTED = Path(__file__).resolve().parent
_BRIDGE = Path('C:/Users/pc/Documents/projects/ghost-autonomy/research/factory-bridge')
sys.path[:0] = [str(_TRUSTED), str(_BRIDGE)]
from bridge_common import MAX_PIN_BYTES, check_pin, parse_json, read_bytes, require, safe_path
from admission import load_qualification

_EVIDENCE = ('native_state', 'native_final_stdout', 'native_final_stderr')
_FIELDS = {'schema_version', 'source', 'target', 'ref_name', 'attempt_dir',
           'readback_path', *_EVIDENCE}


def _hex(value, length):
    return type(value) is str and re.fullmatch('[0-9a-f]{' + str(length) + '}', value) is not None


def _outside(path, source, must_exist=False):
    target = safe_path(path, must_exist=must_exist)
    require(not target.resolve().is_relative_to(source), 'metadata must be outside source')
    return target


def _native_pin(value, source):
    require(type(value) is dict and set(value) == {'path', 'sha256', 'byte_len'},
            'invalid native pin fields')
    require(type(value['path']) is str and _hex(value['sha256'], 64)
            and type(value['byte_len']) is int and 0 <= value['byte_len'] <= MAX_PIN_BYTES,
            'invalid native pin types/digest')
    target = _outside(value['path'], source, must_exist=True)
    # check_pin compares local path spelling too; never change the wire object.
    translated = dict(value, path=str(target), sha256='sha256:' + value['sha256'])
    check_pin(translated)
    return translated


def _validate_request(request):
    require(type(request) is dict and set(request) == _FIELDS, 'invalid request fields')
    require(type(request['schema_version']) is int and request['schema_version'] == 1,
            'invalid request schema')
    identity = request['source']
    require(type(identity) is dict and set(identity) == {'repo', 'commit', 'tree'},
            'invalid request source fields')
    require(type(identity['repo']) is str and _hex(identity['commit'], 40)
            and _hex(identity['tree'], 40), 'invalid request source identity')
    source = safe_path(identity['repo'], must_exist=True)
    require(source.is_dir(), 'source directory required')
    source = source.resolve()
    require(type(request['target']) is str and
            re.fullmatch(r'zoey-bots/[A-Za-z0-9][A-Za-z0-9_.-]{0,99}', request['target']),
            'unsupported publication target')
    require(type(request['ref_name']) is str and request['ref_name'] == 'refs/heads/main',
            'unsupported publication ref')
    require(type(request['attempt_dir']) is str and type(request['readback_path']) is str,
            'invalid metadata path types')
    attempt = _outside(request['attempt_dir'], source, must_exist=True)
    require(attempt.is_dir(), 'existing attempt directory required')
    readback = _outside(request['readback_path'], source)
    require(readback == attempt / 'readback.json', 'fixed direct-child readback required')
    for key in _EVIDENCE:
        _native_pin(request[key], source)
    return source, attempt


def read_request(path, expected_sha256):
    """Read exact externally pinned request bytes without rewriting metadata."""
    require(_hex(expected_sha256, 64), 'invalid request digest')
    raw = read_bytes(path, 64 * 1024)
    require(hashlib.sha256(raw).hexdigest() == expected_sha256, 'request digest mismatch')
    request = parse_json(raw)
    source, _ = _validate_request(request)
    _outside(path, source, must_exist=True)
    return request


def _check_evidence(value, source, seen):
    if type(value) is list:
        for item in value:
            _check_evidence(item, source, seen)
    elif type(value) is dict:
        if {'path', 'sha256', 'byte_len'} <= value.keys():
            target = _outside(value['path'], source, must_exist=True)
            local = dict(value, path=str(target))
            check_pin(local)
            identity = (str(target), local['sha256'], local['byte_len'])
            if identity not in seen:
                seen.add(identity)
                if target.suffix.lower() == '.json':
                    _check_evidence(parse_json(read_bytes(target)), source, seen)
        else:
            for item in value.values():
                _check_evidence(item, source, seen)


def verify_request(request, native_qualification_pin):
    """Recheck local accepted evidence; grants no execution/remote authority."""
    source, attempt = _validate_request(request)
    pin = _native_pin(native_qualification_pin, source)
    path = attempt / 'qualification.json'
    require(Path(pin['path']) == path, 'fixed qualification path required')
    proof = load_qualification(path, pin)
    require(proof['kind'] == 'native_accepted_app' and proof['whole_app_accepted'] is True,
            'native accepted application qualification required')
    require(safe_path(proof['source'], must_exist=True).resolve() == source
            and proof['source_commit'] == request['source']['commit']
            and proof['source_tree'] == request['source']['tree'], 'qualification source mismatch')
    for key in _EVIDENCE:
        expected = _native_pin(request[key], source)
        actual = proof[key]
        require(type(actual) is dict and set(actual) == {'path', 'sha256', 'byte_len'},
                'invalid qualification evidence fields')
        local = dict(actual, path=str(safe_path(actual['path'], must_exist=True)))
        check_pin(local)
        require(local == expected, 'qualification original evidence mismatch')
    seen = set()
    _check_evidence(proof, source, seen)
    _check_evidence(parse_json(read_bytes(request['native_state']['path'])), source, seen)
    return dict(schema_version=1, passed=True, operation='verify',
                source=request['source'], qualification=native_qualification_pin)


def main(argv=None):
    """Only local verification is supported; no publish operation exists here."""
    import json
    try:
        argv = sys.argv[1:] if argv is None else argv
        flags = {'--request', '--request-sha256', '--qualification-pin'}
        require(len(argv) == 6 and set(argv[::2]) == flags, 'invalid arguments')
        options = dict(zip(argv[::2], argv[1::2]))
        request = read_request(options['--request'], options['--request-sha256'])
        raw = options['--qualification-pin'].encode('utf-8', 'strict')
        require(len(raw) <= 64 * 1024, 'qualification pin JSON limit')
        result = verify_request(request, parse_json(raw))
        print(json.dumps(result, ensure_ascii=True, separators=(',', ':')))
        return 0
    except (ValueError, OSError, KeyError, TypeError, RecursionError):
        print('native publication local verification refused', file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
