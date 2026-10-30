"""Qualify the real offline Research-to-Factory bridge; scripted engineering fixture only."""
import argparse
import hashlib
from pathlib import Path
import shlex
import shutil
import sys
import time

ROOT = Path(__file__).resolve().parents[1]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / 'research' / 'factory-bridge'))


def bridge_qualification_sources(root):
    from bridge_common import read_bytes
    root = Path(root)
    files = list((root / 'research/factory-bridge').rglob('*.py'))
    files += [root / 'scripts/research_factory_bridge.py',
              root / 'scripts/verify_research_factory_bridge.py']
    return {path: hashlib.sha256(read_bytes(path)).hexdigest() for path in files}


def verify_bridge_qualification_sources(root, expected):
    from bridge_common import require
    require(bridge_qualification_sources(root) == expected,
            'bridge runtime/test/helper source set or bytes changed')


def qualification_research_root(value=None):
    from bridge_common import require, safe_path
    root = safe_path(ROOT if value is None else value, must_exist=True)
    manifest = root / 'docs/validation/ghost-research-adaptive/source-manifest.txt'
    benchmark = root / 'research/context-selection'
    require(manifest.is_file() and benchmark.is_dir(),
            'standalone Research sources missing; pass --research-source-root')
    safe_path(manifest, must_exist=True)
    safe_path(benchmark, must_exist=True)
    return root


def qualification_parser():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--research', required=True, type=Path)
    parser.add_argument('--research-sha256', required=True)
    parser.add_argument('--research-source-root', type=Path,
                        help='Standalone Research checkout with source manifest and registered fixture')
    parser.add_argument('--factory', required=True, type=Path)
    parser.add_argument('--factory-sha256', required=True)
    parser.add_argument('--factory-source-root', required=True, type=Path)
    parser.add_argument('--factory-qualification', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--research-timeout-secs', type=int, default=300,
                        help='Explicit operator Research deadline for this slow shared host')
    parser.add_argument('--allow-trusted-local-fixtures', action='store_true')
    return parser


def qualify_bridge(args):
    from bridge_common import (capture, canonical, file_pin, new_bytes, new_json,
                               parse_json, read_bytes, read_json, require, safe_path, sha256)
    require(args.allow_trusted_local_fixtures, 'explicit local fixture execution consent required')
    require(type(args.research_timeout_secs) is int and 30 <= args.research_timeout_secs <= 600,
            'qualification Research deadline must be 30..600 seconds')
    require(not sys.flags.optimize, 'qualification refuses optimized Python')
    research_root = qualification_research_root(args.research_source_root)
    output = safe_path(args.output)
    require(not output.exists(), 'qualification output exists')
    research, factory = file_pin(args.research), file_pin(args.factory)
    require(research['sha256'] == args.research_sha256, 'Research digest mismatch')
    require(factory['sha256'] == args.factory_sha256, 'Factory digest mismatch')
    factory_root = safe_path(args.factory_source_root, must_exist=True)
    factory_proof = read_json(args.factory_qualification)
    require(factory_proof.get('status') == 'passed', 'Factory qualification did not pass')
    require(factory_proof.get('cli_sha256') == factory['sha256'][7:], 'Factory proof digest mismatch')
    require(Path(factory_proof.get('frozen_cli', '')).samefile(args.factory),
            'Factory proof executable identity mismatch')
    require(factory_proof['source_before'] == factory_proof['source_after'], 'Factory source drift')
    protected = {(factory_root / name): digest for name, digest in factory_proof['source_before'].items()}
    research_manifest = read_json(research_root / 'docs/validation/ghost-research-adaptive/source-manifest.txt')
    protected.update({research_root / name: digest for name, digest in research_manifest['source_files'].items()})
    helper_inventory = bridge_qualification_sources(ROOT)
    protected.update(helper_inventory)

    def source_check():
        verify_bridge_qualification_sources(ROOT, helper_inventory)
        drift = [str(path) for path, digest in protected.items()
                 if hashlib.sha256(read_bytes(path)).hexdigest() != digest]
        require(not drift, 'protected source drift: ' + repr(drift))
        require(file_pin(args.research) == research and file_pin(args.factory) == factory,
                'qualified executable changed')

    source_check()
    output.mkdir()
    new_json(output / 'source-before.json', {str(p): v for p, v in protected.items()})
    commands = output / 'commands'
    commands.mkdir()
    checks, counter = [], [0]
    started = time.monotonic()

    def check(name, condition):
        require(condition, name)
        require(name not in checks, 'duplicate check name')
        checks.append(name)

    def call(argv, expected=0, timeout=None, bridge=True):
        counter[0] += 1
        if timeout is None:
            timeout = args.research_timeout_secs + 120
        command = ([sys.executable, '-B', str(ROOT / 'scripts/research_factory_bridge.py')]
                   if bridge else []) + [str(v) for v in argv]
        result = capture(command, commands / ('%03d' % counter[0]), timeout)
        require(result['exit_code'] == expected and not result['unknown_effect'],
                'unexpected command result: ' + repr(command) + ' ' + repr(result['stderr'][-2000:]))
        return parse_json(result['stdout']) if bridge and expected == 0 else result

    try:
        bridge = output / 'bridge'
        call(['configure', '--root', bridge, '--research', args.research,
              '--research-sha256', args.research_sha256, '--timeout-secs', str(args.research_timeout_secs)])
        check('configured_separate_store', (bridge / 'store').is_dir())
        benchmark = research_root / 'research/context-selection'
        for study in ('ordinary', 'cancelled'):
            call(['submit', '--root', bridge, '--study-id', study,
                  '--benchmark-root', benchmark, '--python', Path(sys.executable).resolve()])
        before = call(['status', '--root', bridge, '--study-id', 'ordinary'])
        check('submission_did_not_dispatch', before['attempts'] == 0 and before['report'] is None)
        call(['run', '--root', bridge, '--study-id', 'ordinary'], expected=2)
        check('run_requires_invocation_consent', not (bridge / 'dispatch/study-ordinary.json').exists())
        report = call(['run', '--root', bridge, '--study-id', 'ordinary', '--allow-trusted-local'])
        check('real_research_completed', report['status'] == 'completed')
        check('real_reconstruction_matches', report['reproduction']['matches'] is True)
        check('native_adoption_remains_false', report['finding']['adoption_eligible'] is False)
        call(['run', '--root', bridge, '--study-id', 'ordinary', '--allow-trusted-local'], expected=2)
        check('completed_campaign_cannot_replay', True)
        current = call(['status', '--root', bridge, '--study-id', 'ordinary'])
        check('fresh_process_status_matches_report', canonical(current['report']) == canonical(report))
        collection = output / 'collection'
        binding = call(['collect', '--root', bridge, '--study-id', 'ordinary', '--output', collection])
        check('collected_native_finding_matches', binding['finding']['finding'] == report['finding'])
        check('raw_evidence_verified', binding['finding']['verified_artifacts'] > 0)
        call(['verify', '--root', bridge, '--collection', collection])
        check('fresh_process_collection_readback', True)
        call(['cancel', '--root', bridge, '--study-id', 'cancelled'])
        cancelled = call(['status', '--root', bridge, '--study-id', 'cancelled'])
        check('prebegin_cancellation_durable', cancelled['status'] == 'cancelled'
              and cancelled['attempts'] == 0 and cancelled['unresolved_attempts'] == [])
        check('cancellation_report_not_success', cancelled['report']['status'] != 'completed')
        cancelled_collection = output / 'cancelled-collection'
        negative = call(['collect', '--root', bridge, '--study-id', 'cancelled',
                         '--output', cancelled_collection])
        check('native_cancelled_report_collectable',
              negative['finding']['report_status'] == 'cancelled'
              and negative['finding']['evidence_scope_source'] == 'native_plan_only')
        call(['verify', '--root', bridge, '--collection', cancelled_collection])
        check('native_cancelled_collection_readback', True)
        tampered = output / 'tampered-collection'
        shutil.copytree(collection, tampered)
        raw = read_bytes(tampered / 'report.json')
        (tampered / 'report.json').write_bytes(b' ' + raw[1:])
        call(['verify', '--root', bridge, '--collection', tampered], expected=2)
        check('same_length_report_mutation_refused', True)

        repo = output / 'seed'
        repo.mkdir()
        new_bytes(repo / 'README.md', b'Operator-owned synthetic engineering fixture.\n')
        new_bytes(repo / '.gitignore', b'.ghost/\n.worktrees/\n')
        for argv in (['init', str(repo)], ['-C', str(repo), 'config', 'user.name', 'Bridge Fixture'],
                     ['-C', str(repo), 'config', 'user.email', 'bridge-fixture@example.invalid'],
                     ['-C', str(repo), 'config', 'commit.gpgsign', 'false'],
                     ['-C', str(repo), 'add', 'README.md', '.gitignore'],
                     ['-C', str(repo), 'commit', '-m', 'authored bridge fixture']):
            call([shutil.which('git')] + argv, bridge=False)
        summary = {'study_id': 'ordinary', 'decision': report['finding']['decision'],
                   'evidence_kind': 'fixture_conformance', 'research_adoption': False}
        worker = output / 'fixture-worker.py'
        worker_text = ('import json,pathlib,sys\nr=json.load(sys.stdin)\np=pathlib.Path(r["workspace"])\n'
                       'p.joinpath("worker-request.json").write_text(json.dumps(r),encoding="utf-8")\n'
                       'p.joinpath("research-summary.json").write_text(json.dumps(' + repr(summary) +
                       '),encoding="utf-8")\nprint(json.dumps({"type":"final","message":"scripted engineering fixture only"}))\n')
        new_bytes(worker, worker_text.encode())
        criterion = 'research-summary.json contains the exact operator-approved summary.'
        spec = output / 'engineering-task.md'
        marker = 'RESEARCH_BRIDGE_ENGINEERING_ONLY'
        new_bytes(spec, ('# Spec: Record reviewed Research experiment outcome\n\n## Goal\n'
                         'Create research-summary.json with the exact approved public summary.\n\n'
                         '## Context\n- ' + marker + '\n- Approved summary: ' + canonical(summary).decode() +
                         '\n- Operator-authored exercise, not research adoption.\n\n## Acceptance Criteria\n- [ ] ' +
                         criterion + '\n\n## Out of Scope\n- Publishing, deployment or model calls.\n').encode())
        checker = output / 'check-summary.py'
        check_text = ('import json,pathlib\np=pathlib.Path.cwd()\n'
                      'assert json.loads(p.joinpath("research-summary.json").read_text())==' + repr(summary) +
                      '\nr=json.loads(p.joinpath("worker-request.json").read_text())\n'
                      'assert ' + repr(marker) + ' in r["prompt"]\n')
        new_bytes(checker, check_text.encode())
        # The checker is separately pinned in worker_files because checks execute this exact file.
        test_cmd = shlex.quote(str(Path(sys.executable).resolve()).replace('\\', '/')) + ' ' + shlex.quote(str(checker).replace('\\', '/'))
        new_json(Path(str(spec) + '.checks.json'), {'schema_version': 1,
                 'policy_id': 'operator-approved-research-handoff-v1', 'checks': [{
                 'criterion_id': 'criterion-1', 'criterion_text': criterion,
                 'evaluator_id': 'trusted-local-summary-v1', 'command': test_cmd}]})
        template_path = output / 'approval-template.json'
        worker_pin = file_pin(Path(sys.executable).resolve())
        template = call(['template', '--root', bridge, '--collection', collection,
                         '--spec', spec, '--factory', args.factory, '--factory-sha256', args.factory_sha256,
                         '--repo', repo, '--worker-program', worker_pin['path'],
                         '--worker-sha256', worker_pin['sha256'], '--worker-arg', worker,
                         '--worker-file', worker, '--worker-file', checker,
                         '--allow-path', 'research-summary.json', '--allow-path', 'worker-request.json',
                         '--test-command', test_cmd, '--output', template_path])
        check('template_has_no_approval', template['approved'] is False and template['operator'] is None
              and template['disclosure_approved'] is False)
        call(['execute', '--root', bridge, '--approval', template_path,
              '--approval-sha256', sha256(read_bytes(template_path)), '--allow-trusted-local'], expected=2)
        check('unapproved_template_does_not_launch_factory', not (repo / '.ghost/runs').exists())
        template.update(approved=True, operator='scripted-qualification-fixture-not-human-attestation',
                        disclosure_approved=True, operator_authored_task=True,
                        engineering_exercise_acknowledged=True)
        approval = output / 'fixture-approval.json'
        new_json(approval, template)
        digest = sha256(read_bytes(approval))
        call(['execute', '--root', bridge, '--approval', approval, '--approval-sha256', digest], expected=2)
        check('factory_requires_invocation_consent', not (repo / '.ghost/runs').exists())
        result = call(['execute', '--root', bridge, '--approval', approval,
                       '--approval-sha256', digest, '--allow-trusted-local'])
        check('factory_verified_typed_pass', result.get('passed') is True)
        logs = list((repo / '.ghost/runs').glob('*.jsonl'))
        check('exactly_one_factory_run', len(logs) == 1)
        call(['execute', '--root', bridge, '--approval', approval,
              '--approval-sha256', digest, '--allow-trusted-local'], expected=2)
        check('approval_replay_refused', len(list((repo / '.ghost/runs').glob('*.jsonl'))) == 1)
        check('original_repo_has_no_generated_summary', not (repo / 'research-summary.json').exists())
        copied_bridge = output / 'input-mutation-bridge'
        shutil.copytree(bridge, copied_bridge)
        copied_collection = output / 'input-mutation-collection'
        call(['collect', '--root', copied_bridge, '--study-id', 'ordinary',
              '--output', copied_collection])
        manifest_ref = report['manifest']
        manifest = read_json(copied_bridge / 'store/artifacts' / (manifest_ref['digest'][7:] + '.json'))
        member = manifest['files']['ranker.py']
        blob = copied_bridge / 'store/artifacts' / (member['digest'][7:] + '.json')
        raw = read_bytes(blob)
        blob.write_bytes(b'X' + raw[1:])
        call(['verify', '--root', copied_bridge, '--collection', copied_collection], expected=2)
        check('native_transitive_input_mutation_invalidates_collection', True)
        original_blob = bridge / 'store/artifacts' / (member['digest'][7:] + '.json')
        check('original_native_input_preserved', sha256(read_bytes(original_blob)) == member['digest'])
        source_check()
        receipt = {'passed': True, 'scope': 'real native offline scripted engineering integration only',
                   'checks': checks, 'check_count': len(checks), 'command_count': counter[0],
                   'elapsed_seconds': time.monotonic() - started, 'research': research, 'factory': factory,
                   'research_source_root': str(research_root),
                   'factory_result': result, 'inference_performed': False,
                   'scientific_qualification': False, 'production_adoption': False,
                   'limitations': ['Pre-Begin cancellation exercised; active cancellation is a separate gate.',
                                   'Source-bound frozen executables reused; no Rust rebuild in this qualifier.',
                                   'Operator declaration is a scripted fixture, not authenticated human approval.',
                                   'No hostile-code sandbox, automatic adoption, merge, push or deployment.']}
        new_json(output / 'receipt.json', receipt)
        return receipt
    except BaseException as error:
        new_json(output / 'failure.json', {'passed': False, 'error': str(error),
                 'completed_checks': checks, 'command_count': counter[0],
                 'elapsed_seconds': time.monotonic() - started})
        raise


if __name__ == '__main__':
    arguments = qualification_parser().parse_args()
    try:
        result = qualify_bridge(arguments)
        from bridge_common import canonical
        sys.stdout.buffer.write(canonical(result) + b'\n')
    except (OSError, ValueError, RuntimeError) as error:
        sys.stderr.write('qualification failed: ' + str(error) + '\n')
        raise SystemExit(2)
