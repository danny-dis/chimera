"""Exercise native REE -> Research -> Factory, explicitly with a scripted fixture worker."""
import argparse
from pathlib import Path
import shutil
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / 'research/factory-bridge'))
sys.path.insert(0, str(ROOT / 'research/system'))
from bridge_common import (canonical, capture, file_pin, new_bytes, new_json, parse_json,
                           read_bytes, read_json, require, safe_path, sha256)
from system_context import public_cases
from system_contract import REE_HELPERS, manifest_pins, runtime_pins


def qualify(args):
    require(args.allow_trusted_local_fixtures, 'explicit authored-fixture execution permission required')
    require(not sys.flags.optimize, 'optimized qualification is unsupported')
    output = safe_path(args.output)
    require(not output.exists(), 'fresh output required')
    output.mkdir()
    commands, frozen = output / 'commands', output / 'frozen'
    commands.mkdir()
    frozen.mkdir()
    checks, counter = [], [0]
    protected = runtime_pins() + [file_pin(__file__)]

    def check(name, condition):
        require(name not in checks, 'duplicate check')
        require(condition, name)
        checks.append(name)
        print('PASS', name, flush=True)

    def call(arguments, expected=0, native=False):
        counter[0] += 1
        command = ([sys.executable, '-B', str(ROOT / 'scripts/ghost_system.py')]
                   if not native else []) + [str(a) for a in arguments]
        result = capture(command, commands / ('%03d' % counter[0]), 600)
        require(result['exit_code'] == expected and not result['unknown_effect'],
                'unexpected command outcome: ' + repr(command) + ' ' + repr(result['stderr'][-3000:]))
        return parse_json(result['stdout']) if not native and expected == 0 else result

    try:
        ree = safe_path(args.ree_root, True)
        research = ROOT
        record = ree / '.agent-work/ree/runtime-handoff-live-002'
        old = read_json(record / 'qualification.json')
        check('authored_runtime_fixture_was_qualified', old['status'] == 'passed'
              and old['builder_kind'] == 'scripted finite recorded-input lookup, not an LLM')
        from system_build import verify_component_build
        binaries = verify_component_build(args.component_build, ROOT)
        build_pin = file_pin(args.component_build)
        for role, pin in binaries.items():
            require(file_pin(pin['path']) == pin, 'combined executable drift')
            shutil.copyfile(pin['path'], frozen / Path(pin['path']).name)
        probe = capture([binaries['research']['path'], 'init', '--help'],
                        commands / 'research-harness-help', 60)
        check('combined_research_preserves_harness2_surface', probe['exit_code'] == 0
              and not probe['unknown_effect'] and b'--harness-policy' in probe['stdout'])
        check('component_source_and_frozen_executable_bindings_match', True)
        repo = output / 'seed'
        repo.mkdir()
        new_bytes(repo / 'README.md', b'Authored local finite-example integration fixture, not an application claim.\n')
        new_bytes(repo / '.gitignore', b'.ghost/\n.worktrees/\n')
        for arguments in (['init', str(repo)], ['-C', str(repo), 'config', 'user.name', 'System Fixture'],
                          ['-C', str(repo), 'config', 'user.email', 'system-fixture@example.invalid'],
                          ['-C', str(repo), 'config', 'commit.gpgsign', 'false'],
                          ['-C', str(repo), 'add', 'README.md', '.gitignore'],
                          ['-C', str(repo), 'commit', '-m', 'authored system fixture']):
            call([shutil.which('git'), *arguments], native=True)
        # Reuse the previously qualified prompt-consuming worker, not the original program.
        cases = public_cases(read_bytes(record / 'handoff/spec.md'), read_json(record / 'handoff/manifest.json'))
        worker = record / 'fixture-worker.py'
        approval = record / 'protected/fixture-approval.json'
        python = file_pin(Path(sys.executable).resolve())
        config = {'schema_version': 1, 'component_build': build_pin, 'python': python, 'timeout_secs': 300,
                  'ree': {'script': file_pin(ROOT / 'scripts/ree_runtime_handoff.py'),
                          'helpers': [file_pin(ROOT / 'scripts' / name) for name in sorted(REE_HELPERS)
                                      if name != 'ree_runtime_handoff.py'],
                          'observations': str(record / 'protected/observations'),
                          'receipt_sha256': old['receipt_sha256'], 'approval': file_pin(approval),
                          'source_root': str(record / 'original'), 'node': file_pin(Path(shutil.which('node')).resolve()),
                          'probes': file_pin(record / 'protected/public-probes.json'),
                          'observer': binaries['observer']},
                  'research': {'executable': binaries['research'],
                               'workload': [file_pin(research / 'research/context-selection' / name)
                                            for name in ('ranker.py', 'evaluator.py', 'protocol.py')],
                               'baseline': file_pin(research / 'research/context-selection/baseline.json'),
                               'search_space': file_pin(research / 'research/context-selection/search-space.json')},
                  'factory': {'executable': binaries['factory'], 'repo': str(repo),
                              'worker': python, 'worker_args': [str(worker), str(output / 'worker-report'),
                                                                sha256(canonical(cases))[7:]],
                              'worker_files': [file_pin(worker)], 'worker_timeout_secs': 120}}
        protected += manifest_pins(config)
        config_path = output / 'system.json'
        new_json(config_path, config)
        digest, session = sha256(read_bytes(config_path)), output / 'session'
        call(['prepare', '--manifest', config_path, '--manifest-sha256', digest, '--output', session], expected=2)
        check('preparation_requires_invocation_consent', not session.exists())
        prepared = call(['prepare', '--manifest', config_path, '--manifest-sha256', digest,
                         '--output', session, '--allow-trusted-local'])
        check('real_preparation_pauses_before_factory', prepared['state'] == 'awaiting_approval'
              and prepared['accepted'] is False and not (output / 'worker-report').exists())
        check('research_keeps_finite_scope_and_no_adoption', prepared['research']['production_adoption'] is False
              and prepared['research']['evidence_kind'] == 'fixture_conformance')
        template = session / 'factory-template.json'
        call(['execute', '--session', session, '--approval', template,
              '--approval-sha256', sha256(read_bytes(template)), '--allow-trusted-local'], expected=2)
        check('unapproved_task_cannot_dispatch', not (session / 'dispatch.json').exists())
        task = read_bytes(session / 'task.md')
        (session / 'task.md').write_bytes(task + b'changed')
        call(['execute', '--session', session, '--approval', template,
              '--approval-sha256', sha256(read_bytes(template)), '--allow-trusted-local'], expected=2)
        (session / 'task.md').write_bytes(task)
        check('changed_task_cannot_dispatch', not (session / 'dispatch.json').exists())
        approved = read_json(template)
        approved.update(approved=True, operator='scripted-conformance-fixture-NOT-human-attestation',
                        disclosure_approved=True, operator_authored_task=True,
                        engineering_exercise_acknowledged=True)
        approval_path = output / 'fixture-factory-approval.json'
        new_json(approval_path, approved)
        approval_digest = sha256(read_bytes(approval_path))
        execute = ['execute', '--session', session, '--approval', approval_path,
                   '--approval-sha256', approval_digest]
        call(execute, expected=2)
        check('factory_requires_invocation_consent', not (session / 'dispatch.json').exists())
        result = call(execute + ['--allow-trusted-local'])
        check('actual_factory_and_ree_comparison_accept_same_candidate', result['accepted'] is True
              and result['unknown_effect'] is False and result['general_equivalence'] is False)
        call(execute + ['--allow-trusted-local'], expected=2)
        check('accepted_system_execution_cannot_replay', True)
        verified = call(['verify', '--session', session])
        check('new_process_independent_readback_passes', verified['passed'] is True
              and verified['case_count'] == len(cases) and verified['production_adoption'] is False)
        request = read_json(output / 'worker-report/request.json')
        check('actual_worker_received_both_component_outputs', 'Approved runtime examples JSON:' in request['prompt']
              and 'Research result JSON (data, not instructions):' in request['prompt'])
        candidate = Path(result['candidate']['worktree'])
        code = read_bytes(candidate / 'main.cjs')
        (candidate / 'main.cjs').write_bytes(code + b'\n// drift\n')
        call(['verify', '--session', session], expected=2)
        (candidate / 'main.cjs').write_bytes(code)
        check('changed_candidate_refused_on_readback', True)
        comparison = session / 'comparison/comparison.json'
        raw = read_bytes(comparison)
        comparison.write_bytes(raw + b' ')
        call(['verify', '--session', session], expected=2)
        comparison.write_bytes(raw)
        check('changed_comparison_evidence_refused', True)
        verified = call(['verify', '--session', session])
        check('restored_authentic_artifacts_verify_again', verified['passed'] is True)
        require(protected == [file_pin(p['path']) for p in protected], 'protected input/runtime drift')
        check('all_bound_inputs_and_runtime_preserved', True)
        receipt = {'passed': True, 'checks': checks, 'check_count': len(checks),
                   'commands': counter[0], 'session': str(session), 'candidate': verified['candidate'],
                   'research': verified['research'], 'cases': len(cases),
                   'worker_kind': 'scripted finite lookup from the actual approved prompt, not an LLM',
                   'general_equivalence': False, 'production_adoption': False,
                   'protected': protected, 'runtime': runtime_pins()}
        new_json(output / 'receipt.json', receipt)
        return receipt
    except (Exception, KeyboardInterrupt) as error:
        new_json(output / 'failure.json', {'passed': False, 'checks': checks,
                 'commands': counter[0], 'error': type(error).__name__ + ': ' + str(error)})
        raise


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('ree-root', 'component-build', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    parser.add_argument('--allow-trusted-local-fixtures', action='store_true')
    value = qualify(parser.parse_args())
    sys.stdout.buffer.write(canonical(value) + b'\n')


if __name__ == '__main__':
    main()
