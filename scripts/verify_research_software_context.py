"""Verify real native campaigns on an admitted software diagnostic; stdlib only."""
import argparse
import json
from pathlib import Path
import re
import sys
sys.dont_write_bytecode = True

SOFTWARE = Path(__file__).resolve().parents[1] / 'research/software-context'
sys.path.insert(0, str(SOFTWARE))
from campaign import campaign, no_gain_packet
from evidence import Evidence, digest_file, save_json
from prepare import (NATIVE_FILES, REGISTERED, admit_obligation_unions, admit_work,
                     disjoint, encoded, prepare, registered_protocol)


def admit_root(root):
    protocol = registered_protocol()
    names = {*NATIVE_FILES, 'provenance.json'}
    protocol.require({path.name for path in root.iterdir()} == names,
                     'benchmark root must contain exactly native inputs and provenance.json')
    payload = {}
    for name in sorted(names):
        path = root / name
        protocol.require(path.is_file() and not path.is_symlink(), 'nonregular benchmark input: ' + name)
        with path.open('rb') as handle:
            raw = handle.read(4 * 1024 * 1024 + 1)
        protocol.require(len(raw) <= 4 * 1024 * 1024, 'native input file size limit')
        payload[name] = raw
    provenance, _ = protocol.read_json(root / 'provenance.json')
    protocol.exact_fields(provenance, {'schema_version', 'packet_digest', 'provenance',
                                     'adoption_eligible', 'heldout_claimed', 'scope', 'artifacts'}, 'provenance receipt')
    protocol.integer(provenance['schema_version'], 1, 1, 'provenance.schema_version')
    protocol.require(provenance['adoption_eligible'] is False and provenance['heldout_claimed'] is False,
                     'diagnostic cannot claim adoption or heldout evidence')
    protocol.exact_fields(provenance['provenance'], {'kind', 'description'}, 'provenance')
    protocol.require(provenance['provenance']['kind'] in
                     ('authored-software-fixture', 'reviewed-software-source'), 'unsupported provenance kind')
    protocol.string(provenance['provenance']['description'], 4096, 'provenance.description')
    protocol.string(provenance['scope'], 4096, 'provenance.scope')
    protocol.require(type(provenance['packet_digest']) is str and
                     re.fullmatch(r'sha256:[0-9a-f]{64}', provenance['packet_digest']), 'invalid packet digest')
    protocol.exact_fields(provenance['artifacts'], NATIVE_FILES, 'provenance.artifacts')
    protocol.require(provenance['artifacts'] == {name: protocol.tagged_digest(payload[name])
                                              for name in NATIVE_FILES}, 'benchmark provenance digest mismatch')
    for name in ('ranker.py', 'evaluator.py', 'protocol.py'):
        protocol.require(payload[name] == (REGISTERED / name).read_bytes(), 'unregistered script: ' + name)
    manifest, _ = protocol.read_json(root / 'benchmark.json')
    sources = protocol.validate_manifest(manifest, trusted=True)
    admit_obligation_unions(protocol, manifest['queries'])
    baseline, _ = protocol.read_json(root / 'baseline.json')
    protocol.validate_config(baseline)
    space, _ = protocol.read_json(root / 'search-space.json')
    protocol.exact_fields(space, {'candidates'}, 'search-space')
    candidates = protocol.sequence(space['candidates'], 16, 'candidates', nonempty=True)
    seen = {encoded(baseline)}
    for config in candidates:
        protocol.validate_config(config)
        key = encoded(config)
        protocol.require(key not in seen, 'duplicate candidate or candidate equals baseline')
        seen.add(key)
    admit_work(protocol, sources, [baseline, *candidates], len(manifest['queries']))
    return payload, provenance


def verify(binary, binary_sha256, benchmark_root, output, allow_trusted_local=False):
    if not allow_trusted_local:
        raise ValueError('verification requires --allow-trusted-local; process supervision is not sandbox isolation')
    if type(binary_sha256) is not str or not re.fullmatch(r'(sha256:)?[0-9a-f]{64}', binary_sha256):
        raise ValueError('--binary-sha256 must be lowercase hex, optionally prefixed sha256:')
    binary = Path(binary).resolve(strict=True)
    benchmark = Path(benchmark_root).resolve(strict=True)
    destination = Path(output)
    if destination.exists() or destination.is_symlink():
        raise FileExistsError('output already exists: ' + str(destination))
    output = destination.resolve()
    if not disjoint(benchmark, output) or not disjoint(binary, output):
        raise ValueError('output must be disjoint from benchmark and binary')
    if output.exists() or output.is_symlink():
        raise FileExistsError('output already exists: ' + str(output))
    identity = digest_file(binary)
    expected = binary_sha256 if binary_sha256.startswith('sha256:') else 'sha256:' + binary_sha256
    if identity != expected:
        raise ValueError('binary SHA-256 does not match the required pin')
    payload, provenance = admit_root(benchmark)
    output.mkdir(parents=True, exist_ok=False)
    evidence = Evidence(output, binary, identity)
    try:
        inputs = output / 'inputs'
        inputs.mkdir()
        for name, raw in sorted(payload.items()):
            with (inputs / name).open('xb') as handle:
                handle.write(raw)
        (inputs / 'provenance.json').chmod(0o444)
        campaign(evidence, inputs, 'software-context')
        control_packet = output / 'no-gain-packet.json'
        save_json(control_packet, no_gain_packet(inputs, provenance))
        control = output / 'no-gain-inputs'
        prepare(control_packet, control)
        retained = campaign(evidence, control, 'no-gain')
        evidence.check('no_gain_retains_baseline', retained['selected_candidate_index'] is None and
                       retained['finding']['decision'] == 'defer' and
                       retained['baseline'] == retained['candidates'][0]['scores'])
        evidence.check('original_inputs_and_provenance_unchanged',
                       all((benchmark / name).read_bytes() == raw == (inputs / name).read_bytes()
                           for name, raw in payload.items()))
        evidence.check('binary_unchanged', digest_file(binary) == identity)
        evidence.check('unique_check_names', len({c['name'] for c in evidence.checks}) == len(evidence.checks))
        evidence.completed = True
        evidence.save()
        return dict(status='passed', check_count=len(evidence.checks), receipt=str(output / 'receipt.json'),
                    adoption_eligible=False, heldout_claimed=False)
    except Exception as error:
        evidence.error = str(error)
        evidence.save()
        raise


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--binary-sha256', required=True)
    parser.add_argument('--benchmark-root', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--allow-trusted-local', action='store_true')
    options = parser.parse_args()
    try:
        result = verify(options.binary, options.binary_sha256, options.benchmark_root,
                        options.output, options.allow_trusted_local)
        print(json.dumps(result, sort_keys=True))
    except (ValueError, OSError, KeyError, TypeError, RecursionError, OverflowError) as error:
        print('refused: ' + str(error), file=sys.stderr)
        return 2
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
