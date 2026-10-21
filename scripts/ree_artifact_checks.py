"""Independent, fixture-specific inventory and managed method acceptance checks."""
import hashlib
from pathlib import Path
import zipfile
from ree_fixture_metadata import read_fixture_methods


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def validate_inventory_fixture(raw, target):
    target = Path(target)
    n = raw['normalized_result']
    expected_hash = hashlib.sha256(target.read_bytes()).hexdigest()
    require(raw['parameters'] == {'integrity_policy': 'fail'}, 'inventory integrity policy changed')
    require(n['subject']['root_sha256'] == expected_hash and n['contradictions'] == [], 'inventory identity/contradiction')
    require(len(n['substeps']) == 1, 'unexpected inventory substep count')
    step = n['substeps'][0]
    nested = step['evidence']
    require(step['operation'] == nested['operation'] == 'inventory_artifact' and step['status'] == 'completed', 'wrong inventory substep')
    require(step['evidence_id'] == nested['evidence_id'] and nested['evidence_id'] in raw['evidence_links'], 'nested evidence binding changed')
    require(Path(nested['subject']['local_path']).samefile(target) and nested['subject']['digest']['sha256'] == expected_hash,
            'nested subject changed')
    inv = nested['normalized_result']
    root = inv['manifest']
    require(inv['integrity_contradictions'] == [], 'nested integrity contradiction')
    for field in ('manifest_id', 'root_artifact_id', 'root_sha256', 'root_format'):
        require(root[field] == n['subject'][field], 'nested inventory root changed')
    package = zipfile.is_zipfile(target)
    require(root['root_format'] == ('zip' if package else 'pe'), 'authored root format changed')
    expected = {'.': expected_hash}
    if package:
        with zipfile.ZipFile(target) as archive:
            names = archive.namelist()
            require(set(names) == {'native/NativeFixture.exe', 'managed/ManagedFixture.dll', 'README.txt'}
                    and len(names) == 3, 'unexpected authored package entries')
            expected.update({name: hashlib.sha256(archive.read(name)).hexdigest() for name in names})
    occurrences = inv['occurrences']
    require(len(occurrences) == len(expected) and {o['logical_path'] for o in occurrences} == set(expected),
            'missing or extra inventory occurrences')
    root_occurrence = next(o for o in occurrences if o['logical_path'] == '.')
    require(root_occurrence['parent_occurrence_id'] is None and root_occurrence['artifact_id'] == root['root_artifact_id'],
            'invalid inventory root occurrence')
    node_ids = [v['artifact_id'] for v in inv['nodes']]
    require(len(node_ids) == len(set(node_ids)) == len(expected), 'missing/extra/duplicate inventory nodes')
    occurrence_ids = [o['occurrence_id'] for o in occurrences]
    require(len(occurrence_ids) == len(set(occurrence_ids)), 'duplicate occurrence identity')
    children = []
    for occurrence in occurrences:
        nodes = [v for v in inv['nodes'] if v['artifact_id'] == occurrence['artifact_id']]
        require(len(nodes) == 1 and nodes[0]['sha256'] == expected[occurrence['logical_path']], 'inventory payload changed')
        if occurrence['logical_path'] != '.':
            require(occurrence['parent_occurrence_id'] == root_occurrence['occurrence_id'], 'incorrect package parent')
            children.append(occurrence['occurrence_id'])
    edges = inv['edges']
    require(len(edges) == len(children) and {e['occurrence_id'] for e in edges} == set(children), 'missing/extra inventory edges')
    require(all(e['relation'] == 'contains' and e['parent_artifact_id'] == root['root_artifact_id'] for e in edges),
            'incorrect inventory containment')
    for field, count in (('nodes', 'node_count'), ('occurrences', 'occurrence_count'), ('edges', 'edge_count')):
        require(type(root[count]) is int and root[count] == len(inv[field]), 'manifest count changed')
    require(n['coverage']['status'] == 'complete-within-substeps' and n['coverage']['substeps_completed'] == 1,
            'authored inventory incomplete')
    for field in ('observations', 'hypotheses', 'unexplored_branches', 'next_probes'):
        require(n['coverage'][field + '_omitted'] == 0 and n['coverage'][field + '_retained'] == len(n[field]),
                'authored inventory omissions/count mismatch')
    arrays = {k: inv[k] for k in ('nodes', 'occurrences', 'edges')}
    arrays.update({k: n[k] for k in ('observations', 'hypotheses', 'unexplored_branches', 'next_probes')})
    return arrays, {'package_paths': sorted(expected), 'root_format': root['root_format'],
                    'inventory_scope': 'exact authored entries and containment, not semantic completeness'}


def validate_fixture_members(n, contents):
    parsed = read_fixture_methods(contents)
    require(len(parsed) == len(n['methods']), 'method inventory count changed')
    require(len({m['token'] for m in n['methods']}) == len(n['methods']), 'duplicate method tokens')
    for method in n['methods']:
        require(method['token'] in parsed, 'unknown method token')
        original = parsed[method['token']]
        require(method['name'] == original['name'] and method['declaring_type'] == original['declaring_type']
                and method['rva'] == original['rva'], 'method identity/owner/RVA changed')
        require(n['module']['mvid'].lower() == original['mvid']
                and n['identity_scope']['requires_mvid'].lower() == original['mvid'], 'method MVID changed')
        if original['rva']:
            body = method['body']
            require(body['status'] == 'present', 'method body missing')
            for field in ('file_offset', 'header_format', 'il_size', 'il_sha256'):
                require(type(body[field]) is type(original[field]) and body[field] == original[field],
                        'method body header/range/bytes changed: ' + field)
    for name in ('Clamp', 'Describe'):
        selected = [m for m in parsed.values() if m['name'] == name and m['declaring_type'] == 'GhostReeFixture.Calculator']
        require(len(selected) == 1 and selected[0].get('il_size', 0) > 0, 'authored method identity/CIL missing')
    return {'method_names': sorted(m['name'] for m in parsed.values()), 'cil_methods_checked': 2,
            'identity_scope': 'independent TypeDef/MethodDef/MVID and method-header bytes'}
