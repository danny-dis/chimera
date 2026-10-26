"""Real native unattended Factory journey with clean-export final acceptance.

Deterministic authored worker fixture; NOT an AI generation qualification.
"""
import argparse
import hashlib
from pathlib import Path
import shlex
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(ROOT / 'research/autonomy'), str(ROOT / 'research/factory-bridge'), str(ROOT / 'scripts')]
from bridge_common import capture, file_pin, new_json, new_bytes, read_json, require, canonical
from native_binding import verify_native
from factory_artifact_acceptance import verify
from workflow_artifact import _git


def quote(command):
    return ' '.join(shlex.quote(str(x).replace('\\', '/')) for x in command)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--build-receipt', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--allow-trusted-local-fixtures', action='store_true')
    args = parser.parse_args()
    require(args.allow_trusted_local_fixtures, 'explicit trusted-local fixture consent required')
    require(not sys.flags.optimize, 'optimized Python unsupported')
    binding = verify_native(args.build_receipt, 'factory')
    output = args.output.absolute()
    output.mkdir(exist_ok=False)
    new_json(output / 'native-binding.json', binding)
    status = {'schema_version': 1, 'passed': False, 'kind': 'deterministic-not-model-generation',
              'model_qualified': False, 'commands': [], 'checks': []}

    def invoke(argv, label):
        result = capture([str(x) for x in argv], output / label, 900)
        status['commands'].append({'label': label, 'argv': [str(x) for x in argv],
                                   'exit_code': result['exit_code'],
                                   'process': file_pin(output / label / 'process.json')})
        require(result['exit_code'] == 0 and not result['unknown_effect']
                and not result['timed_out'] and not result['output_limit_exceeded'],
                'command failed/uncertain: ' + label)
        return result

    try:
        repo = output / 'input'
        repo.mkdir()
        for command in [('init', '-q'), ('config', 'user.name', 'Fixture'),
                        ('config', 'user.email', 'fixture@example.invalid'),
                        ('config', 'commit.gpgsign', 'false')]:
            _git(repo, *command)
        new_bytes(repo / '.gitattributes', b'* text eol=lf\n')
        new_bytes(repo / '.gitignore', b'__pycache__/\n*.db\n')
        new_bytes(repo / 'README.md', b'Authored Factory autonomy diagnostic.\n')
        _git(repo, 'add', '.gitattributes', '.gitignore', 'README.md')
        _git(repo, 'commit', '-qm', 'authored fixture baseline')
        base = _git(repo, 'rev-parse', 'HEAD').decode().strip()
        evaluator = ROOT / 'examples/task-tracker/evaluate.py'
        worker = ROOT / 'examples/autonomy/worker.py'
        config = {'schema_version': 1, 'allow_eol': [], 'checks': [
            {'id': 'http-and-restart', 'argv': [sys.executable, '-I', '-B', str(evaluator),
                'full', '--repo', '{artifact}'],
             'pins': [file_pin(sys.executable), file_pin(evaluator)], 'timeout_secs': 120}]}
        config_path = output / 'delivery-checks.json'
        new_json(config_path, config)
        config_digest = file_pin(config_path)['sha256']
        finalizer = ROOT / 'scripts/factory_artifact_acceptance.py'
        final_command = quote([sys.executable, '-B', finalizer, 'run', '--config', config_path,
                               '--config-sha256', config_digest, '--output', output / 'delivery',
                               '--allow-trusted-local'])
        nodes = []
        for node, dependency, mode, name in [('storage', [], 'storage', 'storage.py'),
                                            ('api', ['storage'], 'api', 'server.py'),
                                            ('ui', ['api'], 'full', 'index.html')]:
            criterion = 'Independent ' + mode + ' behavior and persistence checks pass'
            spec = output / (node + '.md')
            new_bytes(spec, ('# Spec: [' + node + '] task-tracker\n## Goal\n'
                            'Implement the scoped task-tracker component.\n## Acceptance Criteria\n- [ ] '
                            + criterion + '\n## Constraints\n- Write only ' + name + '.\n').encode())
            check = quote([sys.executable, '-I', '-B', evaluator, mode])
            new_json(Path(str(spec) + '.checks.json'), {'schema_version': 1,
                     'policy_id': 'autonomy-task-tracker-v1', 'checks': [{
                         'criterion_id': 'criterion-1', 'criterion_text': criterion,
                         'evaluator_id': 'external-real-process-v1', 'command': check}]})
            nodes.append({'id': node, 'depends_on': dependency, 'spec': str(spec),
                          'test_command': check, 'owns': [name]})
        plan = output / 'plan.json'
        new_json(plan, {'schema_version': 1, 'nodes': nodes, 'final_command': final_command,
                        'repair': {'max_repairs': 1}})
        inputs = [plan, config_path, evaluator, worker, finalizer,
                  ROOT / 'scripts/workflow_artifact.py',
                  *list((ROOT / 'examples/task-tracker/templates').glob('*')),
                  *[Path(p) for n in nodes for p in (n['spec'], n['spec'] + '.checks.json')]]
        pins = [file_pin(p) for p in inputs if p.is_file()]
        run = [binding['binary']['path'], 'workflow', 'run', '--plan', plan, '--repo', repo,
               '--state-dir', output / 'state', '--worker-program', sys.executable,
               '--worker-arg', worker, '--allow-trusted-local', '--worker-timeout-secs', '60']
        invoke(run, 'unattended')
        state = read_json(output / 'state/state.json')
        require(state['accepted'] is True and all(n['status'] == 'accepted' for n in state['nodes'].values()),
                'native workflow did not accept entire app')
        delivery = verify(output / 'delivery')
        require(delivery['commit'] == state['current_commit'], 'delivery not bound to accepted native commit')
        native_log = state['nodes']['api']['run_log']
        api_log = output / 'state/runs' / (state['nodes']['api']['attempt'] + '.jsonl')
        require(native_log in (str(api_log), '\\\\?\\' + str(api_log)),
                'native API log is not the expected owned attempt path')
        first = read_json(api_log.with_suffix('.attempt-1.acceptance.json'))
        second = read_json(api_log.with_suffix('.attempt-2.acceptance.json'))
        require(first['status'] == 'failed' and second['status'] == 'passed', 'seeded defect not repaired')
        before = {str(p): file_pin(p) for p in (output / 'state').rglob('*') if p.is_file()}
        invoke(run, 'accepted-resume')
        after = {str(p): file_pin(p) for p in (output / 'state').rglob('*') if p.is_file()}
        require(before == after, 'accepted resume changed state or replayed work')
        require(_git(repo, 'rev-parse', 'HEAD').decode().strip() == base
                and not _git(repo, 'status', '--porcelain'), 'input repository changed')
        require(pins == [file_pin(p['path']) for p in pins], 'frozen contract/helper bytes changed')
        require(binding == verify_native(args.build_receipt, 'factory'), 'native binding changed')
        status.update(passed=True, commit=state['current_commit'], artifact=delivery['artifact'],
                      input_pins=pins, checks=['native-unattended-dependencies', 'seeded-defect-rejected',
                      'bounded-native-repair', 'clean-git-export', 'actual-http-and-restart',
                      'artifact-commit-binding', 'accepted-resume-no-replay', 'original-repo-preserved',
                      'frozen-inputs-preserved', 'native-source-binding'])
    except (Exception, KeyboardInterrupt) as error:
        status['error'] = type(error).__name__ + ': ' + str(error)
    new_json(output / 'receipt.json', status)
    sys.stdout.buffer.write(canonical(status) + b'\n')
    return 0 if status['passed'] else 2


if __name__ == '__main__':
    raise SystemExit(main())
