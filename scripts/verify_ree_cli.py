"""Real CLI/workflow and >8 MiB evidence qualification; never a parity claim.

Only main() invokes the real CLI/provider. Acceptance helpers are side-effect free
and their synthetic unit tests are not live-provider qualification evidence.
"""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import time

from verify_ree import digest
from verify_ree_factory import require_build_provenance, tree
from ree_qualification_support import capture_run, qualification_output

ROOT = Path(__file__).resolve().parents[1]
LARGE_BYTES = 8 * 1024 * 1024


def json_hash(value):
    """Digest canonical JSON values; raw byte digests are recorded separately."""
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(',', ':'),
                                     ensure_ascii=False).encode('utf-8')).hexdigest()


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def summarize_large(raw, report, expectedpaths, raw_bytes):
    """Bind the full source-module inventory, not the bounded report projection."""
    require(isinstance(raw_bytes, bytes) and len(raw_bytes) > LARGE_BYTES,
            'real-provider evidence must exceed 8 MiB')
    require(json.loads(raw_bytes) == raw, 'raw bytes do not match decoded evidence')
    require(report['raw_sha256'] == hashlib.sha256(raw_bytes).hexdigest(), 'raw hash mismatch')
    graph = raw['normalized_result']['graph']
    observed = sorted({o['properties']['path'] for n in graph['nodes']
                       if n['kind'] == 'javascript-module' for o in n['observations']
                       if o['properties'].get('semantic_role') == 'source-module'})
    authored = sorted(set(expectedpaths))
    coverage = graph['coverage']
    require(coverage['status'] in ('complete', 'partial'), 'unknown or unavailable graph coverage')
    require(coverage['truncated'] is False, 'truncated or unknown truncation is not accepted')
    require(set(observed).issubset(authored) and observed, 'unexpected or empty source-module inventory')
    if coverage['status'] == 'complete':
        require(observed == authored and type(coverage['omitted_count']) is int
                and coverage['omitted_count'] == 0, 'false complete module coverage')
    else:
        require(report['limitations'] and all(isinstance(x, str) and x.strip()
                                             for x in report['limitations']),
                'partial coverage requires explicit limitations')
    require(report['runtime_verified'] is False, 'runtime verification is not qualified')
    require(report['evidence_id'] == raw['evidence_id'], 'evidence identity mismatch')
    contexts = raw['normalized_result']['semantic_graph']['evidence_contexts']
    require(report['unknown_evidence_contexts'] == sum(x['state'] in ('unknown', 'unavailable')
                                                     for x in contexts), 'unknown context count mismatch')
    require(report['projection_limited'] is (len(observed) > 32 or len(report['limitations']) > 64),
            'projection flag mismatch')
    require(report['module_count'] == len(observed), 'module count mismatch')
    require(report['module_paths'] == observed[:32], 'module path projection mismatch')
    require(report['node_count'] == len(graph['nodes']), 'node count mismatch')
    require(report['edge_count'] == len(graph['edges']), 'edge count mismatch')
    require(report['coverage'] == graph['coverage'], 'coverage mismatch')
    return {'authored_module_count': len(authored), 'observed_module_count': len(observed),
            'observed_module_paths': observed, 'authored_module_paths': authored,
            'missing_module_paths': sorted(set(authored) - set(observed)),
            'coverage': graph['coverage'], 'canonical_bytes': len(raw_bytes),
            'limitations': report['limitations'],
            'qualification_limitation': ('Incomplete provider graph: missing facts are not absence; '
                                         'only retained source-module paths are qualified.'
                                         if coverage['status'] == 'partial' else
                                         'Complete source-module inventory only; not runtime equivalence.'),
            'raw_sha256': report['raw_sha256'], 'report_sha256': json_hash(report),
            'coverage_sha256': json_hash(graph['coverage']),
            'observed_paths_sha256': json_hash(observed), 'authored_paths_sha256': json_hash(authored)}


def validate_positive_semantics(raw, report, parent_id, query, raw_bytes):
    require(json.loads(raw_bytes) == raw and report['raw_sha256'] == hashlib.sha256(raw_bytes).hexdigest(),
            'semantic raw binding mismatch')
    value = raw['normalized_result']
    summary = value['summary']
    require(raw['operation'] == report['operation'] == 'trace_javascript_semantics', 'semantic operation mismatch')
    require(report['runtime_verified'] is False and report['parent_evidence_ids'] == [parent_id]
            and value['source_evidence_id'] == parent_id, 'semantic parent mismatch')
    require(value['seed'] == query['query']['seed'] and value['direction'] == query['query']['direction'],
            'semantic admitted query mismatch')
    fields = ('total_seed_matches', 'traversed_nodes', 'traversed_relations', 'relevant_unknowns')
    require(all(type(summary[k]) is int and summary[k] >= 0 for k in fields), 'invalid semantic counts')
    require(summary['total_seed_matches'] > 0 and summary['traversed_nodes'] > 1
            and summary['traversed_relations'] > 0, 'positive semantic traversal not exercised')
    require(summary['total_seed_matches'] == len(value['seed_node_ids'])
            and query['query']['seed']['node_id'] in value['seed_node_ids']
            and summary['traversed_nodes'] == len(value['nodes'])
            and summary['traversed_relations'] == len(value['relations'])
            and summary['relevant_unknowns'] == len(value['unknowns']), 'semantic count binding mismatch')
    coverage = value['coverage']
    require(coverage['status'] in ('complete', 'partial') and
            (summary['relevant_unknowns'] == 0 or coverage['status'] == 'partial'), 'semantic unknowns promoted')
    require(report['coverage'] == coverage and report['result_summary'] == summary, 'semantic report mismatch')
    return {'summary': summary, 'coverage': coverage, 'raw_sha256': report['raw_sha256'], 'query': query}


def validate_workflow_binding(kind, raw, report, parent_ids, query):
    """Bind returned identities and full parameter echoes, not graph semantics.

    Defaults mirror the pinned provider and workflows.rs. Work on copies only:
    the retained raw evidence and admitted query must remain byte-identical.
    """
    import copy
    import math

    operations = {
        'trace-feature': 'trace_application_feature',
        'trace-semantics': 'trace_javascript_semantics',
        'compare-versions': 'compare_application_versions',
        'compare-export-shapes': 'compare_javascript_export_shapes',
        'view': 'inspect_analysis_view',
    }

    def equal(left, right):
        # JSON booleans must not alias numbers; exact numeric 1.0/1 echoes may.
        if isinstance(left, bool) or isinstance(right, bool):
            return type(left) is type(right) and left == right
        if isinstance(left, dict) and isinstance(right, dict):
            return left.keys() == right.keys() and all(equal(left[k], right[k]) for k in left)
        if isinstance(left, list) and isinstance(right, list):
            return len(left) == len(right) and all(equal(a, b) for a, b in zip(left, right))
        return left == right

    def semantic_seed(seed):
        seed = copy.deepcopy(seed)
        value = seed.get('value')
        if seed.get('kind') == 'literal' and type(value) in (int, float):
            number = float(value)
            require(math.isfinite(number), 'nonfinite semantic literal')
            require(type(value) is not int or int(number) == value,
                    'semantic integer loses JavaScript Number precision')
            seed['value'] = number
        return seed

    try:
        require(kind in operations, 'unknown workflow binding kind')
        require(len(parent_ids) == (2 if kind.startswith('compare-') else 1),
                'workflow parent count mismatch')
        operation = operations[kind]
        require(raw['operation'] == report['operation'] == operation, 'workflow operation mismatch')
        require(isinstance(raw['evidence_id'], str) and raw['evidence_id']
                and raw['evidence_id'] == report['evidence_id'], 'workflow evidence identity mismatch')
        require(report['parent_evidence_ids'] == parent_ids, 'workflow report parent mismatch')
        n = raw['normalized_result']
        parameters = copy.deepcopy(raw['parameters'])
        if kind == 'trace-feature':
            require(set(query) == {'seed', 'direction'}, 'unbound feature query field')
            seed = copy.deepcopy(query['seed'])
            seed.setdefault('match', None)
            seed.setdefault('case_sensitive', False)
            expected = {'application_evidence_id': parent_ids[0], 'native_evidence_ids': [],
                        'seed': seed, 'direction': query['direction']}
            require(n['source_evidence_id'] == parent_ids[0] and equal(n['seed'], seed)
                    and n['direction'] == query['direction'], 'workflow normalized feature mismatch')
        elif kind == 'trace-semantics':
            require(set(query) == {'query'}, 'unbound semantic query field')
            semantic = copy.deepcopy(query['query'])
            semantic.setdefault('include_ambiguous_dynamic_edges', False)
            semantic.setdefault('expected', None)
            semantic['seed'] = semantic_seed(semantic['seed'])
            parameters['query']['seed'] = semantic_seed(parameters['query']['seed'])
            expected = {'application_evidence_id': parent_ids[0], 'query': semantic}
            require(n['source_evidence_id'] == parent_ids[0]
                    and equal(semantic_seed(n['seed']), semantic['seed'])
                    and n['direction'] == semantic['direction'], 'workflow normalized semantic mismatch')
        elif kind.startswith('compare-'):
            expected = {'left_evidence_id': parent_ids[0], 'right_evidence_id': parent_ids[1]}
            for side, parent in zip(('left', 'right'), parent_ids):
                require(n[side]['evidence_id'] == parent, 'workflow normalized comparison parent mismatch')
            if kind == 'compare-versions':
                require(query == {}, 'unbound version query field')
                expected.update(left_native_evidence_ids=[], right_native_evidence_ids=[])
            else:
                fields = {f'{side}_{field}' for side in ('left', 'right')
                          for field in ('module_path', 'export_name')}
                require(set(query) == fields, 'unbound export query field')
                expected.update(copy.deepcopy(query))
                for side in ('left', 'right'):
                    for field in ('module_path', 'export_name'):
                        require(n[side]['requested_' + field] == query[side + '_' + field],
                                'workflow normalized export selector mismatch')
        else:
            require(set(query) == {'view'}, 'unbound view query field')
            expected = {'parent_evidence_id': parent_ids[0], 'view': copy.deepcopy(query['view'])}
            require(n['parent_evidence_id'] == parent_ids[0] and equal(n['view'], query['view']),
                    'workflow normalized view mismatch')
        require(equal(parameters, expected), 'workflow raw parameters mismatch')
    except (KeyError, TypeError, IndexError, AttributeError, ValueError, OverflowError) as error:
        raise RuntimeError('malformed workflow binding response') from error


def main():
    if sys.flags.optimize:
        raise RuntimeError('optimized Python is not accepted')
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('build-receipt', 'node', 'rea', 'output'):
        parser.add_argument('--' + key, required=True, type=Path)
    parser.add_argument('--large-modules', type=int, default=160)
    args = parser.parse_args()
    require(1 <= args.large_modules <= 512, 'large module count out of range')
    binary = ROOT / ('target/debug/ghost-cli.exe' if sys.platform == 'win32' else 'target/debug/ghost-cli')
    binding = require_build_provenance(ROOT, binary, args.build_receipt)
    node, rea = args.node.resolve(strict=True), args.rea.resolve(strict=True)
    output = qualification_output(ROOT, args.output)
    identity = {'script_sha256': digest(Path(__file__)), 'node_sha256': digest(node),
                'dispatcher_sha256': digest(rea), 'binary_sha256': digest(binary), 'build_receipt': binding}
    output.mkdir()
    (output / 'identity.json').write_text(json.dumps(identity, indent=2))
    records, targets = output / 'factory', output / 'targets'
    records.mkdir()
    targets.mkdir()
    rows = []

    def run(name, arguments, timeout=1260):
        command = [str(binary), *map(str, arguments)]
        started = time.monotonic()
        result = capture_run(command, output / (name + '.stdout'), output / (name + '.stderr'),
                             cwd=ROOT, timeout=timeout)
        rows.append({'name': name, 'command': command, 'seconds': round(time.monotonic() - started, 3),
                     'returncode': result.returncode, 'stdout_sha256': hashlib.sha256(result.stdout).hexdigest(),
                     'stderr_sha256': hashlib.sha256(result.stderr).hexdigest()})
        (output / 'progress.json').write_text(json.dumps(rows, indent=2))
        require(result.returncode == 0, name + ': failed; retained exact diagnostics')
        return json.loads(result.stdout)

    def inspect(name, target):
        before = tree(target)
        receipt = run(name, ['ree', 'inspect', '--repo', records, '--node', node, '--rea', rea,
                      '--allowed-root', targets, '--target', target, '--trusted-local', '--deadline-ms', '300000',
                      '--stdout-bytes', '67108864', '--heap-mb', '1024'])
        require(receipt['state'] == 'complete' and receipt['runtime_verified'] is False, 'inspection did not complete')
        require(tree(target) == before, 'fixture changed')
        require(run(name + '-restart', ['ree', 'verify', receipt['investigation_id'], '--repo', records], 120) == receipt,
                'restart receipt mismatch')
        for item in receipt['artifacts']:
            path = Path(receipt['evidence_dir']) / item['name']
            require(digest(path) == item['sha256'] and path.stat().st_size == item['bytes'], 'artifact mismatch')
        return receipt

    try:
        require(run('capabilities', ['--server', 'not-a-url', 'ree', 'capabilities'])['parity_qualified'] is False,
                'capability inventory improperly claims parity')
        left, right = targets / 'left', targets / 'right'
        shutil.copytree(ROOT / 'examples/ree/search-app', left)
        shutil.copytree(ROOT / 'examples/ree/search-app', right)
        (right / 'extra.js').write_text('export function addedFeature() { return {added:true}; }\n')
        l, r = inspect('left-inspect', left), inspect('right-inspect', right)
        parent_raw = json.loads((Path(l['evidence_dir']) / 'analysis.stdout').read_bytes())
        candidates = [n for n in parent_raw['normalized_result']['semantic_graph']['nodes']
                      if n['kind'] == 'parameter' and n.get('label') == 'query'
                      and n['identity']['module_path'] == 'search.js']
        require(len(candidates) == 1, 'positive parameter seed unavailable')
        semantic_query = {'query': {'seed': {'kind': 'semantic-node', 'node_id': candidates[0]['node_id']},
                                    'direction': 'forward-influence'}}
        workflows = [
            ('trace-feature', 'trace_application_feature', [l], {'seed': {'kind': 'module', 'value': 'search.js'}, 'direction': 'both'}),
            ('trace-semantics', 'trace_javascript_semantics', [l], semantic_query),
            ('compare-versions', 'compare_application_versions', [l, r], {}),
            ('compare-export-shapes', 'compare_javascript_export_shapes', [l, r],
             {'left_module_path': 'search.js', 'left_export_name': 'search', 'right_module_path': 'search.js', 'right_export_name': 'search'}),
            ('view', 'inspect_analysis_view', [l], {'view': {'kind': 'page', 'collection': 'modules', 'offset': 0, 'limit': 2}})]
        derived = []
        for kind, operation, parents, query in workflows:
            query_path = output / (kind + '-query.json')
            query_path.write_text(json.dumps(query))
            evidence_dir = output / (kind + '-evidence')
            report = run(kind, ['ree', 'workflow', kind, '--repo', records, '--investigation',
                               *[p['investigation_id'] for p in parents], '--query', query_path, '--output', evidence_dir,
                               '--node', node, '--rea', rea, '--trusted-local', '--deadline-ms', '300000',
                               '--stdout-bytes', '67108864', '--heap-mb', '1024'])
            data = (evidence_dir / 'analysis.stdout').read_bytes()
            raw = json.loads(data)
            manifest = json.loads((evidence_dir / 'manifest.json').read_bytes())
            validate_workflow_binding(kind, raw, report, [p['evidence_id'] for p in parents], query)
            require(manifest['state'] == 'complete' and raw['operation'] == operation, 'workflow outcome mismatch')
            require(report['runtime_verified'] is False and report['raw_sha256'] == hashlib.sha256(data).hexdigest(), 'workflow raw mismatch')
            require(report['parent_evidence_ids'] == [p['evidence_id'] for p in parents], 'workflow parents mismatch')
            require(report['coverage'] == raw['normalized_result']['coverage'] and
                    digest(evidence_dir / 'input.json') == manifest['input_sha256'], 'workflow input/coverage mismatch')
            if kind == 'trace-feature':
                require(report['result_summary']['matched_seeds'] > 0 and report['result_summary']['traced_edges'] > 0, 'feature trace empty')
            elif kind == 'trace-semantics':
                validate_positive_semantics(raw, report, l['evidence_id'], query, data)
            elif kind == 'compare-versions':
                require(report['result_summary']['added'] > 0, 'version fixture did not expose additions')
            elif kind == 'compare-export-shapes':
                require(raw['normalized_result']['left']['status'] == raw['normalized_result']['right']['status'] == 'selected',
                        'export selectors did not resolve')
            elif kind == 'view':
                require([v['path'] for v in raw['normalized_result']['items']] == ['main.js', 'search.js'], 'page fixture mismatch')
            derived.append({'workflow': kind, 'query': query, 'report': report, 'canonical_bytes': len(data)})
        large = targets / 'large'
        large.mkdir()
        (large / 'package.json').write_text('{"type":"module"}')
        names = []
        for i in range(args.large_modules):
            name = f'module-{i:03}.js'
            names.append(name)
            (large / name).write_text(f'export function operation{i}(input) {{ return {{kind:"operation-{i}", value:input.value, enabled:true}}; }}\n'
                                     f'export function validate{i}(input) {{ if (typeof input.value !== "string") throw new TypeError("value-{i}"); return input.value.trim(); }}\n')
        (large / 'main.js').write_text(''.join(f'import * as m{i} from "./{n}";\n' for i, n in enumerate(names)) + 'export const label="large-static-authored-fixture";\n')
        big = inspect('large-inspect', large)
        data = (Path(big['evidence_dir']) / 'analysis.stdout').read_bytes()
        large_summary = summarize_large(json.loads(data), big['report'], names + ['main.js'], data)
        require_build_provenance(ROOT, binary, args.build_receipt)
        require(digest(binary) == identity['binary_sha256'] and digest(Path(__file__)) == identity['script_sha256']
                and digest(node) == identity['node_sha256'] and digest(rea) == identity['dispatcher_sha256'], 'identity changed')
        result = {'status': 'passed', 'live_provider': True, 'identity': identity, 'runs': rows,
                  'workflows': derived, 'large': large_summary,
                  'scope': 'Positive static trace and selected workflows, complete retained >8MiB capture/readback; provider partial coverage and export unknowns retained. Not full pagination, semantic authentication, runtime equivalence or REA parity.'}
        (output / 'qualification.json').write_text(json.dumps(result, indent=2))
        print(json.dumps(result, indent=2))
    except Exception as error:
        (output / 'failure.json').write_text(json.dumps({'status': 'failed', 'error': str(error), 'runs': rows}, indent=2))
        raise


if __name__ == '__main__':
    main()
