"""Trusted native publication adapter; process ownership is not a hostile sandbox."""
import hashlib
import json
import sys
from pathlib import Path

TRUSTED = Path(__file__).resolve().parent
if not sys.dont_write_bytecode:
    raise RuntimeError('explicit -B required before importing qualified runtime')
sys.path.insert(0, str(TRUSTED))
from native_publication_request import read_request, verify_request
from bridge_common import (check_pin, file_pin, new_json, read_bytes, read_json,
                           require, safe_path, parse_json)

O = Path('C:/Users/pc/Documents/projects/ghost-autonomy')
FACTORY = O / '.agent-work/autonomy-quality/c05b-native-build-v1/ghost-cli.exe'
FACTORY_SHA = 'ac10b49062a3b0ea1f243f8519874382b81f8859b958f6d6c7dc36fa8a3ee480'
CONTROLLER_SHA = '8fda48e777923442fce6a9942c15644857ed7c925b78c171cb60126edda15912'
OWNER_SHA = 'e6722004bfe933fedf782aed1a9b9fb50f34301b83072db2d6160a682dd3ebdc'
CONTROLS = ('admission.py', 'policy.py', 'publication_api.py', 'guards.py',
            'publication_worker.py', 'check_publication.py')


def _same(actual, expected):
    require(json.dumps(actual, sort_keys=True) == json.dumps(expected, sort_keys=True),
            'controller evidence mismatch')


def _fields(actual, **expected):
    require(type(actual) is dict, 'controller evidence object required')
    for name, value in expected.items():
        _same(actual[name], value)


def _bare(pin):
    return dict(pin, sha256=pin['sha256'][7:])


def _runtime():
    paths = [TRUSTED / name for name in (*CONTROLS, 'run_publication.py',
             'native_qualification.py', 'native_publication_request.py')]
    package = O / 'scripts/task_app_grader'
    paths += [package / (name + '.py') for name in (
        '__init__', 'runner', 'api', 'browser', 'evidence', 'protocol', 'service', 'owned_process')]
    paths.append(O / 'research/factory-bridge/bridge_common.py')
    pins = {str(p): file_pin(p) for p in paths}
    _same(pins[str(TRUSTED / 'run_publication.py')]['sha256'], 'sha256:' + CONTROLLER_SHA)
    _same(pins[str(package / 'owned_process.py')]['sha256'], 'sha256:' + OWNER_SHA)
    return pins


def _accepted(request, qpin, runtime):
    from admission import _git_read, verify_source
    out = safe_path(Path(request['attempt_dir']) / 'controller', must_exist=True)
    proof = read_json(qpin['path'])
    report = read_json(out / 'result.json')
    state = read_json(out / 'factory-state/state.json')
    con = read_json(out / 'control/contract.json')
    receipt = read_json(out / 'publication-receipt.json')
    remote_path = out / 'remote-verified-final.json'
    remote = read_json(remote_path)
    source = request['source']
    tree, target, ref = source['tree'], request['target'], request['ref_name']
    commit = remote['commit']
    lines = read_bytes(out.parent / 'capture/stdout.bin', 1024 * 1024).splitlines()
    require(len(lines) == 2, 'malformed controller output')
    _same(parse_json(lines[0]), dict(stage='actual Factory publication launched',
                                   output=str(out), target=target, ref=ref))
    _same(parse_json(lines[1]), report)
    require(type(commit) is str and len(commit) == 40
            and all(c in '0123456789abcdef' for c in commit), 'invalid published commit')
    _fields(report, passed=True, unknown_effect=False, exit_code=0,
            source_preserved=True, personal_default_preserved=True, output=str(out),
            repository_url='https://github.com/' + target, ref=ref, commit=commit,
            publication_tree=tree)
    _fields(report['cleanup'], owned_tree_stopped=True, returncode=0)
    _fields(state, schema_version=1, accepted=True, aborted=None)
    require(type(state['nodes']) is dict and set(state['nodes']) == {'prepare', 'publish'},
            'mechanical native nodes required')
    for node in state['nodes'].values():
        _fields(node, status='accepted')
    _fields(state['final_state'], status='accepted')
    files = [{k: item[k] for k in ('path', 'mode', 'blob', 'bytes', 'sha256')}
             for item in proof['files']]
    _fields(con, schema_version=1, mode='new_project', private=True,
            repository_name=target.split('/')[1], source_commit=source['commit'],
            qualified_source_tree=tree, publication_tree=tree, files=files)
    require(safe_path(con['source_repo'], must_exist=True).resolve() ==
            safe_path(source['repo'], must_exist=True).resolve(), 'source repository mismatch')
    require(not {'base_commit', 'delta_paths', 'remote_before'} & con.keys(), 'history override')
    _same(con['qualification'], file_pin(out / 'control/qualification.json'))
    require(read_bytes(out / 'control/qualification.json') == read_bytes(qpin['path']),
            'qualification copy mismatch')
    for value in (con, receipt):
        _fields(value, mode='new_project', files=files)
    for value in (con, receipt, remote):
        _fields(value, target=target, ref=ref)
    for value in (con, receipt, remote, report):
        _fields(value, whole_app_accepted=True, scope_label=proof['scope_label'])
    _fields(receipt, factory_worker=True, qualified_source_commit=source['commit'],
            published_commit=commit, publication_tree=tree, force=False, automatic_retry=False)
    repository_id = receipt['repository_id']
    require(type(repository_id) is int and repository_id > 0, 'invalid repository id')
    actor = dict(login='zoey-bots', id=292583889)
    for value in (receipt['api_actor'], receipt['git_selected_actor'], remote['api_actor']):
        _same(value, actor)
    _fields(remote, passed=True, stage='final', tree=tree, repository_id=repository_id,
            private=True, file_count=len(files), remote_refs={ref: commit},
            main_and_settings_preserved=False,
            files=[{k: item[k] for k in ('path', 'sha256', 'blob')} for item in files])
    _same(report['remote_readback'], file_pin(remote_path))
    check_pin(report['remote_readback'])
    frozen = read_json(out / 'frozen-inputs.json')
    _fields(frozen, factory_path=str(FACTORY), factory_sha256=FACTORY_SHA)
    _same(file_pin(FACTORY)['sha256'], 'sha256:' + FACTORY_SHA)
    names = {*CONTROLS, 'qualification.json', 'controller-source.py', 'contract.json',
             'prepare.md', 'prepare.md.checks.json', 'publish.md', 'publish.md.checks.json', 'plan.json'}
    _same(sorted(frozen['files']), sorted('control/' + name for name in names))
    _same(sorted(p.name for p in (out / 'control').iterdir()), sorted(names))
    for name, sha in frozen['files'].items():
        _same(file_pin(out / name)['sha256'], 'sha256:' + sha)
    for name in CONTROLS:
        _same(file_pin(out / 'control' / name)['sha256'], runtime[str(TRUSTED / name)]['sha256'])
    _same(file_pin(out / 'control/controller-source.py')['sha256'], 'sha256:' + CONTROLLER_SHA)
    clone = safe_path(remote['clean_clone'], must_exist=True)
    require(clone == out / 'independent-clone-final', 'fixed independent clone required')
    verify_source(dict(proof, source=str(clone), source_commit=commit))
    require(_git_read(clone, 'rev-list', '--all').splitlines() == [commit.encode()]
            and not _git_read(clone, 'rev-parse', 'HEAD^@').strip(), 'private history present')
    return dict(source=source, target=target, ref_name=ref,
                published=dict(commit=commit, tree=tree), api_actor_id=292583889,
                git_actor_id=292583889, **{k: True for k in (
                    'source_only', 'source_unchanged', 'controls_unchanged', 'identity_preserved',
                    'defaults_preserved', 'owned_cleanup', 'remote_verified')})


def _capture(command, output, timeout=2400, limit=1024 * 1024):
    """Drain capped pipes; reuse qualified OS ownership for every terminal path."""
    import math
    import os
    import threading
    require(type(timeout) in (int, float) and math.isfinite(timeout) and timeout > 0,
            'invalid controller timeout')
    require(type(limit) is int and 0 < limit <= 24 * 1024 * 1024, 'invalid stream cap')
    owner_path = O / 'scripts/task_app_grader/owned_process.py'
    _same(file_pin(owner_path)['sha256'], 'sha256:' + OWNER_SHA)
    sys.path.insert(0, str(O / 'scripts'))
    from task_app_grader.owned_process import OwnedProcess
    output = safe_path(output)
    output.mkdir()
    allowed = {'PATH', 'PATHEXT', 'SYSTEMROOT', 'WINDIR', 'COMSPEC', 'HOME', 'USERPROFILE',
               'APPDATA', 'LOCALAPPDATA', 'PROCESSOR_ARCHITECTURE', 'NUMBER_OF_PROCESSORS'}
    env = {k: v for k, v in os.environ.items() if k.upper() in allowed}
    env.update(TEMP=str(output), TMP=str(output), TMPDIR=str(output),
               PYTHONDONTWRITEBYTECODE='1', GH_PROMPT_DISABLED='1')
    owner, waiter, threads, errors, complete = None, None, [], [], []
    wake, overflow = threading.Event(), threading.Event()
    report = dict(command=command, timeout_secs=timeout, limit=limit, valid=False,
                  exit_code=None, cleanup=dict(owned_tree_stopped=False), unknown_effect=True)
    def drain(name, pipe, stream):
        size = 0
        try:
            while chunk := pipe.read1(65536):
                kept = chunk[:max(0, limit - size)]
                stream.write(kept)
                size += len(kept)
                if len(kept) != len(chunk):
                    overflow.set()
                    wake.set()
            complete.append(name)
        except BaseException as error:
            errors.append(type(error).__name__)
            wake.set()
        finally:
            pipe.close()
    with (output / 'stdout.bin').open('xb', buffering=0) as stdout, \
            (output / 'stderr.bin').open('xb', buffering=0) as stderr:
        try:
            owner = OwnedProcess(command, output, env=env)
            for name, stream in (('stdout', stdout), ('stderr', stderr)):
                thread = threading.Thread(target=drain,
                    args=(name, getattr(owner.process, name), stream), daemon=True)
                thread.start()
                threads.append(thread)
            def wait():
                try:
                    owner.process.wait()
                except BaseException as error:
                    errors.append(type(error).__name__)
                finally:
                    wake.set()
            waiter = threading.Thread(target=wait, daemon=True)
            waiter.start()
            report['timed_out'] = not wake.wait(timeout)
        except BaseException as error:
            errors.append(type(error).__name__)
        finally:
            if owner is not None:
                try:
                    report['cleanup'] = owner.stop()
                    report['exit_code'] = owner.process.returncode
                except BaseException as error:
                    errors.append(type(error).__name__)
            for thread in threads + ([waiter] if waiter else []):
                thread.join(8)
                if thread.is_alive():
                    errors.append('UnfinishedDrainOrWait')
            report.update(overflow=overflow.is_set(), errors=errors, complete=sorted(complete))
            report['valid'] = (not errors and not report.get('timed_out', True)
                and not overflow.is_set() and sorted(complete) == ['stderr', 'stdout']
                and report['exit_code'] == 0 and report['cleanup']['owned_tree_stopped'] is True)
            new_json(output / 'process.json', report)
    return report


def execute(operation, request_path, request_sha256, *, qualification_pin=None, runner=None):
    require(operation in ('publish', 'verify'), 'unsupported operation')
    require((qualification_pin is not None) == (operation == 'verify'), 'contradictory pin')
    request = read_request(request_path, request_sha256)
    if operation == 'verify':
        return verify_request(request, qualification_pin)
    from native_qualification import create_native_qualification
    attempt = safe_path(request['attempt_dir'], must_exist=True)
    qpath, output = attempt / 'qualification.json', attempt / 'controller'
    for path in (qpath, output, attempt / 'capture', Path(request['readback_path'])):
        require(not safe_path(path).exists(), 'attempt output collision; never replay')
    runtime = _runtime()
    identity = request['source']
    evidence = {k: dict(request[k], path=str(safe_path(request[k]['path'], must_exist=True)),
                        sha256='sha256:' + request[k]['sha256'])
                for k in ('native_state', 'native_final_stdout', 'native_final_stderr')}
    qpin = create_native_qualification(qpath, source=identity['repo'],
        source_commit=identity['commit'], source_tree=identity['tree'], **evidence)
    verify_request(request, _bare(qpin))
    command = [sys.executable, '-B', str(TRUSTED / 'run_publication.py'),
        '--qualification', str(qpath), '--qualification-sha256', qpin['sha256'][7:],
        '--name', request['target'].split('/')[1], '--authorize-zoey', '--output', str(output)]
    try:
        capture = (runner or _capture)(command, attempt / 'capture')
    finally:
        verify_request(request, _bare(qpin))
        _same(_runtime(), runtime)
    _fields(capture, valid=True, exit_code=0)
    _fields(capture['cleanup'], owned_tree_stopped=True, returncode=0)
    try:
        accepted = _accepted(request, qpin, runtime)
    finally:
        _same(_runtime(), runtime)
        verify_request(request, _bare(qpin))
    packet = dict(schema_version=1, passed=True, unknown_effect=False, evidence=accepted)
    new_json(request['readback_path'], packet)
    raw = read_bytes(request['readback_path'], 1024 * 1024)
    _same(parse_json(raw), packet)
    result = dict(packet, readback=dict(path=request['readback_path'],
                  sha256=hashlib.sha256(raw).hexdigest(), byte_len=len(raw)))
    require(len(json.dumps(result, ensure_ascii=True).encode()) <= 64 * 1024, 'result JSON limit')
    return result


def main(argv=None):
    from bridge_common import parse_json
    try:
        argv = sys.argv[1:] if argv is None else argv
        require(len(argv) in (6, 8) and len(set(argv[::2])) == len(argv[::2]),
                'invalid arguments')
        options = dict(zip(argv[::2], argv[1::2]))
        operation = options['--operation']
        flags = {'--operation', '--request', '--request-sha256'}
        if operation == 'verify':
            flags.add('--qualification-pin')
        require(set(options) == flags, 'contradictory arguments')
        pin = None
        if operation == 'verify':
            raw = options['--qualification-pin'].encode('utf-8', 'strict')
            require(len(raw) <= 64 * 1024, 'pin JSON limit')
            pin = parse_json(raw)
        result = execute(operation, options['--request'], options['--request-sha256'],
                         qualification_pin=pin)
        print(json.dumps(result, ensure_ascii=True, separators=(',', ':')))
        return 0
    except (ValueError, OSError, KeyError, TypeError, RecursionError, RuntimeError):
        print('native publication refused; retain attempt, never replay', file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())

