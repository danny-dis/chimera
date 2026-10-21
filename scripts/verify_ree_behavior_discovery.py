"""Build and qualify public-input runtime observation -> UNAPPROVED requirements.

This is an authored trusted-local fixture, not arbitrary-program reconstruction,
REA semantic authentication, a hostile-code sandbox, or model qualification.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import sys
import time

from build_ree_factory import source_inventory
from ree_behavior_proposals import canonical, derive_proposals, require, sha, strict_json, validate_manifest, valid_digest, read_bounded
from ree_qualification_support import capture_run, qualification_output
from verify_ree import digest
from verify_ree_reconstruction import source_digest

ROOT = Path(__file__).resolve().parents[1]
BUILD_COMMAND = ['cargo', 'build', '-p', 'ghost-ree', '--bin', 'ghost-ree-observe',
                 '--locked', '--offline', '--message-format=json']


def preflight(trusted_local_execution):
    require(trusted_local_execution is True, 'explicit trusted-local execution approval required')
    require(not sys.flags.optimize, 'optimized Python execution is unsupported')


def validate_observer_artifact(root, raw):
    """Validate actual Cargo messages, not a plausible executable filename."""
    root = Path(root)
    try:
        messages = [strict_json(line) for line in raw.splitlines() if line.strip()]
        require(any(row.get('reason') == 'build-finished' and row.get('success') is True for row in messages),
                'Cargo has no successful build-finished event')
        artifacts = [row for row in messages if row.get('reason') == 'compiler-artifact' and
                     row.get('target', {}).get('name') == 'ghost-ree-observe' and row.get('executable')]
        require(len(artifacts) == 1, 'exactly one observation binary artifact required')
        artifact = artifacts[0]
        binary = Path(artifact['executable'])
        expected = root / ('target/debug/ghost-ree-observe.exe' if os.name == 'nt' else 'target/debug/ghost-ree-observe')
        require(binary.samefile(expected) and artifact['target']['kind'] == ['bin'] and
                Path(artifact['target']['src_path']).samefile(root / 'crates/ghost-ree/src/bin/ghost-ree-observe.rs'),
                'observation artifact belongs to another binary/workspace')
        return binary
    except (OSError, KeyError, TypeError, ValueError) as error:
        raise RuntimeError('invalid observation build output') from error


def validate_observation_binding(receipt, *, source, node, manifest,
                                 source_sha256, node_sha256, probes_sha256):
    """Bind the returned recipe to the exact requested local inputs and pins."""
    require(isinstance(receipt, dict), 'observation receipt must be an object')
    for key, expected in [('source_sha256', source_sha256), ('node_sha256', node_sha256),
                          ('probes_sha256', probes_sha256)]:
        require(valid_digest(expected) and valid_digest(receipt.get(key)) and receipt[key] == expected,
                'requested observation digest mismatch: ' + key)
    try:
        for key, expected in [('source_root', source), ('entry', Path(source) / 'main.cjs'),
                              ('node', node), ('probe_manifest', manifest)]:
            value = receipt.get(key)
            require(type(value) is str and Path(value).is_absolute() and Path(value).samefile(expected),
                    'requested observation path mismatch: ' + key)
        require(source_digest(source) == source_sha256 and digest(node) == node_sha256 and
                digest(manifest) == probes_sha256, 'requested observation inputs changed')
        probes = validate_manifest(strict_json(Path(manifest).read_bytes()))
        rows = receipt.get('probes')
        require(isinstance(rows, list) and len(rows) == len(probes), 'requested probe count mismatch')
        for row, probe in zip(rows, probes):
            require(isinstance(row, dict) and set(row) == {'id', 'input', 'runs', 'stable'} and
                    canonical({'id': row['id'], 'input': row['input']}) == canonical(probe),
                    'requested observation recipe mismatch')
    except (OSError, ValueError, TypeError) as error:
        raise RuntimeError('invalid requested observation identity') from error


def reconcile_observations(records, proposals):
    """Recheck accepted bytes AND requested identities immediately before acceptance."""
    require(len(records) == len(proposals), 'final observation inventory mismatch')
    for record, expected_proposal in zip(records, proposals):
        raw = read_bounded(record['directory'] / 'receipt.json', 262144)
        require(sha(raw) == record['receipt_sha256'], 'accepted receipt changed')
        receipt = strict_json(raw)
        require(canonical(receipt) == canonical(record['receipt']), 'accepted observation receipt differs')
        validate_observation_binding(receipt, **record['request'])
        require(canonical(derive_proposals(record['directory'], record['receipt_sha256'])) ==
                canonical(expected_proposal), 'accepted proposal/evidence changed')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--node', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--trusted-local-execution', action='store_true')
    args = parser.parse_args()
    preflight(args.trusted_local_execution)
    node = args.node.resolve(strict=True)
    require(node.is_file(), 'explicit native Node executable required')
    out = qualification_output(ROOT, args.output)
    frozen = [Path(__file__).resolve(), ROOT / 'scripts/ree_behavior_proposals.py',
              ROOT / 'scripts/build_ree_factory.py', ROOT / 'scripts/ree_qualification_support.py',
              ROOT / 'scripts/verify_ree_reconstruction.py', ROOT / 'scripts/verify_ree.py',
              ROOT / 'examples/ree/ai-intervals/original.cjs',
              ROOT / 'examples/ree/behavior-discovery/probes.json']
    helpers = {str(path.relative_to(ROOT)): digest(path) for path in frozen}
    rust = source_inventory(ROOT)
    node_sha256 = digest(node)
    out.mkdir()
    steps = []
    env = os.environ.copy()
    env['CARGO_BUILD_JOBS'] = '1'
    def run(name, command, *, expected=0, timeout=180):
        started = time.monotonic()
        result = capture_run(list(map(str, command)), out / (name + '.stdout'), out / (name + '.stderr'),
                             cwd=ROOT, timeout=timeout, env=env)
        steps.append({'name': name, 'returncode': result.returncode,
                      'seconds': round(time.monotonic() - started, 3),
                      'stdout_sha256': sha(result.stdout), 'stderr_sha256': sha(result.stderr)})
        (out / 'progress.json').write_text(json.dumps(steps, indent=2), encoding='utf-8')
        require(result.returncode == expected, name + ': unexpected exit; diagnostics retained')
        return result
    try:
        built = run('cargo-build', BUILD_COMMAND, timeout=1800)
        binary = validate_observer_artifact(ROOT, built.stdout)
        require(source_inventory(ROOT) == rust, 'Rust/Cargo sources changed during build')
        binary_sha256 = digest(binary)
        build = {'command': BUILD_COMMAND, 'source_sha256': rust, 'binary_sha256': binary_sha256,
                 'cargo_stdout_sha256': sha(built.stdout), 'cargo_stderr_sha256': sha(built.stderr),
                 'attestation': 'local-controlled-build-not-signed'}
        (out / 'build.json').write_text(json.dumps(build, indent=2), encoding='utf-8')
        source = out / 'original'
        source.mkdir()
        shutil.copyfile(ROOT / 'examples/ree/ai-intervals/original.cjs', source / 'main.cjs')
        probes = out / 'public-probes.json'
        shutil.copyfile(ROOT / 'examples/ree/behavior-discovery/probes.json', probes)
        original_sha256 = source_digest(source)
        accepted_observations = []
        def observe(name, target, manifest):
            destination = out / name
            request = dict(source=target, node=node, manifest=manifest,
                source_sha256=source_digest(target), node_sha256=node_sha256, probes_sha256=digest(manifest))
            result = run(name, [binary, '--node', node, '--source-root', target, '--entry', 'main.cjs',
                '--probes', manifest, '--probes-sha256', request['probes_sha256'], '--source-sha256', request['source_sha256'],
                '--output', destination, '--trusted-local-execution'])
            returned = strict_json(result.stdout)
            persisted_raw = (destination / 'receipt.json').read_bytes()
            require(canonical(returned) == canonical(strict_json(persisted_raw)), 'observation stdout/readback mismatch')
            validate_observation_binding(returned, **request)
            accepted_observations.append({'directory': destination, 'receipt_sha256': sha(persisted_raw),
                                          'receipt': returned, 'request': request})
            return destination, returned, sha(persisted_raw)
        observed, receipt, pin = observe('observations', source, probes)
        require(receipt['state'] == 'complete' and receipt['integrity_verified'] is True and
                len(receipt['probes']) == 8 and all(row['stable'] is True for row in receipt['probes']),
                'stable authored observation fixture failed')
        proposed = run('proposal-command', [sys.executable, ROOT / 'scripts/ree_behavior_proposals.py',
                      '--observations', observed, '--receipt-sha256', pin])
        proposal = strict_json(proposed.stdout)
        require(canonical(proposal) == canonical(derive_proposals(observed, pin)), 'proposal independent readback differs')
        require(len(proposal['proposals']) == 8 and not proposal['operator_approved'] and
                proposal['inferences'] == [] and proposal['general_equivalence'] is False,
                'finite proposal boundary failed')
        samples = {row['probe_id']: row['observed_json'] for row in proposal['proposals']}
        # These independent qualification expectations never enter the probe manifest or generator.
        require(canonical(samples['overlap']) == canonical({'ok': True, 'merged': [[2, 7]], 'covered': 5}) and
                canonical(samples['disjoint-query']) == canonical({'ok': True, 'merged': [[1, 4], [8, 12]],
                    'covered': 7, 'intersections': [[2, 4], [8, 10]], 'queryCovered': 4}) and
                canonical(samples['missing-intervals']) == canonical({'ok': False, 'error': 'INTERVALS'}),
                'independent public-sample qualification mismatch')
        # Actual process-dependent output must remain unknown, not a proposed fixed rule.
        changing = out / 'changing-source'
        changing.mkdir()
        (changing / 'main.cjs').write_text('process.stdout.write(JSON.stringify({pid:process.pid}));\n', encoding='utf-8')
        one = out / 'one-public-probe.json'
        one.write_text(json.dumps({'schema': 'ghost-ree-public-probes-v1', 'visibility': 'public-discovery',
                                  'probes': [{'id': 'repeat', 'input': {}}]}), encoding='utf-8')
        changing_dir, changing_receipt, changing_pin = observe('changing-observations', changing, one)
        changing_proposal = derive_proposals(changing_dir, changing_pin)
        require(changing_proposal['proposals'] == [] and changing_receipt['probes'][0]['stable'] is False,
                'varying runtime output was promoted to fixed behavior')
        rejected = out / 'nonzero-source'
        rejected.mkdir()
        (rejected / 'main.cjs').write_text('process.stderr.write("expected rejection\\n");process.exitCode=7;\n', encoding='utf-8')
        nonzero_dir, nonzero_receipt, nonzero_pin = observe('nonzero-observations', rejected, one)
        nonzero_proposal = derive_proposals(nonzero_dir, nonzero_pin)
        require(nonzero_proposal['proposals'][0]['observed_exit_code'] == 7,
                'nonzero observed status was lost')
        tampered = out / 'tampered-observations'
        shutil.copytree(observed, tampered)
        (tampered / '0-0.stdout').write_bytes(b'altered capture')
        tamper_rejected = False
        try:
            derive_proposals(tampered, pin)
        except RuntimeError:
            tamper_rejected = True
        require(tamper_rejected, 'altered raw evidence was accepted')
        reconcile_observations(accepted_observations, [proposal, changing_proposal, nonzero_proposal])
        for step in steps:
            for stream in ['stdout', 'stderr']:
                require(digest(out / (step['name'] + '.' + stream)) == step[stream + '_sha256'],
                        'retained qualification capture changed')
        require(strict_json(read_bounded(out / 'build.json', 1048576)) == build, 'retained build receipt changed')
        require(source_inventory(ROOT) == rust and digest(binary) == binary_sha256 and digest(node) == node_sha256 and
                {str(path.relative_to(ROOT)): digest(path) for path in frozen} == helpers and
                source_digest(source) == original_sha256 and digest(probes) == receipt['probes_sha256'],
                'source/helper/binary/probe identities changed during qualification')
        result = {'schema': 'ghost-ree-behavior-discovery-qualification-v1', 'status': 'passed',
            'real_target_execution': True, 'live_rea_provider': False, 'external_model_called': False,
            'automatic_general_requirements': False, 'operator_approved': False,
            'build': build, 'helpers_sha256': helpers, 'node_sha256': node_sha256,
            'source_sha256': original_sha256, 'receipt_sha256': pin,
            'public_probe_count': len(receipt['probes']), 'runtime_invocations': sum(len(row['runs']) for row in
                receipt['probes'] + changing_receipt['probes'] + nonzero_receipt['probes']),
            'proposed_requirements': len(proposal['proposals']), 'sample_observations': samples,
            'proposal_stdout_sha256': sha(proposed.stdout), 'changing_proposals': len(changing_proposal['proposals']),
            'nonzero_observed_exit_code': nonzero_proposal['proposals'][0]['observed_exit_code'],
            'tampered_capture_rejected': tamper_rejected, 'steps': steps,
            'limitations': 'Authored trusted-local finite probes only. No generalization, independent correctness oracle, authenticated approval, builder integration or hostile-code confinement. REA inspection and AI reconstruction are separate lanes.'}
        (out / 'qualification.json').write_text(json.dumps(result, indent=2), encoding='utf-8')
        print(json.dumps(result, indent=2))
    except Exception as error:
        (out / 'failure.json').write_text(json.dumps({'status': 'failed', 'error': str(error), 'steps': steps}, indent=2), encoding='utf-8')
        raise


if __name__ == '__main__':
    main()
