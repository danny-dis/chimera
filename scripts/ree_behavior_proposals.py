"""Derive local, UNAPPROVED finite requirements from pinned runtime observations.

No model, builder, original-source read, approval or generalization is performed.
A receipt pin binds retained bytes; it is not signed execution authentication.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import stat
import sys


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(',', ':'), allow_nan=False)


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def valid_digest(value):
    return isinstance(value, str) and re.fullmatch('[0-9a-f]{64}', value) is not None


def ordinary(path, *, directory=False):
    path = Path(path)
    require(path.is_absolute(), 'absolute artifact path required')
    for ancestor in (path, *path.parents):
        metadata = ancestor.lstat()
        require(not stat.S_ISLNK(metadata.st_mode) and
                not getattr(metadata, 'st_file_attributes', 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT,
                'symlink/reparse artifact rejected')
        require(stat.S_ISDIR(metadata.st_mode) or stat.S_ISREG(metadata.st_mode), 'special artifact rejected')
    require(path.is_dir() if directory else path.is_file(), 'wrong artifact type')
    return path


def read_bounded(path, limit):
    path = ordinary(path)
    with path.open('rb') as stream:
        raw = stream.read(limit + 1)
    require(len(raw) <= limit, 'artifact exceeds byte quota')
    return raw


def strict_json(raw):
    def pairs(items):
        result = {}
        for key, value in items:
            require(key not in result, 'duplicate JSON key')
            result[key] = value
        return result
    def invalid(value):
        raise RuntimeError('non-JSON number: ' + value)
    try:
        value = json.loads(raw, object_pairs_hook=pairs, parse_constant=invalid)
        canonical(value)  # Also rejects overflow such as 1e999 parsed as infinity.
        return value
    except (ValueError, UnicodeError, RecursionError) as error:
        raise RuntimeError('invalid bounded JSON') from error


def validate_manifest(manifest):
    require(isinstance(manifest, dict) and set(manifest) == {'schema', 'visibility', 'probes'} and
            manifest['schema'] == 'ghost-ree-public-probes-v1' and manifest['visibility'] == 'public-discovery',
            'only public discovery probe manifests are admitted')
    probes = manifest['probes']
    require(isinstance(probes, list) and 1 <= len(probes) <= 16, 'probe count out of bounds')
    ids = set()
    for probe in probes:
        require(isinstance(probe, dict) and set(probe) == {'id', 'input'}, 'input-only probes required')
        identifier = probe['id']
        require(isinstance(identifier, str) and re.fullmatch('[A-Za-z0-9_-]{1,64}', identifier) and
                identifier not in ids, 'invalid or duplicate probe ID')
        ids.add(identifier)
        require(len(canonical(probe['input']).encode()) <= 4096, 'probe input exceeds byte quota')
    return probes


def derive_proposals(observations, receipt_sha256):
    """Independently re-read raw captures and propose only repeatable finite facts."""
    observations = ordinary(Path(observations), directory=True)
    require(valid_digest(receipt_sha256), 'explicit valid receipt pin required')
    raw = read_bounded(observations / 'receipt.json', 262144)
    require(sha(raw) == receipt_sha256, 'observation receipt pin mismatch')
    receipt = strict_json(raw)
    require(isinstance(receipt, dict) and receipt.get('schema') == 'ghost-ree-observations-v1' and
            receipt.get('state') == 'complete' and receipt.get('error') is None,
            'complete observation receipt required')
    for key, expected in [('trusted_local_execution', True), ('integrity_verified', True),
                          ('builder_executed', False), ('operator_approved', False), ('general_equivalence', False)]:
        require(receipt.get(key) is expected, 'invalid observation authority: ' + key)
    for key in ['source_sha256', 'probes_sha256', 'node_sha256']:
        require(valid_digest(receipt.get(key)), 'invalid identity digest: ' + key)
    manifest_raw = read_bounded(observations / 'probe-manifest.json', 65536)
    require(sha(manifest_raw) == receipt['probes_sha256'], 'retained probe manifest changed')
    probes = validate_manifest(strict_json(manifest_raw))
    rows = receipt.get('probes')
    require(isinstance(rows, list) and len(rows) == len(probes), 'observation count differs from probes')
    limits = receipt.get('limits', {})
    for name, maximum in [('stdout_bytes', 65536), ('stderr_bytes', 8192)]:
        require(type(limits.get(name)) is int and 1 <= limits[name] <= maximum, 'unsupported capture bound')
    proposals, observed, unknowns, artifacts = [], [], [], {'receipt.json': receipt_sha256,
                                                          'probe-manifest.json': sha(manifest_raw)}
    for index, (probe, row) in enumerate(zip(probes, rows)):
        require(isinstance(row, dict) and row.get('id') == probe['id'] and 'input' in row and
                canonical(row['input']) == canonical(probe['input']), 'ordered probe binding mismatch')
        runs = row.get('runs')
        require(isinstance(runs, list) and len(runs) == 2, 'exactly two observations required')
        signatures, streams = [], []
        for repeat, run in enumerate(runs):
            require(isinstance(run, dict) and type(run.get('exit_code')) is int and
                    -(2**31) <= run['exit_code'] < 2**31, 'numeric exit code required')
            captured = {}
            for stream in ['stdout', 'stderr']:
                name = f'{index}-{repeat}.{stream}'
                require(run.get(stream + '_file') == name, 'unexpected capture path')
                blob = read_bounded(observations / name, limits[stream + '_bytes'])
                require(sha(blob) == run.get(stream + '_sha256'), 'raw capture digest mismatch')
                artifacts[name] = sha(blob)
                captured[stream] = blob
            signatures.append((run['exit_code'], captured['stdout'], captured['stderr']))
            streams.append(captured)
        stable = signatures[0] == signatures[1]
        require(type(row.get('stable')) is bool and row['stable'] is stable, 'repeatability claim mismatch')
        observed.append({'probe_id': probe['id'], 'stable': stable, 'observation_runs': [0, 1]})
        if not stable:
            unknowns.append({'probe_id': probe['id'], 'reason': 'repeated-results-differ',
                             'requirement_proposed': False})
            continue
        output = streams[0]['stdout']
        try:
            parsed = strict_json(output)
        except RuntimeError:
            parsed = None
        proposal = {'id': 'observed-' + probe['id'], 'probe_id': probe['id'],
            'basis': 'repeated-runtime-observation', 'scope': 'recorded-input-only',
            'input': probe['input'], 'observed_exit_code': runs[0]['exit_code'],
            'stdout_sha256': runs[0]['stdout_sha256'], 'stderr_sha256': runs[0]['stderr_sha256'],
            'observation_runs': [0, 1], 'operator_approved': False,
            'statement': 'For this recorded input only, reproduce the recorded exit code and exact stdout/stderr bytes; behavior for other inputs is unknown.'}
        # A JSON convenience view is not the exact-output oracle. Null is valid JSON.
        try:
            strict_json(output)
            proposal['observed_json'] = parsed
        except RuntimeError:
            proposal['stdout_format'] = 'not-strict-json'
        proposals.append(proposal)
    unknowns.extend([{'reason': 'unprobed-inputs-and-other-invocations'},
                     {'reason': 'two-matching-runs-do-not-prove-determinism'},
                     {'reason': 'no-general-behavior-rule-inferred'},
                     {'reason': 'no-independent-correctness-oracle-for-observed-behavior'}])
    return {'schema': 'ghost-ree-behavior-proposals-v1', 'state': 'proposed',
            'operator_approved': False, 'builder_executed': False, 'general_equivalence': False,
            'observations_directory': str(observations), 'receipt_sha256': receipt_sha256,
            'source_sha256': receipt['source_sha256'], 'probes_sha256': receipt['probes_sha256'],
            'node_sha256': receipt['node_sha256'], 'artifacts': artifacts,
            'observations': observed, 'proposals': proposals, 'inferences': [], 'unknowns': unknowns,
            'limitations': ['Local pinned bytes are not signed execution authentication.',
                            'Observed behavior may include original-program defects.',
                            'Public-discovery is an operator declaration, not automatic privacy detection.',
                            'No approval export or external model forwarding is implemented.']}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--observations', required=True, type=Path)
    parser.add_argument('--receipt-sha256', required=True)
    args = parser.parse_args()
    raw = json.dumps(derive_proposals(args.observations, args.receipt_sha256), indent=2, ensure_ascii=False)
    sys.stdout.buffer.write((raw + '\n').encode('utf-8'))


if __name__ == '__main__':
    main()
