"""Synthetic acceptance tests only: never live-provider qualification evidence."""
import hashlib
import json
from pathlib import Path
import sys

import pytest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))


def qualifier():
    # A missing implementation is an explicit RED assertion, not an import error.
    assert (ROOT / 'scripts/verify_ree_cli.py').is_file(), 'canonical qualifier missing'
    import verify_ree_cli
    return verify_ree_cli


def large_fixture(paths=('a.js', 'b.js'), status='complete'):
    coverage = {'status': status, 'truncated': False,
                'omitted_count': 0 if status == 'complete' else None, 'limits': []}
    raw = {'evidence_id': 'synthetic-only', 'normalized_result': {
        'graph': {'nodes': [{'kind': 'javascript-module', 'observations': [
            {'properties': {'semantic_role': 'source-module', 'path': p}}]} for p in paths],
            'edges': [], 'coverage': coverage},
        'semantic_graph': {'evidence_contexts': []}}}
    data = json.dumps(raw).encode() + b' ' * (8 * 1024 * 1024)
    report = {'evidence_id': raw['evidence_id'], 'coverage': dict(coverage),
              'module_count': len(set(paths)), 'module_paths': sorted(set(paths))[:32],
              'node_count': len(paths), 'edge_count': 0, 'unknown_evidence_contexts': 0,
              'projection_limited': len(set(paths)) > 32, 'runtime_verified': False,
              'limitations': [] if status == 'complete' else ['Synthetic provider result budget limitation.'],
              'raw_sha256': hashlib.sha256(data).hexdigest()}
    return raw, report, data


def test_complete_large_matches_exact_counts_paths_and_hashes():
    raw, report, data = large_fixture()
    result = qualifier().summarize_large(raw, report, ['b.js', 'a.js'], data)
    assert result['authored_module_count'] == result['observed_module_count'] == 2
    assert result['observed_module_paths'] == ['a.js', 'b.js']
    assert result['missing_module_paths'] == []
    assert result['coverage'] == report['coverage']
    assert result['raw_sha256'] == hashlib.sha256(data).hexdigest()
    for field in ('report_sha256', 'coverage_sha256', 'observed_paths_sha256', 'authored_paths_sha256'):
        assert len(result[field]) == 64
    assert result['canonical_bytes'] == len(data)


def test_partial_large_preserves_missing_paths_and_explicit_limitation():
    raw, report, data = large_fixture(('a.js',), 'partial')
    result = qualifier().summarize_large(raw, report, ['a.js', 'b.js'], data)
    assert result['observed_module_count'] == 1
    assert result['authored_module_count'] == 2
    assert result['missing_module_paths'] == ['b.js']
    assert result['coverage']['status'] == 'partial'
    assert result['limitations'] == report['limitations']
    assert 'incomplete' in result['qualification_limitation'].lower()


@pytest.mark.parametrize('mutation', [
    'false-complete', 'count', 'paths', 'node-count', 'edge-count', 'coverage',
    'unknown', 'unavailable', 'truncated', 'unknown-truncation', 'unknown-omissions-complete',
    'unexpected-path', 'raw-hash', 'raw-bytes', 'small-bytes', 'no-limitation',
    'runtime', 'projection', 'unknown-context-count',
])
def test_large_rejects_contradictions(mutation):
    raw, report, data = large_fixture()
    expected = ['a.js', 'b.js']
    if mutation == 'false-complete': expected += ['c.js']
    elif mutation == 'count': report['module_count'] += 1
    elif mutation == 'paths': report['module_paths'] = ['a.js']
    elif mutation == 'node-count': report['node_count'] += 1
    elif mutation == 'edge-count': report['edge_count'] += 1
    elif mutation == 'coverage': report['coverage']['status'] = 'partial'
    elif mutation in ('unknown', 'unavailable'):
        raw['normalized_result']['graph']['coverage']['status'] = mutation
        report['coverage']['status'] = mutation
    elif mutation in ('truncated', 'unknown-truncation', 'unknown-omissions-complete'):
        c = raw['normalized_result']['graph']['coverage']
        c['truncated' if mutation != 'unknown-omissions-complete' else 'omitted_count'] = (
            True if mutation == 'truncated' else None)
        report['coverage'] = dict(c)
    elif mutation == 'unexpected-path': expected = ['a.js']
    elif mutation == 'raw-hash': report['raw_sha256'] = '0' * 64
    elif mutation == 'raw-bytes': data = data.replace(b'a.js', b'z.js')
    elif mutation == 'small-bytes': data = json.dumps(raw).encode()
    elif mutation == 'no-limitation':
        raw['normalized_result']['graph']['coverage']['status'] = 'partial'
        report['coverage']['status'] = 'partial'
    elif mutation == 'runtime': report['runtime_verified'] = True
    elif mutation == 'projection': report['projection_limited'] = True
    elif mutation == 'unknown-context-count': report['unknown_evidence_contexts'] = 1
    if mutation not in ('raw-hash', 'raw-bytes', 'small-bytes'):
        data = json.dumps(raw).encode() + b' ' * (8 * 1024 * 1024)
        report['raw_sha256'] = hashlib.sha256(data).hexdigest()
    with pytest.raises(RuntimeError):
        qualifier().summarize_large(raw, report, expected, data)


def test_large_counts_unique_source_modules_before_report_projection():
    paths = [f'module-{n:03}.js' for n in range(40)]
    raw, report, data = large_fixture(paths + paths[:1])
    raw['normalized_result']['graph']['nodes'].append({
        'kind': 'javascript-module', 'observations': [{'properties': {
            'semantic_role': 'export-projection', 'path': 'not-a-source.js'}}]})
    report['node_count'] += 1
    data = json.dumps(raw).encode() + b' ' * (8 * 1024 * 1024)
    report['raw_sha256'] = hashlib.sha256(data).hexdigest()
    result = qualifier().summarize_large(raw, report, paths, data)
    assert result['observed_module_count'] == 40
    assert len(result['observed_module_paths']) == 40
    assert len(report['module_paths']) == 32


def test_positive_semantic_acceptance_binds_query_parents_counts_and_unknowns():
    q = qualifier()
    assert hasattr(q, 'validate_positive_semantics'), 'positive semantic acceptance missing'
    seed = {'kind': 'semantic-node', 'node_id': 'jsrg_node_' + 'a' * 64}
    query = {'query': {'seed': seed, 'direction': 'forward-influence'}}
    summary = {'total_seed_matches': 1, 'traversed_nodes': 3, 'traversed_relations': 2,
               'relevant_unknowns': 1}
    raw = {'operation': 'trace_javascript_semantics', 'normalized_result': {
        'seed': seed, 'direction': 'forward-influence', 'source_evidence_id': 'parent',
        'seed_node_ids': [seed['node_id']], 'nodes': [{}, {}, {}], 'relations': [{}, {}],
        'unknowns': [{}], 'summary': summary, 'coverage': {'status': 'partial'}}}
    data = json.dumps(raw).encode()
    report = {'operation': raw['operation'], 'parent_evidence_ids': ['parent'],
              'raw_sha256': hashlib.sha256(data).hexdigest(), 'runtime_verified': False,
              'result_summary': summary, 'coverage': {'status': 'partial'}}
    assert q.validate_positive_semantics(raw, report, 'parent', query, data)['summary'] == summary
    import copy
    for change in ('no-seed', 'no-edge', 'false-complete', 'wrong-parent', 'wrong-query', 'wrong-hash', 'bool-count'):
        bad, bad_report = copy.deepcopy(raw), copy.deepcopy(report)
        if change == 'no-seed': bad['normalized_result']['summary']['total_seed_matches'] = 0
        elif change == 'no-edge': bad['normalized_result']['summary']['traversed_relations'] = 0
        elif change == 'false-complete': bad['normalized_result']['coverage']['status'] = 'complete'
        elif change == 'wrong-parent': bad_report['parent_evidence_ids'] = ['different']
        elif change == 'wrong-query': bad['normalized_result']['direction'] = 'ownership'
        elif change == 'bool-count': bad['normalized_result']['summary']['total_seed_matches'] = True
        data = json.dumps(bad).encode()
        bad_report['raw_sha256'] = '0' * 64 if change == 'wrong-hash' else hashlib.sha256(data).hexdigest()
        with pytest.raises(RuntimeError):
            q.validate_positive_semantics(bad, bad_report, 'parent', query, data)


# Synthetic binding fixtures: no provider is started by these tests.
def workflow_fixture(kind):
    import copy
    parents = ['left-parent', 'right-parent'] if kind.startswith('compare-') else ['left-parent']
    operation = {'trace-feature': 'trace_application_feature',
                 'trace-semantics': 'trace_javascript_semantics',
                 'compare-versions': 'compare_application_versions',
                 'compare-export-shapes': 'compare_javascript_export_shapes',
                 'view': 'inspect_analysis_view'}[kind]
    query = {}
    n = {}
    if kind == 'trace-feature':
        query = {'seed': {'kind': 'module', 'value': 'search.js'}, 'direction': 'both'}
        seed = dict(query['seed'], match=None, case_sensitive=False)
        params = {'application_evidence_id': parents[0], 'native_evidence_ids': [],
                  'seed': seed, 'direction': 'both'}
        n = {'source_evidence_id': parents[0], 'seed': seed, 'direction': 'both'}
    elif kind == 'trace-semantics':
        query = {'query': {'seed': {'kind': 'semantic-node', 'node_id': 'node'},
                           'direction': 'forward-influence'}}
        params = {'application_evidence_id': parents[0],
                  'query': dict(query['query'], include_ambiguous_dynamic_edges=False, expected=None)}
        n = {'source_evidence_id': parents[0], **query['query']}
    elif kind.startswith('compare-'):
        params = {'left_evidence_id': parents[0], 'right_evidence_id': parents[1]}
        n = {side: {'evidence_id': parents[i]} for i, side in enumerate(('left', 'right'))}
        if kind == 'compare-versions':
            params.update(left_native_evidence_ids=[], right_native_evidence_ids=[])
        else:
            query = {f'{side}_{field}': value for side in ('left', 'right')
                     for field, value in [('module_path', 'search.js'), ('export_name', 'search')]}
            params.update(query)
            for side in ('left', 'right'):
                n[side].update(requested_module_path='search.js', requested_export_name='search')
    else:
        query = {'view': {'kind': 'page', 'collection': 'modules', 'offset': 0, 'limit': 2}}
        params = {'parent_evidence_id': parents[0], **query}
        n = {'parent_evidence_id': parents[0], **query}
    raw = {'evidence_id': 'synthetic-response', 'operation': operation,
           'parameters': copy.deepcopy(params), 'normalized_result': copy.deepcopy(n)}
    report = {'evidence_id': raw['evidence_id'], 'operation': operation, 'parent_evidence_ids': parents[:]}
    return raw, report, parents, query


KINDS = ['trace-feature', 'trace-semantics', 'compare-versions', 'compare-export-shapes', 'view']


def binding_validator():
    q = qualifier()
    assert hasattr(q, 'validate_workflow_binding'), 'workflow binding validator missing'
    return q.validate_workflow_binding


@pytest.mark.parametrize('kind', KINDS)
def test_workflow_binding_accepts_documented_defaults_without_mutation(kind):
    args = workflow_fixture(kind)
    before = json.dumps(args, sort_keys=True)
    binding_validator()(kind, *args)
    assert json.dumps(args, sort_keys=True) == before


@pytest.mark.parametrize('kind', KINDS)
@pytest.mark.parametrize('mutation', ['raw-parent', 'normalized-parent', 'report-id', 'raw-id',
                                     'report-operation', 'raw-operation', 'report-parent', 'extra-parameter'])
def test_workflow_binding_rejects_identity_and_parent_substitution(kind, mutation):
    raw, report, parents, query = workflow_fixture(kind)
    if mutation == 'raw-parent':
        field = 'left_evidence_id' if kind.startswith('compare-') else (
            'parent_evidence_id' if kind == 'view' else 'application_evidence_id')
        raw['parameters'][field] = 'wrong-parent'
    elif mutation == 'normalized-parent':
        if kind.startswith('compare-'): raw['normalized_result']['right']['evidence_id'] = 'wrong-parent'
        else: raw['normalized_result']['parent_evidence_id' if kind == 'view' else 'source_evidence_id'] = 'wrong-parent'
    elif mutation == 'report-id': report['evidence_id'] = 'wrong'
    elif mutation == 'raw-id': raw['evidence_id'] = 'wrong'
    elif mutation == 'report-operation': report['operation'] = 'wrong'
    elif mutation == 'raw-operation': raw['operation'] = 'wrong'
    elif mutation == 'report-parent': report['parent_evidence_ids'] = ['wrong']
    else: raw['parameters']['unadmitted'] = True
    with pytest.raises(RuntimeError):
        binding_validator()(kind, raw, report, parents, query)


@pytest.mark.parametrize('kind', ['trace-feature', 'trace-semantics', 'compare-export-shapes', 'view'])
@pytest.mark.parametrize('location', ['parameters', 'normalized_result'])
def test_workflow_binding_rejects_query_substitution(kind, location):
    raw, report, parents, query = workflow_fixture(kind)
    target = raw[location]
    if kind == 'trace-feature': target['seed']['value'] = 'wrong.js'
    elif kind == 'trace-semantics':
        (target['query'] if location == 'parameters' else target)['seed']['node_id'] = 'wrong'
    elif kind == 'view': target['view']['limit'] = 99
    elif location == 'parameters': target['right_export_name'] = 'wrong'
    else: target['right']['requested_export_name'] = 'wrong'
    with pytest.raises(RuntimeError):
        binding_validator()(kind, raw, report, parents, query)


def test_workflow_binding_preserves_explicit_seed_and_semantic_options():
    raw, report, parents, query = workflow_fixture('trace-feature')
    query['seed'].update(match='contains', case_sensitive=True)
    raw['parameters']['seed'].update(query['seed'])
    raw['normalized_result']['seed'].update(query['seed'])
    binding_validator()('trace-feature', raw, report, parents, query)
    raw['parameters']['seed']['case_sensitive'] = False
    with pytest.raises(RuntimeError):
        binding_validator()('trace-feature', raw, report, parents, query)
    raw, report, parents, query = workflow_fixture('trace-semantics')
    query['query'].update(include_ambiguous_dynamic_edges=True, expected={'kind': 'request'})
    raw['parameters']['query'].update(query['query'])
    binding_validator()('trace-semantics', raw, report, parents, query)
    raw['parameters']['query']['expected'] = None
    with pytest.raises(RuntimeError):
        binding_validator()('trace-semantics', raw, report, parents, query)
