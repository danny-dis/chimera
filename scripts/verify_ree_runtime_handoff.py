"""Real original observation -> fixture declaration -> scripted Factory -> exact bytes.

No REA or external model is called. The worker is a finite recorded-input lookup,
not inferred rules. Synthetic fixture approval is not authenticated user approval.
An existing local README-only fixture commit is cloned. Git history is not a qualification assertion;
the production repository is not committed, pushed, or merged by this qualifier. This is trusted-local execution, not a sandbox.
"""
import argparse
import base64
import json
import os
from pathlib import Path
import re
import shutil
import sys
import time

from build_ree_factory import source_inventory
from ree_behavior_proposals import canonical, derive_proposals, require, sha, strict_json, read_bounded
from ree_qualification_support import capture_run, qualification_output, require_server_binary
from ree_reconstruction_qualification import qualify_builder_log
from ree_runtime_handoff import approval_template, export_handoff, verify_handoff
from verify_ree import digest
from verify_ree_behavior_discovery import BUILD_COMMAND, validate_observer_artifact, validate_observation_binding
from verify_ree_factory import require_build_provenance, tree
from verify_ree_reconstruction import source_digest

ROOT = Path(__file__).resolve().parents[1]
LOOKUP_TAIL = r'''
const fs = require('node:fs');
function key(value) {
  if (Array.isArray(value)) return '[' + value.map(key).join(',') + ']';
  if (value !== null && typeof value === 'object') return '{' + Object.keys(value).sort().map(k => JSON.stringify(k)+':'+key(value[k])).join(',') + '}';
  return JSON.stringify(value);
}
const input = JSON.parse(process.argv[2]);
const row = cases.find(c => key(c.input) === key(input));
if (!row) { fs.writeSync(2, 'unknown recorded input\n'); process.exitCode = 64; }
else {
  fs.writeSync(1, Buffer.from(row.stdout_base64, 'base64'));
  fs.writeSync(2, Buffer.from(row.stderr_base64, 'base64'));
  process.exitCode = row.exit_code;
}
'''
# Standalone worker: no original path, source, private captures, or hidden oracle.
WORKER = r'''import hashlib, json, pathlib, re, sys
raw = sys.stdin.buffer.read(262145)
if len(raw) > 262144: raise RuntimeError('request quota')
request = json.loads(raw)
report = pathlib.Path(sys.argv[1])
report.mkdir()
(report/'request.json').write_bytes(raw)
prompt = request['prompt']
(report/'prompt.txt').write_bytes(prompt.encode('utf-8'))
fences = re.findall(r'^- Approved runtime examples JSON: ([^\r\n]*)$', prompt, re.M)
if len(fences) != 1: raise RuntimeError('one approved examples context line required')
cases = json.loads(fences[0])
encoded = json.dumps(cases, ensure_ascii=False, sort_keys=True, separators=(',', ':')).encode('utf-8')
if hashlib.sha256(encoded).hexdigest() != sys.argv[2]: raise RuntimeError('approved public case binding differs')
if len(cases) != 8 or any(c['scope'] != 'recorded-input-only' for c in cases): raise RuntimeError('unapproved case inventory')
workspace = pathlib.Path(request['workspace'])
code = 'const cases = ' + json.dumps(cases, ensure_ascii=True, separators=(',', ':')) + ';\n' + TAIL
(workspace/'main.cjs').write_bytes(code.encode('utf-8'))
(report/'worker.json').write_text(json.dumps({'builder_kind':'scripted finite recorded-input lookup, not an LLM','external_model_called':False,'case_count':len(cases),'cases_sha256':sys.argv[2],'candidate_sha256':hashlib.sha256(code.encode('utf-8')).hexdigest(),'request_sha256':hashlib.sha256(raw).hexdigest()}, sort_keys=True), encoding='utf-8')
print(json.dumps({'type':'final','message':'Scripted finite fixture written; independent exact runtime comparison required.'}))
'''


def preflight(trusted_local, fixture_approval):
    require(not sys.flags.optimize, 'optimized Python execution is unsupported')
    require(trusted_local is True, 'explicit trusted-local execution approval required')
    require(fixture_approval is True, 'explicit synthetic fixture approval permission required')


def reconcile_original(directory, pin, expected):
    """Always reread and independently derive captures immediately before acceptance."""
    require(canonical(derive_proposals(directory, pin)) == canonical(expected),
            'original protected evidence changed')


def reconcile_comparison(output, returned, contract, target, node, observer_pin, expected_state):
    persisted = strict_json(read_bounded(output / 'comparison.json', 262144))
    require(canonical(persisted) == canonical(returned), 'comparison CLI/readback differs')
    require(persisted['state'] == expected_state and persisted['integrity_verified'] is True and
            persisted['general_equivalence'] is False and persisted['observer_sha256'] == observer_pin,
            'comparison authority/state mismatch')
    require(canonical(persisted.get('handoff_binding')) ==
            canonical({key: value for key, value in contract.items() if key != 'cases'}),
            'comparison handoff approval binding differs')
    require(Path(persisted['candidate_root']).samefile(target) and
            persisted['candidate_source_sha256'] == source_digest(target), 'comparison candidate identity differs')
    directory = output / 'candidate-observations'
    raw = read_bounded(directory / 'receipt.json', 262144)
    require(sha(raw) == persisted['candidate_receipt_sha256'], 'candidate receipt changed')
    observed = strict_json(raw)
    validate_observation_binding(observed, source=target, node=node, manifest=output / 'candidate-probes.json',
        source_sha256=source_digest(target), node_sha256=contract['node_sha256'],
        probes_sha256=contract['public_probes_sha256'])
    proposal = derive_proposals(directory, sha(raw))
    require(proposal['artifacts'] == persisted['candidate_artifacts'], 'candidate raw inventory differs')
    cases = contract['cases']
    results = []
    for index, case in enumerate(cases):
        row = observed['probes'][index]
        require(row['id'] == case['probe_id'] and canonical(row['input']) == canonical(case['input']),
                'candidate recipe differs')
        matches = row['stable'] is True
        require(len(row['runs']) == 2, 'two actual repeats required')
        for repeat, run in enumerate(row['runs']):
            matches &= run['exit_code'] == case['exit_code']
            for stream in ['stdout', 'stderr']:
                actual = read_bounded(directory / f'{index}-{repeat}.{stream}', 65536)
                expected = base64.b64decode(case[stream + '_base64'], validate=True)
                matches &= actual == expected
                if expected_state == 'failed' and stream == 'stdout':
                    require(actual == expected + b' ' and canonical(strict_json(actual)) == canonical(strict_json(expected)),
                            'negative control must differ only by JSON whitespace bytes')
        results.append({'id': case['id'], 'probe_id': case['probe_id'], 'matches': bool(matches)})
    require(canonical(results) == canonical(persisted['cases']) and len(results) == len(cases),
            'independent exact comparison differs')
    require(all(row['matches'] for row in results) if expected_state == 'passed' else
            all(not row['matches'] for row in results), 'positive/negative exact-byte qualification failed')
    for stream in ['stdout', 'stderr']:
        require(digest(output / ('observer.' + stream)) == persisted[stream + '_sha256'],
                'saved observer stream changed')
    return {'state': expected_state, 'exact_case_count': len(results), 'repeat_count': 2,
            'comparison_sha256': digest(output / 'comparison.json'), 'candidate_receipt_sha256': sha(raw)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ['build-receipt', 'node', 'output']:
        parser.add_argument('--' + name, required=True, type=Path)
    parser.add_argument('--fixture-seed-repo', type=Path, default=ROOT / '.agent-work/ree/ai-continuation/commit-final/live-004/candidate',
                        help='Existing local README-only fixture repository; cloned without creating commits')
    parser.add_argument('--trusted-local-execution', action='store_true')
    parser.add_argument('--allow-fixture-approval', action='store_true')
    args = parser.parse_args()
    preflight(args.trusted_local_execution, args.allow_fixture_approval)
    out = qualification_output(ROOT, args.output)
    node = args.node.resolve(strict=True)
    require(node.is_file(), 'explicit native Node required')
    cli = ROOT / ('target/debug/ghost-cli.exe' if os.name == 'nt' else 'target/debug/ghost-cli')
    server = ROOT / ('target/debug/ghost-server.exe' if os.name == 'nt' else 'target/debug/ghost-server')
    build_binding = require_build_provenance(ROOT, cli, args.build_receipt)
    build_receipt = strict_json(args.build_receipt.read_bytes())
    require_server_binary(ROOT, server, args.build_receipt, build_receipt)
    frozen = [ROOT / 'scripts' / name for name in [
        'verify_ree_runtime_handoff.py', 'ree_runtime_handoff.py', 'ree_behavior_proposals.py',
        'verify_ree_behavior_discovery.py', 'ree_qualification_support.py', 'build_ree_factory.py',
        'ree_reconstruction_qualification.py', 'verify_ree_reconstruction.py', 'verify_ree_factory.py', 'verify_ree.py']]
    frozen += [ROOT / 'examples/ree/ai-intervals/original.cjs', ROOT / 'examples/ree/behavior-discovery/probes.json']
    helpers = {str(path.relative_to(ROOT)): digest(path) for path in frozen}
    rust = source_inventory(ROOT)
    binaries = {'cli': digest(cli), 'server': digest(server), 'node': digest(node)}
    out.mkdir()
    steps = []
    env = {key: os.environ[key] for key in ['SystemRoot', 'WINDIR', 'PATH', 'TEMP', 'TMP', 'APPDATA', 'LOCALAPPDATA'] if key in os.environ}
    env['CARGO_BUILD_JOBS'] = '1'

    def run(name, command, expected=0, timeout=300):
        command = list(map(str, command))
        started = time.monotonic()
        result = capture_run(command, out / (name + '.stdout'), out / (name + '.stderr'), cwd=ROOT, timeout=timeout, env=env)
        steps.append({'name': name, 'command': command, 'returncode': result.returncode,
                      'seconds': round(time.monotonic() - started, 3),
                      'stdout_sha256': sha(result.stdout), 'stderr_sha256': sha(result.stderr)})
        (out / 'progress.json').write_bytes(json.dumps(steps, indent=2).encode('utf-8'))
        require(result.returncode == expected, name + ': unexpected exit; diagnostics retained')
        return result

    try:
        built = run('observer-build', BUILD_COMMAND, timeout=1800)
        observer = validate_observer_artifact(ROOT, built.stdout)
        observer_pin = digest(observer)
        require(source_inventory(ROOT) == rust, 'Rust/Cargo changed during controlled observer build')
        observer_build = {'command': BUILD_COMMAND, 'source_sha256': rust, 'binary_sha256': observer_pin,
            'cargo_stdout_sha256': sha(built.stdout), 'cargo_stderr_sha256': sha(built.stderr),
            'attestation': 'local-controlled-Cargo-build-not-signed', 'cargo_build_jobs': 1}
        (out / 'observer-build.json').write_bytes(json.dumps(observer_build, indent=2).encode('utf-8'))
        original, protected = out / 'original', out / 'protected'
        original.mkdir()
        protected.mkdir()
        shutil.copyfile(ROOT / 'examples/ree/ai-intervals/original.cjs', original / 'main.cjs')
        probes = protected / 'public-probes.json'
        shutil.copyfile(ROOT / 'examples/ree/behavior-discovery/probes.json', probes)
        source_pin = source_digest(original)
        observations = protected / 'observations'
        observed = run('original-observe', [observer, '--node', node, '--source-root', original,
            '--entry', 'main.cjs', '--probes', probes, '--probes-sha256', digest(probes),
            '--source-sha256', source_pin, '--output', observations, '--trusted-local-execution'])
        receipt_raw = (observations / 'receipt.json').read_bytes()
        receipt_pin = sha(receipt_raw)
        receipt = strict_json(receipt_raw)
        require(canonical(strict_json(observed.stdout)) == canonical(receipt), 'original CLI/readback differs')
        request = dict(source=original, node=node, manifest=probes, source_sha256=source_pin,
                       node_sha256=binaries['node'], probes_sha256=digest(probes))
        validate_observation_binding(receipt, **request)
        proposal = derive_proposals(observations, receipt_pin)
        require(len(proposal['proposals']) == 8 and proposal['operator_approved'] is False and
                proposal['general_equivalence'] is False, 'eight unapproved public observations required')
        approval = approval_template(observations, receipt_pin)
        require(approval['approved_by'] == '' and approval['selected_proposal_ids'] == [] and
                approval['external_model_disclosure'] is False, 'template must never automatically approve')
        (protected / 'blank-approval-template.json').write_bytes(canonical(approval).encode('utf-8'))
        approval.update(approved_by='synthetic-fixture-operator-NOT-authenticated-user',
                        selected_proposal_ids=[row['id'] for row in proposal['proposals']], external_model_disclosure=False)
        approval_path = protected / 'fixture-approval.json'
        approval_path.write_bytes(canonical(approval).encode('utf-8'))
        kwargs = dict(observations=observations, receipt_sha256=receipt_pin, approval=approval_path,
            approval_sha256=digest(approval_path), source_root=original, node=node, probes=probes,
            operator_approved=True, for_external_model=False, allow_external_model=False)
        handoff = export_handoff(output=out / 'handoff', **kwargs)
        manifest = strict_json(Path(handoff['manifest_path']).read_bytes())
        spec_bytes = Path(handoff['spec_path']).read_bytes()
        fences = re.findall(rb'^Approved runtime examples JSON: ([^\r\n]*)$', spec_bytes, re.M)
        require(len(fences) == 1, 'approved spec context data missing')
        cases = strict_json(fences[0])
        require(len(cases) == 8 and [row['id'] for row in cases] == approval['selected_proposal_ids'], 'selected spec inventory differs')
        for index, case in enumerate(cases):
            require(canonical(case['input']) == canonical(proposal['proposals'][index]['input']), 'public input differs')
            for stream in ['stdout', 'stderr']:
                require(base64.b64decode(case[stream + '_base64'], validate=True) ==
                        (observations / f'{index}-0.{stream}').read_bytes(), 'public approved case bytes differ')
        case_pin = sha(canonical(cases).encode('utf-8'))
        protected_before, original_before = tree(protected), tree(original)
        public_before = tree(out / 'handoff')
        candidate_repo, hooks = out / 'candidate', out / 'empty-hooks'
        hooks.mkdir()
        seed = args.fixture_seed_repo.resolve(strict=True)
        require(seed.is_relative_to((ROOT / '.agent-work/ree').resolve()), 'fixture seed must be existing ignored local repository')
        seed_files = run('fixture-seed-inventory', ['git', '-C', seed, 'ls-tree', '-r', '--name-only', 'HEAD'])
        require(seed_files.stdout.strip() == b'README.md', 'existing fixture seed must contain only README.md')
        seed_head = run('fixture-seed-head', ['git', '-C', seed, 'rev-parse', 'HEAD']).stdout.strip().decode('ascii')
        for number, command in enumerate([
            ['git', '-c', 'core.hooksPath=' + str(hooks), 'clone', '--no-hardlinks', '--', seed, candidate_repo],
            ['git', '-C', candidate_repo, 'config', 'core.hooksPath', str(hooks)]]):
            run('fixture-git-' + str(number), command, timeout=60)
        worker = out / 'fixture-worker.py'
        worker.write_bytes(('TAIL = ' + repr(LOOKUP_TAIL) + '\n' + WORKER).encode('utf-8'))
        worker_pin = digest(worker)
        report = out / 'worker-report'
        command = [cli, 'run', '--spec', handoff['spec_path'], '--repo', candidate_repo,
            '--runtime', 'custom:runtime-fixture', '--worker-program', sys.executable]
        for arg in [worker, report, case_pin]:
            command.append('--worker-arg=' + str(arg))
        command += ['--test-cmd', '"' + node.as_posix() + '" --check main.cjs',
                    '--allow-trusted-local', '--worker-timeout-secs', '60']
        run('scripted-builder', command)
        logs = list((candidate_repo / '.ghost/runs').glob('*.jsonl'))
        require(len(logs) == 1, 'exactly one builder log required')
        candidate = (out / ('ghost-run-' + logs[0].stem)).resolve(strict=True)
        builder = qualify_builder_log(logs[0], expected_job_id=logs[0].stem, expected_worktree=candidate)
        worker_request = strict_json((report / 'request.json').read_bytes())
        require(Path(worker_request['workspace']).samefile(candidate), 'worker workspace binding differs')
        prompt = (report / 'prompt.txt').read_bytes()
        require(prompt == worker_request['prompt'].encode('utf-8'), 'normalized request/prompt differs')
        prompt_fences = re.findall(rb'^- Approved runtime examples JSON: ([^\r\n]*)$', prompt, re.M)
        require(len(prompt_fences) == 1 and canonical(strict_json(prompt_fences[0])) == canonical(cases), 'worker consumed unapproved examples')
        worker_report = strict_json((report / 'worker.json').read_bytes())
        require(worker_report['cases_sha256'] == case_pin and worker_report['case_count'] == 8 and
                worker_report['external_model_called'] is False and
                worker_report['request_sha256'] == digest(report / 'request.json') and
                worker_report['candidate_sha256'] == digest(candidate / 'main.cjs'), 'worker output binding differs')
        require({p.name for p in candidate.iterdir()} == {'.git', 'README.md', 'main.cjs'}, 'unexpected worker writes')
        require(tree(original) == original_before and tree(protected) == protected_before, 'builder changed protected inputs')
        worker_report_before = tree(report)
        candidate_pin = source_digest(candidate)
        wrong = out / 'wrong'
        wrong.mkdir()
        needle = "fs.writeSync(1, Buffer.from(row.stdout_base64, 'base64'));"
        code = (candidate / 'main.cjs').read_text(encoding='utf-8')
        require(code.count(needle) == 1, 'negative mutation target missing')
        (wrong / 'main.cjs').write_bytes(code.replace(needle,
            "fs.writeSync(1, Buffer.concat([Buffer.from(row.stdout_base64, 'base64'), Buffer.from(' ')]));").encode('utf-8'))
        common = [sys.executable, ROOT / 'scripts/ree_runtime_handoff.py', 'compare']
        for key, value in kwargs.items():
            if key in ['operator_approved', 'for_external_model', 'allow_external_model']:
                if value: common.append('--' + key.replace('_', '-'))
            else: common += ['--' + key.replace('_', '-'), value]
        common += ['--observer', observer, '--observer-sha256', observer_pin, '--trusted-local-execution']
        comparisons = []
        comparison_contract = dict(manifest, cases=cases)
        for name, target, expected, state in [('pass', candidate, 0, 'passed'), ('fail', wrong, 1, 'failed')]:
            destination = out / ('compare-' + name)
            result = run('comparison-' + name, [*common, '--candidate-root', target, '--output', destination], expected=expected)
            returned = strict_json(result.stdout)
            comparisons.append((destination, returned, target, state))
            require(result.returncode == expected, 'comparison command status differs')
        # Reread all receipts and exact raw captures after every execution, not just cached returns.
        validate_observation_binding(strict_json((observations / 'receipt.json').read_bytes()), **request)
        reconcile_original(observations, receipt_pin, proposal)
        require(verify_handoff(output=out / 'handoff', **kwargs) == handoff, 'handoff changed')
        bindings = [reconcile_comparison(destination, returned, comparison_contract, target, node, observer_pin, state)
                    for destination, returned, target, state in comparisons]
        require(qualify_builder_log(logs[0], expected_job_id=logs[0].stem, expected_worktree=candidate) == builder,
                'builder log changed')
        require(tree(original) == original_before and tree(protected) == protected_before and
                tree(out / 'handoff') == public_before and tree(report) == worker_report_before and
                source_digest(candidate) == candidate_pin and digest(worker) == worker_pin,
                'source/protected/public/worker inventories changed')
        require(require_build_provenance(ROOT, cli, args.build_receipt) == build_binding, 'CLI build binding changed')
        require_server_binary(ROOT, server, args.build_receipt, build_receipt)
        require(source_inventory(ROOT) == rust and digest(observer) == observer_pin and
                {'cli': digest(cli), 'server': digest(server), 'node': digest(node)} == binaries and
                {str(path.relative_to(ROOT)): digest(path) for path in frozen} == helpers,
                'qualification source/helper/binary freeze changed; rerun after freezing concurrent edits')
        for step in steps:
            for stream in ['stdout', 'stderr']:
                require(digest(out / (step['name'] + '.' + stream)) == step[stream + '_sha256'], 'retained command stream changed')
        require(strict_json((out / 'observer-build.json').read_bytes()) == observer_build, 'observer build receipt changed')
        final = {'schema': 'ghost-ree-runtime-handoff-qualification-v1', 'status': 'passed',
            'real_target_execution': True, 'real_factory_builder': True, 'external_model_called': False,
            'live_rea_provider': False, 'builder_kind': 'scripted finite recorded-input lookup, not an LLM',
            'approval_authority': 'synthetic fixture declaration, NOT authenticated user approval',
            'fixture_seed_repo': str(seed), 'fixture_seed_head': seed_head, 'git_commit_history_reconciled': False,
            'general_equivalence': False, 'public_probe_count': len(cases),
            'runtime_invocations': sum(len(row['runs']) for row in receipt['probes']) +
                sum(sum(len(row['runs']) for row in strict_json((directory / 'candidate-observations/receipt.json').read_bytes())['probes'])
                    for directory, _, _, _ in comparisons),
            'byte_only_json_whitespace_negative_rejected': True, 'comparisons': bindings,
            'python': sys.executable, 'binaries_sha256': dict(binaries, observer=observer_pin),
            'helpers_sha256': helpers, 'source_sha256': source_pin, 'receipt_sha256': receipt_pin,
            'build_receipt_path': str(args.build_receipt.resolve()), 'build_binding': build_binding,
            'observer_build': observer_build, 'builder': builder, 'worker_sha256': worker_pin,
            'worker_report': worker_report, 'worker_report_inventory': worker_report_before,
            'protected_before': protected_before, 'protected_after': tree(protected),
            'original_before': original_before, 'original_after': tree(original), 'handoff': manifest, 'steps': steps,
            'limitations': ['Finite public recorded inputs only, not inferred rules or general equivalence.',
                'Synthetic fixture-only approval; not authenticated user identity or real user disclosure approval.',
                'No external network/model or REA invoked; custom scripted fixture is not AI reconstruction.',
                'Trusted-local code execution; not hostile-code isolation or metadata/permission/TOCTOU attestation.',
                'CLI/server built and hash-bound; server HTTP service is not exercised.']}
        path = out / 'qualification.json'
        path.write_bytes(json.dumps(final, indent=2).encode('utf-8'))
        require(strict_json(path.read_bytes()) == final, 'qualification persistence differs')
        print(json.dumps({'status': final['status'], 'receipt': str(path), 'receipt_sha256': digest(path),
                          'public_probe_count': len(cases), 'runtime_invocations': final['runtime_invocations'],
                          'builder_kind': final['builder_kind'], 'comparisons': bindings}, indent=2))
    except Exception as error:
        (out / 'failure.json').write_bytes(json.dumps({'status': 'failed', 'error': str(error), 'steps': steps}, indent=2).encode('utf-8'))
        raise


if __name__ == '__main__':
    main()
