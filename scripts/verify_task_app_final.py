"""Authored task apps through real native final_command; never model qualification."""
import argparse
import hashlib
from pathlib import Path
import shlex
import sys

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(ROOT/'scripts'), str(ROOT/'research/factory-bridge'),
                str(ROOT/'research/system'), str(ROOT/'examples/task-tracker/challenges')]
from bridge_common import capture, check_pin, file_pin, new_bytes, new_json, read_json, require, safe_path
from frozen_check_runtime import acceptance_config, make_manifest, validate_runtime
from factory_artifact_acceptance import verify
from fixtures import CASES, materialize
from system_build import native_inventory
from workflow_artifact import _git


def quote(argv):
    return ' '.join(shlex.quote(str(x).replace('\\', '/')) for x in argv)


def native_binding(receipt):
    pin = file_pin(receipt)
    value = read_json(receipt)
    require(type(value) is dict and value.get('passed') is True
            and value['source_before'] == value['source_after'] == native_inventory(ROOT),
            'native build source binding failed')
    process = read_json(check_pin(value['process']))
    require(process['valid'] is True and type(process['exit_code']) is int and process['exit_code'] == 0
            and process['pipes_complete'] is True and process.get('unknown_effect') is False
            and process.get('timed_out') is False and process.get('output_limit_exceeded') is False,
            'native build process incomplete')
    command = value['command']
    require(type(command) is list and command and type(command[0]) is str
            and Path(command[0]).stem == 'cargo' and Path(command[0]).is_absolute(), 'native Cargo executable required')
    expected = [command[0], '--config', 'build.jobs=1', 'build', '--manifest-path', str(ROOT/'Cargo.toml'),
                '-p', 'ghost-cli', '--bin', 'ghost-cli', '--locked', '--offline', '--message-format=json']
    require(command == process['command'] == expected, 'native build command differs')
    check_pin(value['binary'])
    event = value['compiler_artifact']
    require(event['reason'] == 'compiler-artifact' and event['target']['name'] == 'ghost-cli'
            and event['target']['kind'] == ['bin'] and event['profile']['test'] is False, 'wrong native artifact')
    log = check_pin(value['build_stdout'])
    source_executable = check_pin(value['source_executable'])
    require(source_executable == Path(event['executable'])
            and all(value['source_executable'][k] == value['binary'][k] for k in ('sha256', 'byte_len')),
            'retained binary is not the Cargo artifact copy')
    process_directory = Path(value['process']['path']).parent
    require(log == process_directory/'stdout.bin'
            and {k: value['build_stdout'][k] for k in ('sha256', 'byte_len')} == process['stdout'],
            'native build stdout is not the captured stream')
    for name in ('stdout', 'stderr'):
        stream = file_pin(process_directory/(name+'.bin'))
        require({k: stream[k] for k in ('sha256', 'byte_len')} == process[name], 'native build stream changed')
    from bridge_common import parse_json, read_bytes
    events = [parse_json(line) for line in read_bytes(log).splitlines()]
    require(event in events, 'native build artifact event missing')
    check_pin(pin)
    return {'receipt': pin, 'binary': value['binary'], 'native_sources': value['source_after']}


def invoke(argv, output, timeout=300):
    result = capture([str(x) for x in argv], output, timeout)
    receipt = read_json(output/'process.json')
    require(receipt['valid'] and receipt['pipes_complete'] and not result['unknown_effect']
            and not result['timed_out'] and not result['output_limit_exceeded'], 'incomplete/uncertain process')
    return result


def prepare_case(case, name, runtime_pin, app_python):
    case.mkdir()
    repo = case/'input'
    mapping = materialize(name, repo)
    new_bytes(repo/'.gitattributes', b'* -text\n')
    new_bytes(repo/'.gitignore', b'__pycache__/\n*.db\n')
    for command in [('init', '-q'), ('config', 'user.name', 'Fixture'),
                    ('config', 'user.email', 'fixture@example.invalid'), ('config', 'commit.gpgsign', 'false')]:
        _git(repo, *command)
    files = [p.relative_to(repo).as_posix() for p in repo.rglob('*') if p.is_file() and '.git' not in p.parts]
    _git(repo, 'add', *files)
    _git(repo, 'commit', '-qm', 'authored task-app challenge baseline')
    base = _git(repo, 'rev-parse', 'HEAD').decode().strip()
    config = case/'checks.json'
    new_json(config, acceptance_config(runtime_pin, hashlib.sha256(name.encode()).hexdigest()[:32], mapping))
    worker = case/'worker.py'
    new_bytes(worker, b"import json,sys\nfrom pathlib import Path\nr=json.load(sys.stdin)\np=Path(r['workspace'])\nassert p.resolve()==Path.cwd().resolve()\n(p/'factory-proof.txt').write_bytes(b'verified-final-hook-fixture\\n')\nprint(json.dumps({'type':'final','message':'Authored marker written; independent final hook decides acceptance'}))\n")
    checker = case/'marker_check.py'
    new_bytes(checker, b"from pathlib import Path\nassert Path('factory-proof.txt').read_bytes()==b'verified-final-hook-fixture\\n'\n")
    criterion = 'The authored acceptance marker contains verified-final-hook-fixture'
    spec = case/'marker.md'
    new_bytes(spec, ('# Spec: final-hook fixture\n## Goal\nWrite the authored marker only.\n'
                     '## Acceptance Criteria\n- [ ] '+criterion+'\n## Constraints\n- Write only factory-proof.txt.\n').encode())
    command = quote([app_python, '-I', '-B', checker])
    new_json(Path(str(spec)+'.checks.json'), {'schema_version': 1, 'policy_id': 'c05b-authored-final-hook-v1',
             'checks': [{'criterion_id': 'criterion-1', 'criterion_text': criterion,
                         'evaluator_id': 'external-authored-marker-v1', 'command': command}]})
    final = quote([app_python, '-I', '-B', ROOT/'scripts/factory_artifact_acceptance.py', 'run',
                   '--config', config, '--config-sha256', file_pin(config)['sha256'],
                   '--output', case/'delivery', '--allow-trusted-local'])
    plan = case/'plan.json'
    new_json(plan, {'schema_version': 1, 'nodes': [{'id': 'marker', 'depends_on': [], 'spec': str(spec),
              'owns': ['factory-proof.txt'], 'test_command': command}], 'final_command': final,
              'repair': {'max_repairs': 0}})
    pins = [file_pin(p) for p in [config, worker, checker, spec, Path(str(spec)+'.checks.json'), plan]]
    return repo, plan, worker, base, pins


def run_case(case, name, expected, runtime_pin, binding, app_python):
    repo, plan, worker, base, pins = prepare_case(case, name, runtime_pin, app_python)
    command = [binding['binary']['path'], 'workflow', 'run', '--plan', str(plan), '--repo', str(repo),
               '--state-dir', str(case/'state'), '--worker-program', str(app_python),
               '--worker-arg=-B', '--worker-arg', str(worker), '--worker-timeout-secs', '60', '--allow-trusted-local']
    native = invoke(command, case/'native')
    state = read_json(case/'state/state.json')
    delivery = read_json(case/'delivery/result.json')
    grade = read_json(case/'delivery/check-00/app/result.json')
    require(delivery['unknown_effect'] is False and grade['unknown_effect'] is False
            and delivery.get('input_integrity') == {'passed': True}, 'uncertain effects or changed final inputs: '+name)
    require(all(node['status'] == 'accepted' for node in state['nodes'].values()), 'node acceptance missing')
    require(delivery['commit'] == state['current_commit'], 'final hook is not bound to native candidate')
    if expected is None:
        require(native['exit_code'] == 0 and state['accepted'] is True and delivery['passed'] is True
                and grade['passed'] is True, 'valid authored app rejected: '+name)
        verify(case/'delivery')
    else:
        require(native['exit_code'] != 0 and state['accepted'] is False and delivery['passed'] is False
                and grade['status'] == 'application_failure' and grade['failed_check'] == expected,
                'wrong negative attribution: '+name)
    retained = {str(p): file_pin(p) for p in (case/'state').rglob('*') if p.is_file()}
    before_delivery = file_pin(case/'delivery/result.json')
    resumed = invoke(command, case/'resume')
    require((resumed['exit_code'] == 0) == (expected is None), 'native resume outcome changed')
    require(retained == {str(p): file_pin(p) for p in (case/'state').rglob('*') if p.is_file()}
            and before_delivery == file_pin(case/'delivery/result.json'), 'native replayed terminal work')
    require(_git(repo, 'rev-parse', 'HEAD').decode().strip() == base
            and not _git(repo, 'status', '--porcelain'), 'input repository changed')
    for pin in pins:
        check_pin(pin)
    return {'case': name, 'qualified': True, 'expected_failure': expected, 'grade_status': grade['status'],
            'failed_check': grade['failed_check'], 'checks': grade['checks'], 'commit': delivery['commit'],
            'artifact': delivery['artifact'], 'state': file_pin(case/'state/state.json'),
            'delivery': file_pin(case/'delivery/result.json'), 'grade': file_pin(case/'delivery/check-00/app/result.json'),
            'input_pins': pins, 'input_base': base, 'native_process': file_pin(case/'native/process.json'),
            'resume_process': file_pin(case/'resume/process.json'), 'terminal_resume_no_replay': True}


def qualify(args):
    require(args.allow_trusted_local_fixtures is True, 'explicit trusted-local fixture consent required')
    binding = native_binding(args.native_receipt)
    output = safe_path(args.output)
    output.mkdir(parents=True, exist_ok=False)
    fixture_files = [ROOT/'examples/task-tracker/challenges/fixtures.py']
    fixture_files += [p for name in ('templates', 'challenges/alternate')
                     for p in (ROOT/'examples/task-tracker'/name).rglob('*') if p.is_file()]
    fixture_pins = [file_pin(path) for path in sorted(fixture_files)]
    manifest = make_manifest(args.python_root, args.environment, args.browser)
    new_json(output/'runtime.json', manifest)
    runtime_pin = file_pin(output/'runtime.json')
    report = {'passed': False, 'scope': 'authored-native-final-hook-not-model-generation',
              'model_qualified': False, 'platform_frozen': False, 'binding': binding,
              'runtime': runtime_pin, 'fixture_inputs': fixture_pins, 'expected_cases': dict(CASES), 'cases': []}
    new_json(output/'intent.json', report)
    names = args.cases.split(',') if args.cases else list(CASES)
    require(names and len(set(names)) == len(names) and all(name in CASES for name in names), 'invalid case selection')
    try:
        for name in names:
            for pin in fixture_pins:
                check_pin(pin)
            # Operator reserve, not a measured minimum or isolation guarantee.
            sys.path.append(manifest['launch']['site_packages'])
            import psutil
            available = psutil.virtual_memory().available
            require(available >= 768*1024*1024, 'browser dispatch below operator memory reserve')
            validate_runtime(runtime_pin, output/name/'input', output/name/'delivery')
            item = run_case(output/name, name, CASES[name], runtime_pin, binding, Path(manifest['launch']['app_python']))
            item['available_memory_bytes_at_dispatch'] = available
            report['cases'].append(item)
            new_json(output/name/'case.json', item)
            print({'case': name, 'qualified': True, 'status': item['grade_status']}, flush=True)
        require(binding == native_binding(args.native_receipt), 'native source/binary drift')
        for pin in fixture_pins:
            check_pin(pin)
        validate_runtime(runtime_pin, output/'unowned-source', output/'unowned-delivery')
        report.update(passed=True, complete_registry=(set(names) == set(CASES)))
    except (Exception, KeyboardInterrupt) as error:
        report['error'] = type(error).__name__+': '+str(error)
    new_json(output/'result.json', report)
    print({'passed': report['passed'], 'executed_cases': len(report['cases']), 'result': str(output/'result.json')})
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--native-receipt', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--python-root', type=Path, required=True)
    parser.add_argument('--environment', type=Path, required=True)
    parser.add_argument('--browser', type=Path, required=True)
    parser.add_argument('--cases', help='Diagnostic subset only; full-registry qualification requires all cases')
    parser.add_argument('--allow-trusted-local-fixtures', action='store_true')
    return 0 if qualify(parser.parse_args())['passed'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
