"""Prepare a single-split software-context engineering diagnostic, never adopt it."""
import argparse
import importlib.util
import json
from pathlib import Path
import sys

REGISTERED = Path(__file__).resolve().parents[1] / 'context-selection'
NATIVE_FILES = ('benchmark.json', 'baseline.json', 'search-space.json',
                'ranker.py', 'evaluator.py', 'protocol.py')


def registered_protocol():
    spec = importlib.util.spec_from_file_location('_software_context_protocol', REGISTERED / 'protocol.py')
    module = importlib.util.module_from_spec(spec)
    exec(compile((REGISTERED / 'protocol.py').read_bytes(), str(REGISTERED / 'protocol.py'), 'exec'),
         module.__dict__)
    return module


def admit_work(protocol, sources, configs, query_count):
    """Reuse the registered ranker's guard without retaining global imports."""
    spec = importlib.util.spec_from_file_location('_software_context_ranker', REGISTERED / 'ranker.py')
    ranker = importlib.util.module_from_spec(spec)
    prior, paths, bytecode = sys.modules.get('protocol'), list(sys.path), sys.dont_write_bytecode
    try:
        sys.modules['protocol'] = protocol
        exec(compile((REGISTERED / 'ranker.py').read_bytes(), str(REGISTERED / 'ranker.py'), 'exec'),
             ranker.__dict__)
        for config in configs:
            ranker.admit_work(sources, config, query_count)
    finally:
        sys.dont_write_bytecode = bytecode
        sys.path[:] = paths
        if prior is None:
            sys.modules.pop('protocol', None)
        else:
            sys.modules['protocol'] = prior


def admit_obligation_unions(protocol, queries):
    for query in queries:
        merged = []
        intervals = sorted((item['source_id'], item['start_byte'], item['end_byte'])
                           for item in query['obligations'])
        for identity, start, end in intervals:
            if merged and merged[-1][0] == identity and start <= merged[-1][2]:
                merged[-1][2] = max(end, merged[-1][2])
            else:
                merged.append([identity, start, end])
        cost = sum(end - start for _, start, end in merged) + max(0, len(merged) - 1)
        protocol.require(cost <= protocol.BUDGET,
                         'required obligation union exceeds 512 bytes with separators: ' + query['id'])


def encoded(value):
    return (json.dumps(value, ensure_ascii=False, allow_nan=False, sort_keys=True,
                       indent=2) + '\n').encode('utf-8')


def disjoint(first, second):
    return first != second and first not in second.parents and second not in first.parents


def prepare(packet: Path, output: Path) -> dict:
    """Admit the entire packet before exclusively creating native input files."""
    destination = Path(output)
    if destination.exists() or destination.is_symlink():
        raise FileExistsError('output already exists: ' + str(destination))
    packet, output = Path(packet).resolve(strict=True), destination.resolve()
    protocol = registered_protocol()
    protocol.require(disjoint(packet, output), 'packet and output must be disjoint')
    if output.exists() or output.is_symlink():
        raise FileExistsError('output already exists: ' + str(output))
    document, raw = protocol.read_json(packet)
    protocol.exact_fields(document, {'schema_version', 'sources', 'queries', 'baseline',
                                    'candidates', 'provenance'}, 'packet')
    manifest = {field: document[field] for field in ('schema_version', 'sources', 'queries')}
    manifest['context_byte_budget'] = protocol.BUDGET
    sources = protocol.validate_manifest(manifest, trusted=True)
    admit_obligation_unions(protocol, manifest['queries'])
    baseline = protocol.validate_config(document['baseline'])
    candidates = protocol.sequence(document['candidates'], 16, 'candidates', nonempty=True)
    seen = {encoded(baseline)}
    for candidate in candidates:
        protocol.validate_config(candidate)
        key = encoded(candidate)
        protocol.require(key not in seen, 'duplicate candidate or candidate equals baseline')
        seen.add(key)
    admit_work(protocol, sources, [baseline, *candidates], len(manifest['queries']))
    provenance = document['provenance']
    protocol.exact_fields(provenance, {'kind', 'description'}, 'provenance')
    protocol.require(provenance['kind'] in ('authored-software-fixture', 'reviewed-software-source'),
                     'unsupported provenance kind')
    protocol.string(provenance['description'], 4096, 'provenance.description')
    payload = {'benchmark.json': encoded(manifest), 'baseline.json': encoded(baseline),
               'search-space.json': encoded({'candidates': candidates})}
    payload.update({name: (REGISTERED / name).read_bytes()
                    for name in ('ranker.py', 'evaluator.py', 'protocol.py')})
    receipt = dict(schema_version=1, packet_digest=protocol.tagged_digest(raw),
                   provenance=provenance, adoption_eligible=False, heldout_claimed=False,
                   scope='Single-split authored/reviewed software engineering diagnostic; '
                         'not independent scientific truth or coding efficacy.',
                   artifacts={name: protocol.tagged_digest(data) for name, data in sorted(payload.items())})
    payload['provenance.json'] = encoded(receipt)
    for data in payload.values():
        protocol.require(len(data) <= 4 * 1024 * 1024, 'native output file size limit')
    output.mkdir(parents=True, exist_ok=False)
    for name, data in sorted(payload.items()):
        with (output / name).open('xb') as handle:
            handle.write(data)
    (output / 'provenance.json').chmod(0o444)
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--packet', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    options = parser.parse_args()
    try:
        receipt = prepare(options.packet, options.output)
        print(json.dumps(receipt, sort_keys=True))
    except (ValueError, OSError, TypeError, RecursionError, OverflowError) as error:
        print('refused: ' + str(error), file=sys.stderr)
        return 2
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
