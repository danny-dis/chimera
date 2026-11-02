"""Read-only admission of pinned local source qualifications; never runs the app."""
import hashlib
import json
import os
import re
import subprocess
from pathlib import Path
from typing import Any, Callable, TypedDict


class FilePin(TypedDict):
    path: str
    sha256: str
    byte_len: int


class Qualification(TypedDict):
    schema_version: int
    passed: bool
    kind: str
    source: str
    source_commit: str
    source_tree: str
    files: list[dict[str, Any]]
    whole_app_accepted: bool
    scope_label: str


def _require(condition: Any, message: str) -> None:
    if not condition:
        raise ValueError(message)


def _hex(value: Any, length: int) -> bool:
    return isinstance(value, str) and re.fullmatch('[0-9a-f]{' + str(length) + '}', value) is not None


def _relative(value: Any) -> bool:
    return (isinstance(value, str) and bool(value) and not any(c in value for c in '\\:\x00\r\n')
            and all(p not in ('', '.', '..', '.git') for p in value.lower().split('/')))


def _pin(value: Any) -> None:
    _require(isinstance(value, dict) and isinstance(value.get('path'), str)
             and Path(value['path']).is_absolute()
             and type(value.get('byte_len')) is int and value['byte_len'] >= 0
             and isinstance(value.get('sha256'), str) and value['sha256'].startswith('sha256:')
             and _hex(value['sha256'][7:], 64), 'invalid evidence pin')


def verify_structure(proof: Qualification) -> None:
    """Validate supported qualification scopes without claiming new test execution."""
    _require(isinstance(proof, dict), 'qualification must be an object')
    _require(type(proof.get('schema_version')) is int and proof['schema_version'] == 1
             and proof.get('passed') is True, 'invalid qualification schema or verdict')
    legacy = proof.get('kind') == 'legacy_accepted_demo'
    native = proof.get('kind') == 'native_accepted_app'
    _require(legacy or native or proof.get('kind') == 'verified_foundation_checkpoint',
             'unsupported kind')
    _require(isinstance(proof.get('source'), str) and Path(proof['source']).is_absolute()
             and _hex(proof.get('source_commit'), 40) and _hex(proof.get('source_tree'), 40),
             'invalid source identity')
    label = proof.get('scope_label')
    _require(isinstance(label, str) and bool(label.strip()), 'missing scope label')
    _require(proof.get('whole_app_accepted') is (legacy or native), 'whole-app scope mismatch')
    if 'runtime' in proof:
        _pin(proof['runtime'])
    if legacy:
        _require('legacy' in label.lower() and 'demo' in label.lower()
                 and proof.get('readme_startup_documented') is False, 'legacy scope mismatch')
        checks = proof.get('fresh_behavior_checks')
        _require(isinstance(checks, list) and len(checks) == 17
                 and all(isinstance(c, str) and c for c in checks)
                 and len(set(checks)) == 17, 'legacy requires 17 fresh checks')
        for key in ('historical_receipt', 'historical_state', 'fresh_grade'):
            _pin(proof.get(key))
    elif native:
        _require(all(re.search(r'\b' + word + r'\b', label.lower())
                     for word in ('native', 'accepted'))
                 and not any(word in label.lower() for word in ('legacy', 'checkpoint')),
                 'native scope mismatch')
        for key in ('native_state', 'native_final_stdout', 'native_final_stderr'):
            _pin(proof.get(key))
    else:
        _require(any(word in label.lower() for word in ('unfinished', 'incomplete', 'not complete'))
                 and _hex(proof.get('base_commit'), 40), 'checkpoint must be explicitly unfinished')
        delta = proof.get('delta_paths')
        _require(isinstance(delta, list) and all(_relative(p) for p in delta)
                 and len(set(delta)) == len(delta), 'invalid checkpoint delta paths')
        pins = proof.get('provenance_pins')
        _require(isinstance(pins, list) and bool(pins), 'checkpoint requires provenance pins')
        for evidence in pins:
            _pin(evidence)
        if 'fresh_tests' in proof:
            _pin(proof['fresh_tests'])
    files = proof.get('files')
    _require(isinstance(files, list) and bool(files), 'missing source manifest')
    names = []
    for entry in files:
        _require(isinstance(entry, dict) and _relative(entry.get('path'))
                 and entry.get('mode') in ('100644', '100755') and _hex(entry.get('blob'), 40)
                 and type(entry.get('eol_only_difference')) is bool
                 and (legacy or entry['eol_only_difference'] is False), 'invalid source entry')
        for count, sha in (('bytes', 'sha256'), ('raw_bytes', 'raw_sha256')):
            _require(type(entry.get(count)) is int and entry[count] >= 0
                     and _hex(entry.get(sha), 64), 'invalid source digest')
        names.append(entry['path'].casefold())
    _require(len(names) == len(set(names)), 'duplicate source paths')


def _read_pin(pin: FilePin) -> bytes:
    _pin(pin)
    raw = Path(pin['path']).read_bytes()
    _require(len(raw) == pin['byte_len']
             and 'sha256:' + hashlib.sha256(raw).hexdigest() == pin['sha256'],
             'evidence pin changed: ' + pin['path'])
    return raw


def _evidence(value: Any, seen: set[tuple[str, str, int]]) -> None:
    if isinstance(value, list):
        for item in value:
            _evidence(item, seen)
    elif isinstance(value, dict):
        if {'path', 'sha256', 'byte_len'} <= value.keys():
            _pin(value)
            identity = (value['path'], value['sha256'], value['byte_len'])
            if identity not in seen:
                raw = _read_pin(value)
                seen.add(identity)
                if Path(value['path']).suffix.lower() == '.json':
                    _evidence(json.loads(raw), seen)
        else:
            for item in value.values():
                _evidence(item, seen)


def _git_read(source: Path, *args: str) -> bytes:
    return subprocess.check_output(
        ['git', '--no-replace-objects', '--no-optional-locks', '-c', 'core.fsmonitor=false',
         '-C', str(source), *args], stdin=subprocess.DEVNULL, stderr=subprocess.PIPE,
        env={k: v for k, v in os.environ.items() if not k.startswith('GIT_')}, timeout=30)


def verify_source(proof: Qualification, git_read: Callable[..., bytes] = _git_read) -> None:
    """Compare the complete Git blob manifest and untouched working bytes."""
    verify_structure(proof)
    source = Path(proof['source']).resolve()
    try:
        read = lambda *args: git_read(source, *args)
        _require(Path(read('rev-parse', '--show-toplevel').decode().strip()).resolve() == source,
                 'source is not the repository root')
        _require(read('rev-parse', '--verify', 'HEAD').decode().strip() == proof['source_commit']
                 and read('rev-parse', 'HEAD^{tree}').decode().strip() == proof['source_tree'],
                 'source HEAD or tree changed')
        actual = {}
        for record in read('ls-tree', '-r', '-z', '--full-tree', 'HEAD').split(b'\0'):
            if record:
                header, name = record.split(b'\t', 1)
                mode, kind, blob = header.decode().split()
                _require(kind == 'blob', 'non-blob source entry')
                actual[name.decode('utf-8')] = (mode, blob)
        expected = {e['path']: (e['mode'], e['blob']) for e in proof['files']}
        _require(actual == expected, 'canonical source manifest changed')
        for entry in proof['files']:
            target = source / entry['path']
            _require(target.resolve() == target and target.is_file(), 'source path escaped or missing')
            canonical = read('cat-file', 'blob', entry['blob'])
            raw = target.read_bytes()
            _require(len(canonical) == entry['bytes']
                     and hashlib.sha256(canonical).hexdigest() == entry['sha256']
                     and len(raw) == entry['raw_bytes']
                     and hashlib.sha256(raw).hexdigest() == entry['raw_sha256'], 'source bytes changed')
            _require((raw != canonical) is entry['eol_only_difference']
                     and (raw == canonical or raw.replace(b'\r\n', b'\n') == canonical),
                     'source contains unapproved non-EOL drift')
        index = {}
        for record in read('ls-files', '--stage', '-z').split(b'\0'):
            if record:
                header, name = record.split(b'\t', 1)
                mode, blob, stage = header.decode().split()
                _require(stage == '0', 'source index has conflicts')
                index[name.decode('utf-8')] = (mode, blob)
        _require(index == expected and not read('ls-files', '--others', '-z'),
                 'source index changed or working tree has extra files')
        if proof['kind'] == 'verified_foundation_checkpoint':
            read('merge-base', '--is-ancestor', proof['base_commit'], proof['source_commit'])
            delta = read('diff', '--no-ext-diff', '--no-textconv', '--no-renames', '--name-only',
                         '-z', proof['base_commit'], proof['source_commit'], '--')
            _require(sorted(p.decode('utf-8') for p in delta.split(b'\0') if p)
                     == sorted(proof['delta_paths']), 'checkpoint delta changed')
    except (OSError, subprocess.SubprocessError, UnicodeError) as error:
        raise ValueError('source Git verification failed') from error


def _native_location(value: str | Path) -> Path:
    resolved = Path(value).resolve()
    text = resolved.as_posix()
    if os.name == 'nt' and text.startswith('//?/') and re.match('[A-Za-z]:/', text[4:]):
        return Path(text[4:])
    return resolved


def _native_state(proof: Qualification) -> None:
    """Bind trusted operator app-acceptance evidence, not publication/model attestation."""
    state = json.loads(_read_pin(proof['native_state']))
    _evidence(state, set())
    _require(isinstance(state, dict) and type(state.get('schema_version')) is int
             and state['schema_version'] == 1, 'invalid native state schema')
    _require(state.get('accepted') is True and 'aborted' in state and state['aborted'] is None,
             'native state is not accepted')
    nodes = state.get('nodes')
    _require(isinstance(nodes, dict) and bool(nodes)
             and all(isinstance(node, dict) and node.get('status') == 'accepted'
                     for node in nodes.values()), 'native nodes are not all accepted')
    final = state.get('final_state')
    _require(isinstance(final, dict) and final.get('status') == 'accepted',
             'native final state is not accepted')
    _require(isinstance(state.get('contract'), dict), 'native state requires contract object')
    source = _native_location(proof['source'])
    for repo, commit in ((state.get('current_repo'), state.get('current_commit')),
                         (final.get('repo'), final.get('commit'))):
        _require(isinstance(repo, str) and Path(repo).is_absolute()
                 and _native_location(repo) == source and commit == proof['source_commit'],
                 'native state source mismatch')
    stdout = _native_location(proof['native_final_stdout']['path'])
    run_log = final.get('run_log')
    _require(isinstance(run_log, str) and Path(run_log).is_absolute()
             and _native_location(run_log) == stdout, 'native final stdout path mismatch')
    _require(_native_location(proof['native_final_stderr']['path'])
             == stdout.with_name('final.stderr'), 'native final stderr path mismatch')


def load_qualification(path: str | Path, expected_pin: FilePin) -> Qualification:
    """Admit only the exact externally pinned qualification and its source."""
    try:
        _pin(expected_pin)
        _require(Path(expected_pin['path']).resolve() == Path(path).resolve(),
                 'qualification pin path mismatch')
        proof = json.loads(_read_pin(expected_pin))
        verify_structure(proof)
        _evidence(proof, set())
        if proof['kind'] == 'native_accepted_app':
            _native_state(proof)
        if proof['kind'] == 'legacy_accepted_demo':
            grade = json.loads(_read_pin(proof['fresh_grade']))
            _require(isinstance(grade, dict) and grade.get('passed') is True
                     and grade.get('status') == 'passed' and grade.get('failed_check') is None
                     and grade.get('checks') == proof['fresh_behavior_checks'],
                     'legacy fresh grade did not pass all declared checks')
        verify_source(proof)
        return proof
    except (OSError, KeyError, TypeError, UnicodeError) as error:
        raise ValueError('qualification unavailable or malformed') from error
