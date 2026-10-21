"""Independent retained-evidence readback for the finite system journey."""
import os
from pathlib import Path

from bridge_common import (canonical, check_pin, file_pin, read_bytes, read_json,
                           require, safe_path, sha256)
from bridge_factory_receipt import verify_factory_receipt
from bridge_findings import verify_collected_finding
from system_context import make_benchmark, public_cases
from system_contract import (check_runtime, fields, manifest_pins, validate_manifest)


def tree_pins(root):
    root = safe_path(root, must_exist=True)
    pending, pins, entries, total = [root], [], 0, 0
    while pending:
        current = safe_path(pending.pop(), must_exist=True)
        if current.is_dir():
            with os.scandir(current) as children:
                for child in children:
                    entries += 1
                    require(entries <= 1024, 'evidence tree entry quota exceeded')
                    pending.append(Path(child.path))
        else:
            pin = file_pin(current)
            total += pin['byte_len']
            require(total <= 128 * 1024 * 1024, 'evidence tree byte quota exceeded')
            pins.append(pin)
    return sorted(pins, key=lambda pin: pin['path'])


def verify_prepared(session, native_readback=False):
    from system_pipeline import invoke_ree, output_paths
    session = safe_path(session, must_exist=True)
    prepared = read_json(session / 'prepared.json')
    fields(prepared, {'schema_version', 'state', 'accepted', 'scope', 'general_equivalence',
                      'production_adoption', 'manifest', 'config', 'runtime', 'outputs',
                      'case_count', 'research'}, 'prepared journey')
    require(type(prepared['schema_version']) is int and prepared['schema_version'] == 1
            and prepared['state'] == 'awaiting_approval' and prepared['accepted'] is False
            and prepared['general_equivalence'] is False and prepared['production_adoption'] is False
            and prepared['scope'] == 'recorded-input-only', 'invalid prepared journey')
    require(check_pin(prepared['config']) == session / 'manifest.json', 'wrong configuration binding')
    check_pin(prepared['manifest'])
    config = validate_manifest(read_json(session / 'manifest.json'))
    require(canonical(config) == canonical(read_json(prepared['manifest']['path'])), 'manifest mismatch')
    check_runtime(prepared['runtime'])
    for pin in manifest_pins(config):
        check_pin(pin)
    require(type(prepared['outputs']) is list and prepared['outputs'] ==
            [file_pin(p) for p in output_paths(session)], 'prepared output set/bytes changed')
    handoff = session / 'ree-handoff'
    cases = public_cases(read_bytes(handoff / 'spec.md'), read_json(handoff / 'manifest.json'))
    require(type(prepared['case_count']) is int and prepared['case_count'] == len(cases), 'case count drift')
    require(read_json(session / 'benchmark/benchmark.json') == make_benchmark(cases),
            'Research benchmark differs from approved REE examples')
    examples = read_json(session / 'public-examples.json')
    require(examples == {'schema_version': 1, 'scope': 'recorded-input-only',
                         'node': config['ree']['node'], 'cases': cases}, 'checker examples differ')
    for pin in config['research']['workload']:
        require(read_bytes(session / 'benchmark' / Path(pin['path']).name) == read_bytes(pin['path']),
                'copied workload differs from configured source')
    for name, field in [('baseline.json', 'baseline'), ('search-space.json', 'search_space')]:
        require(read_bytes(session / 'benchmark' / name) == read_bytes(config['research'][field]['path']),
                'copied Research configuration differs')
    if native_readback:
        invoke_ree(config, 'verify', session)
        binding = verify_collected_finding(session / 'research-bridge', session / 'collection')
        require(prepared['research']['decision'] == binding['finding']['finding']['decision']
                and prepared['research']['production_adoption'] is False, 'research decision mismatch')
        from bridge_lifecycle import native
        status = native(session / 'research-bridge', 'status', 'ree-context')
        require(status['snapshot']['plan']['benchmark_digest'] ==
                sha256(read_bytes(session / 'benchmark/benchmark.json')), 'native benchmark binding mismatch')
    return config, prepared


def verify_system(session, proposed=None):
    session = safe_path(session, must_exist=True)
    config, prepared = verify_prepared(session, native_readback=True)
    result = read_json(session / 'result.json') if proposed is None else proposed
    dispatch = read_json(session / 'dispatch.json')
    require(result.get('state') == 'completed' and result.get('accepted') is True
            and result.get('unknown_effect') is False and result.get('general_equivalence') is False
            and result.get('production_adoption') is False and result.get('scope') == 'recorded-input-only'
            and result.get('research') == prepared['research'], 'system result is not an accepted finite journey')
    require(check_pin(dispatch['prepared']) == session / 'prepared.json', 'wrong preparation identity')
    check_pin(dispatch['approval'])
    approval = read_json(dispatch['approval']['path'])
    factory = verify_factory_receipt(approval, dispatch['prior_runs'])
    require(check_pin(result['factory']) == session / 'factory-result.json', 'wrong Factory receipt')
    retained = read_json(session / 'factory-result.json')
    require(retained.get('passed') is True and retained.get('unknown_effect') is False,
            'retained Factory outcome failed')
    for field in ('job_id', 'runlog', 'evidence_pins', 'candidate'):
        require(retained[field] == factory[field], 'Factory evidence changed')
    require(result['candidate'] == factory['candidate'], 'system candidate differs from Factory')
    require(tree_pins(session / 'comparison') == result['comparison_pins'], 'REE comparison evidence changed')
    comparison = read_json(session / 'comparison/comparison.json')
    cases = read_json(session / 'public-examples.json')['cases']
    require(comparison.get('state') == 'passed' and comparison.get('integrity_verified') is True
            and comparison.get('general_equivalence') is False
            and comparison.get('candidate_root') == factory['candidate']['worktree']
            and comparison.get('observer_sha256') == config['ree']['observer']['sha256'][7:]
            and [(r['id'], r['probe_id'], r['matches']) for r in comparison['cases']] ==
                [(r['id'], r['probe_id'], True) for r in cases], 'comparison identity or result mismatch')
    return {'passed': True, 'accepted': True, 'scope': 'recorded-input-only',
            'case_count': len(cases), 'candidate': factory['candidate'], 'research': prepared['research'],
            'general_equivalence': False, 'production_adoption': False}
