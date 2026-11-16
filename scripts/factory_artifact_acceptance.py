"""Native Factory final_command: clean Git export plus frozen independent checks.

This executes approved local checks, never schedules workers or retries effects.
Native workflow state remains authoritative. Trusted cooperative execution only.
"""
import argparse
import os
from pathlib import Path
import re
import shutil
import sys

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
sys.path.insert(0, str(ROOT / 'research/factory-bridge'))
sys.path.insert(0, str(ROOT / 'research/autonomy'))
from evidence_inventory import MAX_ENTRIES as MAX_EVIDENCE_ENTRIES, inventory_files
from bridge_common import (capture, check_pin, file_pin, new_json, read_json,
                           require, safe_path)
from workflow_artifact import compare_export, _git, _relative_path
from frozen_check_runtime import read_grade, validate_check


def disjoint(a, b):
    require(a != b and not a.is_relative_to(b) and not b.is_relative_to(a),
            'acceptance inputs/output must be disjoint')


def validate_command(argv, paths):
    name = Path(argv[0]).stem.lower()
    require(name not in {'bash', 'sh', 'dash', 'cmd', 'powershell', 'pwsh', 'env', 'py'},
            'shell/launcher commands are unsupported')
    python = re.fullmatch(r'(?:python(?:\d+(?:\.\d+)*)?w?|pypy\d*)', name)
    if python or name == 'node':
        allowed = {'-I', '-B', '-u', '-s', '-S', '-E'} if python else {'--no-warnings'}
        remaining = list(argv[1:])
        while remaining and remaining[0] in allowed:
            remaining.pop(0)
        require(remaining and not remaining[0].startswith('-'),
                'explicit interpreter script required; inline/module/opaque flags unsupported')
        script = safe_path(remaining[0], must_exist=True)
        require(script.is_file() and str(script) in paths, 'interpreter checker script must be pinned')
    for argument in argv[1:]:
        value = argument.split('=', 1)[1] if argument.startswith('--') and '=' in argument else argument
        if '{artifact}' not in value and '{evidence}' not in value and Path(value).is_absolute():
            path = safe_path(value)
            require(not path.is_file() or str(path) in paths, 'absolute check input must be pinned')


def validate(config, source, output):
    require(type(config) is dict and set(config) == {'schema_version', 'allow_eol', 'checks'}
            and type(config['schema_version']) is int and config['schema_version'] in (1, 2),
            'invalid acceptance configuration')
    require(type(config['allow_eol']) is list and len(config['allow_eol']) <= 128,
            'invalid explicit EOL policy')
    for name in config['allow_eol']:
        _relative_path(name, prefix=True)
    require(type(config['checks']) is list and 1 <= len(config['checks']) <= 16,
            'one to sixteen independent checks required')
    identities = set()
    for check in config['checks']:
        fields = {'id', 'argv', 'pins', 'timeout_secs'}
        if config['schema_version'] == 2:
            fields.add('runtime')
        require(type(check) is dict and set(check) == fields,
                'invalid check fields')
        identity = check['id']
        require(type(identity) is str and re.fullmatch('[a-zA-Z0-9_-]{1,64}', identity)
                and identity not in identities, 'invalid/duplicate check ID')
        identities.add(identity)
        argv = check['argv']
        require(type(argv) is list and 1 <= len(argv) <= 64 and all(
            type(x) is str and x and len(x) <= 8192 and not any(ord(c) < 32 for c in x)
            for x in argv), 'literal bounded argv required')
        require(type(check['timeout_secs']) is int and 1 <= check['timeout_secs'] <= 3600,
                'invalid check deadline')
        if config['schema_version'] == 2:
            validate_check(check, source, output)
        require(type(check['pins']) is list and 1 <= len(check['pins']) <= 128,
                'external executable/checker pins required')
        paths = set()
        for pin in check['pins']:
            path = check_pin(pin)
            disjoint(path, source)
            disjoint(path, output)
            require(str(path) not in paths, 'duplicate check pin')
            paths.add(str(path))
        require(str(safe_path(argv[0], must_exist=True)) in paths,
                'check executable must be pinned')
        require(not argv[0].lower().endswith(('.cmd', '.bat', '.ps1')),
                'native executable/interpreter required')
        validate_command(argv, paths)


def runtime_pins():
    return [file_pin(p) for p in [Path(__file__), ROOT / 'scripts/workflow_artifact.py',
                                 ROOT / 'scripts/frozen_check_runtime.py', ROOT / 'scripts/frozen_runtime_tree.py',
                                 ROOT / 'research/autonomy/evidence_inventory.py',
                                 ROOT / 'research/factory-bridge/bridge_common.py']]


class UnknownProcessEffect(ValueError):
    pass


def process(command, directory, timeout, *, allow_uncertain=False):
    try:
        result = capture(command, directory, timeout)
    except (Exception, KeyboardInterrupt) as error:
        raise UnknownProcessEffect('capture interrupted/failed; inspect retained evidence') from error
    if not allow_uncertain and (result['unknown_effect'] or result['timed_out'] or result['output_limit_exceeded']):
        raise UnknownProcessEffect('process effects uncertain; inspect retained evidence')
    return result


def evidence_pins(output):
    roots = []
    limit = MAX_EVIDENCE_ENTRIES - int(not (output / 'result.json').exists())
    with os.scandir(output) as entries:
        for count, entry in enumerate(entries, 1):
            require(count <= limit, 'evidence output root entry limit')
            if entry.name.startswith('check-') or entry.name in {'clone', 'checkout'}:
                roots.append(Path(entry.path))
    return inventory_files(roots)


def recheck_inputs(config, config_pin, tools, source, output, result):
    for pin in tools + [config_pin] + [p for c in config['checks'] for p in c['pins']]:
        check_pin(pin)
    if config['schema_version'] == 2:
        for check in config['checks']:
            validate_check(check, source, output)
    if 'identity' in result:
        result['identity_after'] = compare_export(source, Path(result['artifact']), result['commit'],
                                                  eol_paths=config['allow_eol'])
        require(result['identity'] == result['identity_after'], 'candidate/export drift during checks')


def run(config_path, config_sha256, output, *, allow_trusted_local=False, source=None):
    require(allow_trusted_local is True, 'trusted-local consent required')
    source = safe_path(Path.cwd() if source is None else source, must_exist=True)
    output = safe_path(output)
    config_path = safe_path(config_path, must_exist=True)
    require(re.fullmatch('sha256:[0-9a-f]{64}', config_sha256 or ''), 'literal configuration digest required')
    config_pin = file_pin(config_path)
    require(config_pin['sha256'] == config_sha256, 'configuration bytes changed')
    config = read_json(config_path)
    disjoint(source, output)
    disjoint(config_path, source)
    disjoint(config_path, output)
    validate(config, source, output)
    tools = runtime_pins()
    commit = _git(source, 'rev-parse', 'HEAD').decode().strip()
    require(not _git(source, 'status', '--porcelain', '--untracked-files=all'), 'candidate is not clean')
    output.mkdir(exist_ok=False)
    result = {'schema_version': 1, 'passed': False, 'runtime_qualified': False,
              'source': str(source), 'artifact': str(output / 'artifact'), 'commit': commit,
              'config': config_pin, 'runtime': tools, 'checks': [], 'unknown_effect': False,
              'scope': 'approved-independent-checks-only', 'model_qualified': False}
    new_json(output / 'intent.json', result)
    try:
        git = shutil.which('git')
        require(git is not None, 'Git unavailable')
        cloned = process([git, '--no-replace-objects', '-c', 'core.autocrlf=false', 'clone', '--no-hardlinks', '--no-checkout',
                          str(source), str(output / 'artifact')], output / 'clone', 60)
        require(cloned['exit_code'] == 0, 'clean export clone failed')
        checked = process([git, '--no-replace-objects', '-c', 'core.autocrlf=false', '-C', result['artifact'], 'checkout',
                           '--detach', commit], output / 'checkout', 60)
        require(checked['exit_code'] == 0, 'exact-commit checkout failed')
        result['identity'] = compare_export(source, output / 'artifact', commit,
                                            eol_paths=config['allow_eol'])
        for ordinal, check in enumerate(config['checks']):
            check_pin(config_pin)
            if config['schema_version'] == 2:
                validate_check(check, source, output)
            for pin in tools + check['pins']:
                check_pin(pin)
            evidence = output / ('check-%02d' % ordinal)
            argv = [x.replace('{artifact}', result['artifact']).replace('{evidence}', str(evidence))
                    for x in check['argv']]
            captured = process(argv, evidence, check['timeout_secs'], allow_uncertain=True)
            valid = (captured['exit_code'] == 0 and not captured['unknown_effect']
                     and not captured['timed_out'] and not captured['output_limit_exceeded'])
            result['unknown_effect'] |= (captured['unknown_effect'] or captured['timed_out']
                                         or captured['output_limit_exceeded'])
            item = {'id': check['id'], 'exit_code': captured['exit_code'],
                    'passed': valid, 'process': file_pin(evidence / 'process.json')}
            if config['schema_version'] == 2:
                try:
                    item['grade'] = read_grade(evidence, check['runtime'], Path(result['artifact']))
                    valid = valid and item['grade']['passed']
                    result['unknown_effect'] |= item['grade']['unknown_effect']
                except (Exception, KeyboardInterrupt):
                    valid = False
                    result['unknown_effect'] = True
                    item['grade'] = {'passed': False, 'status': 'unknown', 'unknown_effect': True,
                                     'failed_check': 'missing-or-invalid-grader-result'}
            item['passed'] = valid
            result['checks'].append(item)
            require(valid, 'independent check failed: ' + check['id'])
        result.update(passed=True, runtime_qualified=True)
    except (Exception, KeyboardInterrupt) as error:
        result.update(passed=False, runtime_qualified=False, error=type(error).__name__ + ': ' + str(error))
        if isinstance(error, (KeyboardInterrupt, UnknownProcessEffect)):
            result['unknown_effect'] = True
    try:
        recheck_inputs(config, config_pin, tools, source, output, result)
        result['input_integrity'] = {'passed': True}
    except (Exception, KeyboardInterrupt) as error:
        result.update(passed=False, runtime_qualified=False, infrastructure_failure='frozen-input-drift')
        result['input_integrity'] = {'passed': False, 'error': type(error).__name__ + ': ' + str(error)}
        result['unknown_effect'] |= isinstance(error, KeyboardInterrupt)
        for check in result['checks']:
            if 'grade' in check:
                check['reported_grade'] = check['grade']
                check['grade'] = {'passed': False, 'status': 'unknown' if result['unknown_effect'] else 'infrastructure_failure',
                                  'unknown_effect': result['unknown_effect'], 'failed_check': 'frozen-input-drift'}
                check['passed'] = False
    try:
        result['evidence'] = evidence_pins(output)
    except (Exception, KeyboardInterrupt) as error:
        result.update(passed=False, runtime_qualified=False, unknown_effect=True, evidence=[],
                      evidence_inventory_error=type(error).__name__ + ': ' + str(error))
    new_json(output / 'result.json', result)
    return result


def verify(directory):
    output = safe_path(directory, must_exist=True)
    result = read_json(output / 'result.json')
    require(result.get('passed') is True and result.get('runtime_qualified') is True
            and result.get('unknown_effect') is False and result.get('input_integrity') == {'passed': True},
            'no accepted terminal delivery')
    source = safe_path(result['source'], must_exist=True)
    config_path = check_pin(result['config'])
    config = read_json(config_path)
    validate(config, source, output)
    require(result['runtime'] == runtime_pins(), 'acceptance runtime changed')
    for pin in result['runtime'] + result['evidence']:
        check_pin(pin)
    require(result['evidence'] == evidence_pins(output), 'process evidence set changed')
    require([c['id'] for c in result['checks']] == [c['id'] for c in config['checks']],
            'check coverage changed')
    for ordinal, check in enumerate(result['checks']):
        receipt = read_json(check_pin(check['process']))
        require(check['passed'] is True and check['exit_code'] == 0 and receipt['exit_code'] == 0
                and receipt['valid'] is True and receipt['pipes_complete'] is True
                and not receipt['unknown_effect'] and not receipt['timed_out']
                and not receipt['output_limit_exceeded'], 'invalid retained process evidence')
        original = config['checks'][ordinal]
        if config['schema_version'] == 2:
            grade = read_grade(output / ('check-%02d' % ordinal), original['runtime'], Path(result['artifact']))
            require(grade == check['grade'] and grade['passed'], 'retained app grading changed')
        expected = [x.replace('{artifact}', result['artifact']).replace('{evidence}', str(output / ('check-%02d' % ordinal)))
                    for x in original['argv']]
        require(receipt['command'] == expected, 'retained check command changed')
        for name in ('stdout', 'stderr'):
            pin = file_pin(output / ('check-%02d' % ordinal) / (name + '.bin'))
            require({k: pin[k] for k in ('sha256', 'byte_len')} == receipt[name], 'retained stream mismatch')
    identity = compare_export(source, Path(result['artifact']), result['commit'], eol_paths=config['allow_eol'])
    require(identity == result['identity'] == result['identity_after'], 'accepted artifact changed')
    return {'passed': True, 'runtime_qualified': True, 'commit': result['commit'],
            'artifact': result['artifact'], 'checks': len(result['checks']), 'read_only': True}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='action', required=True)
    execute = commands.add_parser('run')
    execute.add_argument('--config', type=Path, required=True)
    execute.add_argument('--config-sha256', required=True)
    execute.add_argument('--output', type=Path, required=True)
    execute.add_argument('--allow-trusted-local', action='store_true')
    readback = commands.add_parser('verify')
    readback.add_argument('--directory', type=Path, required=True)
    args = parser.parse_args()
    require(not sys.flags.optimize, 'optimized Python unsupported')
    report = (run(args.config, args.config_sha256, args.output, allow_trusted_local=args.allow_trusted_local)
              if args.action == 'run' else verify(args.directory))
    from bridge_common import canonical
    sys.stdout.buffer.write(canonical(report) + b'\n')
    return 0 if report['passed'] else 2


if __name__ == '__main__':
    try:
        raise SystemExit(main())
    except (OSError, ValueError, RuntimeError) as error:
        sys.stderr.write('artifact acceptance refused: ' + str(error) + '\n')
        raise SystemExit(2)
