"""Derive a conformance benchmark only from the approved finite REE export."""
import base64
import binascii
from pathlib import Path

from bridge_common import BridgeError, canonical, new_bytes, new_json, parse_json, read_bytes, require, sha256
from system_contract import fields

PREFIX = 'Approved runtime examples JSON: '
CASE_FIELDS = {'id', 'probe_id', 'scope', 'input', 'exit_code', 'stdout_base64', 'stderr_base64'}


def validate_cases(cases):
    require(type(cases) is list and 1 <= len(cases) <= 16, 'one to sixteen public cases required')
    identities, probes = set(), set()
    for case in cases:
        fields(case, CASE_FIELDS, 'public example')
        for name, seen in [('id', identities), ('probe_id', probes)]:
            value = case[name]
            require(type(value) is str and value.strip() and len(value.encode()) <= 128 and
                    value not in seen, 'invalid or duplicate public example identity')
            seen.add(value)
        require(case['scope'] == 'recorded-input-only', 'finite-example scope required')
        require(type(case['exit_code']) is int and -(2 ** 31) <= case['exit_code'] < 2 ** 32,
                'invalid recorded exit code')
        for name, limit in [('stdout_base64', 65536), ('stderr_base64', 8192)]:
            require(type(case[name]) is str and len(case[name]) <= limit * 2, 'invalid encoded stream')
            try:
                blob = base64.b64decode(case[name], validate=True)
            except (binascii.Error, ValueError) as error:
                raise BridgeError('invalid encoded stream') from error
            require(len(blob) <= limit and base64.b64encode(blob).decode() == case[name],
                    'noncanonical or oversized encoded stream')
        canonical(case['input'])
    return cases


def public_cases(spec, binding):
    require(type(binding) is dict and binding.get('schema') == 'ghost-ree-runtime-handoff-v1'
            and binding.get('state') == 'ready' and binding.get('scope') == 'recorded-input-only'
            and binding.get('general_equivalence') is False and binding.get('builder_executed') is False
            and binding.get('evidence_kind') == 'runtime-observation', 'unqualified REE export')
    require(sha256(spec)[7:] == binding.get('spec_sha256'), 'REE spec bytes differ')
    rows = [line[len(PREFIX):] for line in spec.decode('utf-8', 'strict').splitlines()
            if line.startswith(PREFIX)]
    require(len(rows) == 1, 'exactly one public-example declaration required')
    return validate_cases(parse_json(rows[0].encode()))


def make_benchmark(cases):
    validate_cases(cases)
    sources, queries = [], []
    for index, case in enumerate(cases):
        identity = 'example%03d' % index
        text = identity + ' ' + canonical(case).decode()
        raw = text.encode()
        require(len(raw) <= 512, 'public example exceeds the full-context budget; never truncated')
        sources.append({'id': identity, 'path': identity + '.txt', 'text': text, 'digest': sha256(raw)})
        queries.append({'id': identity, 'family': identity, 'cohort': 'approved-examples',
                        'query': identity, 'obligations': [{'source_id': identity,
                        'start_byte': 0, 'end_byte': len(raw)}]})
    absent = 'ghostsystemunobservedquestion'
    text = canonical(sources).decode().casefold()
    while absent in text:
        absent += 'x'
    queries.append({'id': 'absent', 'family': 'absent', 'cohort': 'negative',
                    'query': absent, 'obligations': []})
    return {'schema_version': 1, 'context_byte_budget': 512, 'sources': sources, 'queries': queries}


def create_context(config, session):
    handoff = session / 'ree-handoff'
    cases = public_cases(read_bytes(handoff / 'spec.md'),
                         parse_json(read_bytes(handoff / 'manifest.json')))
    benchmark = session / 'benchmark'
    benchmark.mkdir()
    for pin in config['research']['workload']:
        new_bytes(benchmark / Path(pin['path']).name, read_bytes(pin['path']))
    for name, field in [('baseline.json', 'baseline'), ('search-space.json', 'search_space')]:
        new_bytes(benchmark / name, read_bytes(config['research'][field]['path']))
    new_json(benchmark / 'benchmark.json', make_benchmark(cases))
    new_json(session / 'public-examples.json', {'schema_version': 1,
             'scope': 'recorded-input-only', 'node': config['ree']['node'], 'cases': cases})
    return cases
