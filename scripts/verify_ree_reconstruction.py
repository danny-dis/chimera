"""Real REA -> authored approval -> actual Factory builder -> protected comparison.

The contract and worker are authored fixtures, not automatic derivation, an LLM,
authenticated human approval or a proof of general equivalence.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time
from ree_qualification_support import capture_run, qualification_output
from ree_reconstruction_qualification import qualify_builder_log, qualify_bounded_sum
from verify_ree import digest
from verify_ree_factory import require_build_provenance, tree

ROOT = Path(__file__).resolve().parents[1]


def compact(value, sort=False):
    return json.dumps(value, ensure_ascii=False, separators=(',', ':'), sort_keys=sort).encode()


def source_digest(root):
    rows = []
    for path in sorted([root, *root.rglob('*')], key=lambda p: str(p.relative_to(root)) if p != root else ''):
        rows.append({'path': '' if path == root else str(path.relative_to(root)),
                     'bytes': 0 if path.is_dir() else path.stat().st_size,
                     'kind': 'directory' if path.is_dir() else 'file',
                     'sha256': None if path.is_dir() else digest(path)})
    return hashlib.sha256(compact(rows)).hexdigest()


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def main():
    if sys.flags.optimize:
        raise RuntimeError('optimized Python execution is unsupported')
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('build-receipt', 'node', 'rea', 'output'):
        parser.add_argument('--' + name, required=True, type=Path)
    args = parser.parse_args()
    cli = ROOT / ('target/debug/ghost-cli.exe' if os.name == 'nt' else 'target/debug/ghost-cli')
    binding = require_build_provenance(ROOT, cli, args.build_receipt)
    node, rea = args.node.resolve(strict=True), args.rea.resolve(strict=True)
    out = qualification_output(ROOT, args.output)
    programs = [Path(__file__).resolve(), ROOT / 'scripts/ree_reconstruction_qualification.py',
                ROOT / 'scripts/ree_qualification_support.py']
    identity = {'build_receipt': binding, 'cli_sha256': digest(cli), 'node_sha256': digest(node),
                'dispatcher_sha256': digest(rea), 'qualifier_source': {str(p.relative_to(ROOT)): digest(p) for p in programs}}
    environment = {key: os.environ[key] for key in ('SystemRoot', 'WINDIR', 'PATH', 'TEMP', 'TMP') if key in os.environ}
    out.mkdir()
    (out / 'identity.json').write_text(json.dumps(identity, indent=2))
    original, records, protected = out / 'original', out / 'factory', out / 'protected'
    for directory in (original, records, protected):
        directory.mkdir()
    shutil.copyfile(ROOT / 'examples/ree/reconstruction/original.cjs', original / 'main.cjs')
    rows = []

    def run(name, arguments, expected=0, timeout=1260):
        command = [str(cli), *map(str, arguments)]
        started = time.monotonic()
        result = capture_run(command, out / (name + '.stdout'), out / (name + '.stderr'),
                             cwd=ROOT, timeout=timeout, env=environment)
        rows.append({'name': name, 'command': command, 'returncode': result.returncode,
                     'seconds': round(time.monotonic() - started, 3),
                     'stdout_sha256': hashlib.sha256(result.stdout).hexdigest(),
                     'stderr_sha256': hashlib.sha256(result.stderr).hexdigest()})
        (out / 'progress.json').write_text(json.dumps(rows, indent=2))
        require(result.returncode == expected, name + ': unexpected exit; exact diagnostics retained')
        return result

    try:
        inspected = json.loads(run('inspect', ['ree', 'inspect', '--repo', records, '--node', node,
            '--rea', rea, '--allowed-root', original, '--target', original, '--trusted-local', '--deadline-ms', '300000']).stdout)
        require(inspected['state'] == 'complete' and inspected['runtime_verified'] is False, 'inspection failed')
        evidence_path = protected / 'evidence.json'
        shutil.copyfile(Path(inspected['evidence_dir']) / 'analysis.stdout', evidence_path)
        evidence = json.loads(evidence_path.read_bytes())
        choices = [(f'/normalized_result/graph/nodes/{i}/observations/{j}', observation)
                   for i, graph_node in enumerate(evidence['normalized_result']['graph']['nodes'])
                   for j, observation in enumerate(graph_node.get('observations', []))
                   if observation.get('properties', {}).get('semantic_role') == 'source-module']
        require(len(choices) == 1, 'authored source-module identity unavailable')
        pointer, value = choices[0]
        obligations = {'schema': 'ghost-ree-obligations-v1', 'approved_by': 'authored-fixture-operator',
            'evidence_id': evidence['evidence_id'], 'evidence_sha256': digest(evidence_path),
            'artifact_sha256': inspected['report']['artifact_sha256'], 'source_sha256': source_digest(original),
            'obligations': [{'id': 'bounded-sum', 'statement': 'File main.cjs exists and accepts one JSON argv argument with a values array of at most 16 integers in [-1000,1000], then writes their integer sum as JSON to stdout.',
                            'evidence_pointer': pointer, 'evidence_value_sha256': hashlib.sha256(compact(value, True)).hexdigest()}]}
        approval, evaluator = protected / 'approved.json', protected / 'scenarios.json'
        approval.write_bytes(compact(obligations))
        shutil.copyfile(ROOT / 'examples/ree/reconstruction/scenarios.json', evaluator)
        before_protected, before_original = tree(protected), tree(original)
        handoff = json.loads(run('handoff', ['ree', 'reconstruction', 'handoff', '--source-root', original,
            '--protected-root', protected, '--obligations', approval, '--evidence', evidence_path,
            '--approved-obligations-sha256', digest(approval), '--operator-approved', '--output', out / 'handoff']).stdout)
        manifest = json.loads(Path(handoff['manifest_path']).read_bytes())
        require(manifest['state'] == 'ready' and manifest['builder_executed'] is False, 'handoff must not execute builder')
        candidate_repo, hooks = out / 'candidate', out / 'empty-hooks'
        candidate_repo.mkdir()
        hooks.mkdir()
        (candidate_repo / 'README.md').write_text('Authored reconstruction qualification repository.\n')
        for number, command in enumerate([
            ['git', '-C', str(candidate_repo), 'init', '-b', 'main'],
            ['git', '-C', str(candidate_repo), 'add', 'README.md'],
            ['git', '-C', str(candidate_repo), '-c', 'core.hooksPath=' + str(hooks), '-c', 'commit.gpgsign=false',
             '-c', 'user.name=Ghost Fixture', '-c', 'user.email=fixture@localhost', 'commit', '-m', 'Initial authored fixture']]):
            result = capture_run(command, out / f'git-{number}.stdout', out / f'git-{number}.stderr', cwd=ROOT, timeout=60, env=environment)
            require(result.returncode == 0, 'fixture Git setup failed')
        candidate_code = (ROOT / 'examples/ree/reconstruction/equivalent.cjs').read_text()
        worker = out / 'fixture_worker.py'
        worker.write_text('import json, pathlib, sys\nrequest=json.loads(sys.stdin.read())\n'
            'workspace=pathlib.Path(request["workspace"])\n'
            'if "bounded-sum" not in request["prompt"]: raise RuntimeError("wrong authored contract")\n'
            + f'(workspace/"main.cjs").write_text({candidate_code!r})\n'
            + 'print(json.dumps({"type":"final","message":"Authored fixture candidate written; independent evaluation required."}))\n')
        worker_hash = digest(worker)
        run('builder', ['run', '--spec', handoff['spec_path'], '--repo', candidate_repo, '--runtime', 'custom:ree-fixture',
            '--worker-program', sys.executable, '--worker-arg', worker, '--test-cmd',
            f'"{node.as_posix()}" main.cjs \'{{"values":[]}}\'', '--allow-trusted-local', '--worker-timeout-secs', '60'], timeout=180)
        logs = list((candidate_repo / '.ghost/runs').glob('*.jsonl'))
        require(len(logs) == 1, 'builder log inventory mismatch')
        events = [json.loads(line) for line in logs[0].read_text().splitlines()]
        worktrees = [event['path'] for event in events if event.get('kind') == 'worktree_created']
        require(len(worktrees) == 1, 'builder worktree identity missing')
        candidate = Path(worktrees[0]).resolve(strict=True)
        expected_candidate = (out / ('ghost-run-' + logs[0].stem)).resolve(strict=True)
        require(candidate == expected_candidate and (candidate / 'main.cjs').is_file(), 'unexpected fixture candidate placement')
        builder = qualify_builder_log(logs[0], expected_job_id=logs[0].stem, expected_worktree=expected_candidate)
        require(digest(worker) == worker_hash and tree(protected) == before_protected
                and tree(original) == before_original, 'builder changed protected inputs')
        common = ['ree', 'reconstruction', 'compare', '--node', node, '--protected-root', protected,
            '--approved-obligations-sha256', digest(approval), '--evaluator-sha256', digest(evaluator),
            '--original-root', original, '--original-entry', 'main.cjs', '--candidate-entry', 'main.cjs',
            '--obligations', approval, '--evaluator', evaluator, '--evidence', evidence_path, '--trusted-local-execution']
        good = json.loads(run('comparison-pass', [*common, '--candidate-root', candidate, '--work-dir', out / 'compare-pass']).stdout)
        require(good['state'] == 'passed' and good['integrity_verified'] is True and good['general_equivalence'] is False
                and len(good['scenarios']) == 4 and all(s['original_matches'] and s['candidate_matches'] for s in good['scenarios']), 'protected positive comparison failed')
        wrong = out / 'wrong'
        wrong.mkdir()
        shutil.copyfile(ROOT / 'examples/ree/reconstruction/wrong.cjs', wrong / 'main.cjs')
        bad = json.loads(run('comparison-fail', [*common, '--candidate-root', wrong, '--work-dir', out / 'compare-fail'], expected=1).stdout)
        require(bad['state'] == 'failed' and bad['integrity_verified'] is True and bad['general_equivalence'] is False
                and any(s['candidate_matches'] is False for s in bad['scenarios']), 'wrong candidate was not independently rejected')
        boundaries = qualify_bounded_sum(node, original / 'main.cjs', candidate / 'main.cjs',
                                        out / 'boundaries', trusted_local=True, timeout=30)
        require(boundaries['status'] == 'passed', 'boundary/rejection behavior failed')
        require(tree(protected) == before_protected and tree(original) == before_original, 'verification changed protected inputs')
        require(qualify_builder_log(logs[0], expected_job_id=logs[0].stem, expected_worktree=expected_candidate) == builder,
                'builder log changed during independent evaluation')
        require_build_provenance(ROOT, cli, args.build_receipt)
        require(digest(cli) == identity['cli_sha256'] and digest(node) == identity['node_sha256']
                and digest(rea) == identity['dispatcher_sha256'] and
                {str(p.relative_to(ROOT)): digest(p) for p in programs} == identity['qualifier_source'], 'qualification identity changed')
        result = {'status': 'passed', 'live_provider': True, 'identity': identity, 'runs': rows,
            'builder_kind': 'authored deterministic custom worker, not an LLM', 'builder': builder,
            'approval_authority': 'authored-fixture-contract', 'automatic_contract_derivation': False,
            'static_evidence_authority': 'Source-module identity/location only; bounded-sum behavior is an authored approved contract, not authenticated by that observation.',
            'environment_keys': sorted(environment), 'protected_before': before_protected, 'protected_after': tree(protected),
            'original_before': before_original, 'original_after': tree(original),
            'handoff': manifest, 'comparison': good, 'negative_comparison': bad, 'boundaries': boundaries,
            'limitations': 'Finite authored valid/rejection scenarios only; null/malformed request exit behavior is observed fixture behavior, not a universal contract. Not authenticated human approval, automatic reconstruction, hostile-code confinement or general equivalence.'}
        (out / 'qualification.json').write_text(json.dumps(result, indent=2))
        print(json.dumps(result, indent=2))
    except Exception as error:
        (out / 'failure.json').write_text(json.dumps({'status': 'failed', 'error': str(error), 'runs': rows}, indent=2))
        raise


if __name__ == '__main__':
    main()
