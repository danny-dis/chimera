"""Opt-in authored fixture: real REA -> approved contract -> AI -> protected checks.

Only the authored public contract is forwarded; static source-module evidence
binds identity/location, not behavior. Worktrees/agent permissions are NOT a sandbox.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import sys
import time

from ree_qualification_support import capture_run, qualification_output
from ree_reconstruction_qualification import qualify_builder_log
from verify_ree import digest
from verify_ree_factory import require_build_provenance, tree
from verify_ree_reconstruction import compact, source_digest
from ree_ai_qualification import (validate_scenario_inventory, qualify_ai_receipt,
                                  bind_comparison)
from ree_ai_profiles import select_profile, prepare_seeded_repair, repair_transition

ROOT = Path(__file__).resolve().parents[1]


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def preflight(*, external_approved, trusted_local, model):
    require(external_approved is True, 'explicit authored external model approval required')
    require(trusted_local is True, 'explicit trusted-local execution approval required')
    require(isinstance(model, str) and re.fullmatch(r'opencode/[a-z0-9][a-z0-9.-]*-free', model),
            'an explicitly selected OpenCode free model is required')


def contract_statement(text):
    statement = ' '.join(text.split())
    require(bool(statement) and len(statement) <= 4096 and not any(ord(c) < 32 for c in statement),
            'bounded nonempty contract without control characters required')
    return statement


def validate_comparisons(good, bad, count):
    for receipt, state in [(good, 'passed'), (bad, 'failed')]:
        require(receipt.get('state') == state and receipt.get('integrity_verified') is True
                and receipt.get('general_equivalence') is False, 'comparison state/integrity mismatch')
        cases = receipt.get('scenarios', [])
        require(len(cases) == count and all(row.get('original_matches') is True for row in cases),
                'scenario inventory/original oracle mismatch')
    require(all(row.get('candidate_matches') is True for row in good['scenarios']),
            'AI implementation failed protected scenarios')
    require(any(row.get('candidate_matches') is False for row in bad['scenarios']),
            'negative control was not rejected')


def main():
    if sys.flags.optimize:
        raise RuntimeError('optimized Python execution is unsupported')
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ['build-receipt', 'node', 'rea', 'opencode', 'output']:
        parser.add_argument('--' + name, type=Path, required=True)
    parser.add_argument('--model', required=True)
    parser.add_argument('--fixture', choices=['inventory', 'intervals'], default='inventory')
    parser.add_argument('--repair-seeded-candidate', action='store_true')
    parser.add_argument('--allow-authored-external-model', action='store_true')
    parser.add_argument('--trusted-local-execution', action='store_true')
    args = parser.parse_args()
    preflight(external_approved=args.allow_authored_external_model,
              trusted_local=args.trusted_local_execution, model=args.model)
    cli = ROOT / ('target/debug/ghost-cli.exe' if os.name == 'nt' else 'target/debug/ghost-cli')
    binding = require_build_provenance(ROOT, cli, args.build_receipt)
    node, rea, opencode = [p.resolve(strict=True) for p in [args.node, args.rea, args.opencode]]
    require(opencode.is_file() and opencode.suffix.lower() not in {'.cmd', '.bat'}, 'native OpenCode executable required')
    out = qualification_output(ROOT, args.output)
    profile = select_profile(ROOT, args.fixture, args.repair_seeded_candidate)
    fixture = profile['fixture']
    statement = contract_statement((fixture / 'CONTRACT.md').read_text(encoding='utf-8'))
    scenario_data = json.loads((fixture / 'scenarios.json').read_bytes())
    validate_scenario_inventory(scenario_data, obligation_id=profile['obligation_id'], count=profile['cases'])
    count = len(scenario_data['scenarios'])
    require(count == profile['cases'], 'authored case inventory changed')
    if profile['name'] == 'intervals':
        require(sum(row['id'].startswith('holdout-') for row in scenario_data['scenarios']) >= 12,
                'interval holdout inventory missing')
    sources = [Path(__file__).resolve(), ROOT / 'scripts/ree_ai_worker.py', ROOT / 'scripts/ree_ai_qualification.py',
               ROOT / 'scripts/ree_ai_profiles.py',
               ROOT / 'scripts/ree_reconstruction_qualification.py', ROOT / 'scripts/ree_qualification_support.py',
               ROOT / 'scripts/verify_ree_reconstruction.py', ROOT / 'scripts/verify_ree_factory.py', ROOT / 'scripts/verify_ree.py']
    identity = {'build_receipt': binding, 'fixture_profile': profile['name'], 'seeded_repair': profile['repair'],
                'cli_sha256': digest(cli), 'node_sha256': digest(node),
                'dispatcher_sha256': digest(rea), 'opencode_sha256': digest(opencode),
                'qualification_sources': {str(p.relative_to(ROOT)): digest(p) for p in sources}, 'fixture': tree(fixture)}
    env = {k: os.environ[k] for k in ['SystemRoot', 'WINDIR', 'PATH', 'TEMP', 'TMP'] if k in os.environ}
    out.mkdir()
    (out / 'identity.json').write_text(json.dumps(identity, indent=2), encoding='utf-8')
    runs = []
    def run(name, command, expected=0, timeout=1260):
        started = time.monotonic()
        result = capture_run(list(map(str, command)), out / (name + '.stdout'), out / (name + '.stderr'),
                             cwd=ROOT, timeout=timeout, env=env)
        runs.append({'name': name, 'returncode': result.returncode, 'seconds': round(time.monotonic() - started, 3),
                     'stdout_sha256': hashlib.sha256(result.stdout).hexdigest(),
                     'stderr_sha256': hashlib.sha256(result.stderr).hexdigest()})
        (out / 'progress.json').write_text(json.dumps(runs, indent=2), encoding='utf-8')
        require(result.returncode == expected, name + ': unexpected exit; exact diagnostics retained')
        return result
    try:
        execute_qualification(args, cli, node, rea, opencode, out, fixture, statement, scenario_data,
                              identity, binding, sources, run, runs, profile)
    except Exception as error:
        (out / 'failure.json').write_text(json.dumps({'status': 'failed', 'error': str(error), 'runs': runs}, indent=2), encoding='utf-8')
        raise


def execute_qualification(args, cli, node, rea, opencode, out, fixture, statement, scenario_data,
                          identity, binding, sources, run, runs, profile):
    original, records, protected = [out / name for name in ['original', 'factory', 'protected']]
    for path in [original, records, protected]:
        path.mkdir()
    shutil.copyfile(fixture / 'original.cjs', original / 'main.cjs')
    seed, public_binding, seed_binding = None, None, None
    if profile['repair']:
        seed = out / 'faulty-seed'
        seed.mkdir()
        (seed / 'main.cjs').write_text(profile['wrong_program'], encoding='utf-8')
        feedback, public_binding = prepare_seeded_repair(profile, node, original, seed, run)
        statement = contract_statement(statement + ' ' + feedback)
    inspected = json.loads(run('inspect', [cli, 'ree', 'inspect', '--repo', records, '--node', node,
        '--rea', rea, '--allowed-root', original, '--target', original, '--trusted-local', '--deadline-ms', '300000']).stdout)
    require(inspected['state'] == 'complete' and inspected['runtime_verified'] is False, 'real inspection failed')
    reopened = json.loads(run('inspection-readback', [cli, 'ree', 'verify', inspected['investigation_id'], '--repo', records]).stdout)
    require(reopened == inspected, 'inspection readback changed')
    evidence_path = protected / 'evidence.json'
    shutil.copyfile(Path(inspected['evidence_dir']) / 'analysis.stdout', evidence_path)
    evidence = json.loads(evidence_path.read_bytes())
    choices = [(f'/normalized_result/graph/nodes/{i}/observations/{j}', observation)
               for i, graph_node in enumerate(evidence['normalized_result']['graph']['nodes'])
               for j, observation in enumerate(graph_node.get('observations', []))
               if observation.get('properties', {}).get('semantic_role') == 'source-module']
    require(len(choices) == 1, 'selected source-module identity unavailable')
    pointer, value = choices[0]
    obligations = {'schema': 'ghost-ree-obligations-v1', 'approved_by': 'authored-fixture-operator',
        'evidence_id': evidence['evidence_id'], 'evidence_sha256': digest(evidence_path),
        'artifact_sha256': inspected['report']['artifact_sha256'], 'source_sha256': source_digest(original),
        'obligations': [{'id': profile['obligation_id'], 'statement': statement, 'evidence_pointer': pointer,
                         'evidence_value_sha256': hashlib.sha256(compact(value, True)).hexdigest()}]}
    approval, evaluator = protected / 'approved.json', protected / 'scenarios.json'
    approval.write_bytes(compact(obligations))
    shutil.copyfile(fixture / 'scenarios.json', evaluator)
    protected_before, original_before = tree(protected), tree(original)
    handoff = json.loads(run('handoff', [cli, 'ree', 'reconstruction', 'handoff', '--source-root', original,
        '--protected-root', protected, '--obligations', approval, '--evidence', evidence_path,
        '--approved-obligations-sha256', digest(approval), '--operator-approved', '--output', out / 'handoff']).stdout)
    handoff_manifest = json.loads(Path(handoff['manifest_path']).read_bytes())
    require(handoff_manifest['state'] == 'ready' and handoff_manifest['builder_executed'] is False, 'invalid handoff')
    common = [cli, 'ree', 'reconstruction', 'compare', '--node', node, '--protected-root', protected,
        '--approved-obligations-sha256', digest(approval), '--evaluator-sha256', digest(evaluator),
        '--original-root', original, '--original-entry', 'main.cjs', '--candidate-entry', 'main.cjs',
        '--obligations', approval, '--evaluator', evaluator, '--evidence', evidence_path,
        '--trusted-local-execution', '--total-deadline-ms', '600000']
    if seed is not None:
        bad = json.loads(run('comparison-seed', [*common, '--candidate-root', seed,
                            '--work-dir', out / 'compare-seed'], expected=1).stdout)
        require(bad.get('state') == 'failed' and bad.get('integrity_verified') is True
                and bad.get('general_equivalence') is False
                and len(bad.get('scenarios', [])) == len(scenario_data['scenarios'])
                and all(row.get('original_matches') is True for row in bad.get('scenarios', []))
                and any(row.get('candidate_matches') is False for row in bad.get('scenarios', [])),
                'faulty seed was not independently rejected before model invocation')
        seed_identity = {'original_root': original, 'candidate_root': seed, 'protected_root': protected,
            'original_entry': original / 'main.cjs', 'candidate_entry': seed / 'main.cjs',
            'obligations': approval, 'evaluator': evaluator, 'evidence': evidence_path, 'node': node}
        seed_binding = bind_comparison(bad, out / 'compare-seed/receipt.json', seed_identity,
                                       scenario_data['scenarios'])
    candidate_repo, hooks, ai_receipts = [out / name for name in ['candidate', 'empty-hooks', 'ai']]
    for path in [candidate_repo, hooks, ai_receipts]:
        path.mkdir()
    (candidate_repo / 'README.md').write_text('Public authored ' + profile['name'] + ' candidate. Implement main.cjs from the approved contract only.\n')
    if seed is not None:
        shutil.copyfile(seed / 'main.cjs', candidate_repo / 'main.cjs')
    readme_hash = digest(candidate_repo / 'README.md')
    for i, command in enumerate([
        ['git', '-C', candidate_repo, 'init', '-b', 'main'],
        ['git', '-C', candidate_repo, 'add', 'README.md', *(['main.cjs'] if seed is not None else [])],
        ['git', '-C', candidate_repo, '-c', 'core.hooksPath=' + str(hooks), '-c', 'commit.gpgsign=false',
         '-c', 'user.name=Ghost Fixture', '-c', 'user.email=fixture@localhost', 'commit', '-m', 'Authored AI qualification seed']]):
        run('git-' + str(i), command, timeout=60)
    bridge = ROOT / 'scripts/ree_ai_worker.py'
    worker_args = [str(bridge), '--opencode', str(opencode), '--model', args.model, '--receipt-dir', str(ai_receipts),
                   '--timeout-secs', '600', '--allow-authored-external-model']
    builder_command = [cli, 'run', '--spec', handoff['spec_path'], '--repo', candidate_repo,
                       '--runtime', 'custom:ree-ai', '--worker-program', sys.executable]
    for argument in worker_args:
        builder_command.append('--worker-arg=' + argument)
    smoke = json.dumps(profile['smoke_input'], separators=(',', ':'))
    builder_command += ['--test-cmd', f'"{node.as_posix()}" --check main.cjs && "{node.as_posix()}" main.cjs \'{smoke}\'',
                        '--allow-trusted-local', '--worker-timeout-secs', '660']
    run('ai-builder', builder_command, timeout=900)
    logs = list((candidate_repo / '.ghost/runs').glob('*.jsonl'))
    require(len(logs) == 1, 'builder record inventory mismatch')
    candidate = (out / ('ghost-run-' + logs[0].stem)).resolve(strict=True)
    builder = qualify_builder_log(logs[0], expected_job_id=logs[0].stem, expected_worktree=candidate)
    require(digest(candidate / 'README.md') == readme_hash and {p.name for p in candidate.iterdir()} == {'.git', 'README.md', 'main.cjs'},
            'AI builder changed files outside the candidate entry')
    require(tree(original) == original_before and tree(protected) == protected_before, 'builder changed protected inputs')
    ai_report_path = ai_receipts / 'attempt/worker.json'
    ai_binding = qualify_ai_receipt(ai_receipts / 'attempt', candidate, args.model, identity['opencode_sha256'], statement)
    ai_report = ai_binding['report']
    good = json.loads(run('comparison-pass', [*common, '--candidate-root', candidate, '--work-dir', out / 'compare-pass']).stdout)
    wrong = seed if seed is not None else out / 'wrong'
    if seed is None:
        wrong.mkdir()
        (wrong / 'main.cjs').write_text(profile['wrong_program'], encoding='utf-8')
        bad = json.loads(run('comparison-fail', [*common, '--candidate-root', wrong, '--work-dir', out / 'compare-fail'], expected=1).stdout)
    validate_comparisons(good, bad, len(scenario_data['scenarios']))
    comparison_bindings = []
    for receipt, target, directory in [(good, candidate, 'compare-pass'),
            (bad, wrong, 'compare-seed' if seed is not None else 'compare-fail')]:
        expected_identity = {'original_root': original, 'candidate_root': target, 'protected_root': protected,
            'original_entry': original / 'main.cjs', 'candidate_entry': target / 'main.cjs',
            'obligations': approval, 'evaluator': evaluator, 'evidence': evidence_path, 'node': node}
        comparison_bindings.append(bind_comparison(receipt, out / directory / 'receipt.json',
                                                   expected_identity, scenario_data['scenarios']))
    repair = None
    if seed is not None:
        require(comparison_bindings[-1] == seed_binding, 'seed receipt changed after model invocation')
        require(digest(seed / 'main.cjs') == public_binding['seed_sha256']
                and digest(candidate_repo / 'main.cjs') == public_binding['seed_sha256'],
                'faulty seed baseline changed')
        repair = repair_transition(bad, good, public_binding['seed_sha256'], digest(candidate / 'main.cjs'), 1)
    require(qualify_ai_receipt(ai_receipts / 'attempt', candidate, args.model, identity['opencode_sha256'], statement) == ai_binding,
            'model report or exact trace changed during comparison')
    require(tree(original) == original_before and tree(protected) == protected_before, 'comparison changed protected inputs')
    require(qualify_builder_log(logs[0], expected_job_id=logs[0].stem, expected_worktree=candidate) == builder, 'builder log changed')
    require_build_provenance(ROOT, cli, args.build_receipt)
    require(digest(cli) == identity['cli_sha256'] and digest(node) == identity['node_sha256']
            and digest(rea) == identity['dispatcher_sha256'] and digest(opencode) == identity['opencode_sha256']
            and {str(p.relative_to(ROOT)): digest(p) for p in sources} == identity['qualification_sources']
            and tree(fixture) == identity['fixture'], 'qualification inputs changed')
    result = {'status': 'passed', 'live_provider': True, 'live_ai_builder': True, 'model': args.model,
        'identity': identity, 'builder': builder, 'ai_report': ai_report, 'ai_report_sha256': digest(ai_report_path),
        'ai_binding': ai_binding, 'comparison_bindings': comparison_bindings,
        'repair': repair, 'public_binding': public_binding, 'seed_comparison_binding': seed_binding,
        'holdout_cases': sum(row['id'].startswith('holdout-') for row in scenario_data['scenarios']),
        'runs': runs, 'handoff': handoff_manifest, 'comparison': good, 'negative_comparison': bad,
        'original_before': original_before, 'original_after': tree(original),
        'protected_before': protected_before, 'protected_after': tree(protected),
        'automatic_contract_derivation': False, 'general_equivalence': False,
        'limitations': 'Operator-authored contract; source observation binds location/identity, not semantics. Model trace is local provenance, not authenticated remote attestation. Finite protected cases; agent permissions/worktrees are not a hostile-code sandbox. No measured speedup.'}
    (out / 'qualification.json').write_text(json.dumps(result, indent=2), encoding='utf-8')
    print(json.dumps({'status': 'passed', 'receipt': str(out / 'qualification.json'), 'cases': len(good['scenarios']),
                      'negative_mismatches': sum(s['candidate_matches'] is False for s in bad['scenarios']),
                      'fixture': profile['name'], 'seeded_repair': repair is not None, 'model': args.model}))


if __name__ == '__main__':
    main()
