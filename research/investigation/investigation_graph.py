"""Pure report validation/projection, not an independent Ghidra semantic oracle.

Only Function outgoing_references with available typed kinds become reference
edges. Xrefs are literal source coordinates, never callers. Provider confidence
and authority are copied verbatim, not promoted to runtime/equivalence evidence.
"""
import re
from investigation_contract import OPERATIONS, fields, integer, parameters
from bridge_common import canonical, require

FLAGS = ('flow', 'call', 'jump', 'data', 'read', 'write', 'indirect', 'computed',
         'conditional', 'terminal', 'primary', 'external')
COORDINATE = re.compile(r'(?:(?:[A-Za-z0-9._~\-]|%[0-9A-F]{2})+:)?0x[0-9a-f]+')
REPORT_FIELDS = {'schema', 'evidence_id', 'artifact_sha256', 'provider', 'analysis_profile',
                 'operation', 'confidence', 'authority', 'parameters', 'normalized_result',
                 'limitations', 'locations', 'evidence_links', 'environment', 'raw_sha256',
                 'runtime_verified', 'reconstruction_authorized'}


def text(value):
    require(type(value) is str and value, 'nonempty literal string required')


def strings(value):
    require(type(value) is list and all(type(v) is str for v in value), 'string list required')


def digest(value):
    require(type(value) is str and re.fullmatch('[0-9a-f]{64}', value), 'bare SHA256 required')


def boolean(value):
    require(type(value) is bool, 'exact boolean required')


def records(value, keys):
    require(type(value) is list, 'record list required')
    for item in value:
        require(type(item) is dict and set(keys) <= set(item), 'missing record fields')
        for key in keys:
            require(type(item[key]) is str, 'record string required')


def procedure(value, dossier=False):
    require(type(value) is dict, 'procedure required')
    for key in ('address', 'name'):
        text(value.get(key))
    c, b = value.get('classification'), value.get('body')
    require(type(c) is dict and type(b) is dict, 'procedure classification/body required')
    for key in ('external', 'thunk'):
        boolean(c.get(key))
    require(c.get('provenance') == 'ghidra-function-manager' and 'thunk_target' in c and
            (c['thunk_target'] is None or type(c['thunk_target']) is str), 'invalid classification')
    require(b.get('available') is True and b.get('provenance') ==
            'ghidra-function-body-address-set', 'body unavailable')
    records(b.get('ranges'), ('start', 'end'))
    integer(b.get('total_bytes'), 0, 2**64 - 1, 'total_bytes')
    require('span_bytes' in b, 'span_bytes missing')
    if b['span_bytes'] is not None:
        integer(b['span_bytes'], 0, 2**64 - 1, 'span_bytes')
    for key in ('non_contiguous', 'contains_entry'):
        boolean(b.get(key))
    if dossier:
        require('signature' in value and (value['signature'] is None or
                type(value['signature']) is str), 'invalid signature')
        records(value.get('locals'), ('description', 'provenance'))


def fact(value):
    require(type(value) is dict, 'native fact required')
    boolean(value.get('available'))
    if value['available'] is False:
        text(value.get('reason'))
    else:
        require(len(value) > 1, 'empty available fact')


def reference(value):
    require(type(value) is dict, 'reference required')
    for key in ('source_address', 'target_address'):
        text(value.get(key))
    for key in ('source_procedure', 'target_procedure'):
        require(key in value, 'reference procedure field missing')
        if value[key] is not None:
            procedure(value[key])
    kind = value.get('kind')
    fact(kind)
    if kind['available'] is True:
        require(kind.get('provenance') == 'ghidra-reference-manager', 'invalid reference provenance')
        text(kind.get('type'))
        integer(kind.get('operand_index'), -(2**63), 2**63 - 1, 'operand_index')
        for key in FLAGS:
            boolean(kind.get(key))


def normalized(value, item):
    op = item['operation']
    if op == 'xrefs':
        strings(value)
        for coordinate in value:
            require(COORDINATE.fullmatch(coordinate), 'invalid xref coordinate')
        return
    if op == 'search-procedures':
        records(value, ('address', 'value'))
        require(all(p['address'] and p['value'] for p in value), 'empty search identity')
        require(len({p['address'] for p in value}) == len(value), 'duplicate search address')
        return
    require(type(value) is dict, 'normalized object required')
    if op == 'overview':
        text(value.get('document'))
        for key in ('segment_count', 'procedure_count', 'string_count'):
            integer(value.get(key), 0, 9007199254740991, key)
        records(value.get('segments'), ('name', 'start', 'end'))
        require(value['segment_count'] == len(value['segments']), 'segment count mismatch')
        for segment in value['segments']:
            integer(segment.get('length'), 0, 2**64 - 1, 'segment length')
        return
    if op == 'read-bytes':
        fields(value, {'address', 'requested_bytes', 'returned_bytes', 'bytes_hex', 'complete'},
               'byte result')
        text(value['address'])
        require(COORDINATE.fullmatch(value['address']), 'invalid native byte coordinate')
        require(type(value['requested_bytes']) is int and
                value['requested_bytes'] == item['length'], 'byte request length mismatch')
        integer(value['returned_bytes'], 0, item['length'], 'returned_bytes')
        encoded = value['bytes_hex']
        require(type(encoded) is str and re.fullmatch('[0-9a-f]*', encoded) and
                len(encoded) == value['returned_bytes'] * 2, 'byte payload mismatch')
        boolean(value['complete'])
        require(value['complete'] == (value['returned_bytes'] == item['length']),
                'byte completeness mismatch')
        return
    strings(value.get('limitations'))
    procedure(value.get('procedure'), op == 'function')
    if op == 'instructions':
        strings(value.get('instructions'))
        return
    require(any('indirect' in s or 'computed' in s for s in value['limitations']) and
            any('provider' in s or 'Ghidra' in s or 'Hopper' in s for s in value['limitations']),
            'function uncertainty limitations missing')
    require(type(value.get('pseudocode')) is str, 'pseudocode string required')
    strings(value.get('assembly'))
    records(value.get('comments'), ('address', 'kind', 'text'))
    require(all(c['kind'] in ('comment', 'inline') for c in value['comments']), 'invalid comment kind')
    for key in ('callers', 'callees'):
        require(type(value.get(key)) is list, 'procedure list required')
        for p in value[key]:
            procedure(p)
    for key in ('incoming_references', 'outgoing_references'):
        require(type(value.get(key)) is list, 'reference list required')
        for edge in value[key]:
            reference(edge)
    if 'unresolved_calls' in value:
        records(value['unresolved_calls'], ('address', 'reason'))
    for key in ('referenced_strings', 'referenced_names'):
        records(value.get(key), ('address', 'value', 'source_address'))
    records(value.get('basic_blocks'), ('start', 'end'))
    for block in value['basic_blocks']:
        strings(block.get('successors'))
    for key in ('native_api', 'native_value_flow'):
        require(key in value, 'nullable native fact missing')
        if value[key] is not None:
            fact(value[key])


def validate_report(report, item, target_sha256):
    fields(report, REPORT_FIELDS, 'native report')
    require(report['schema'] == 'ghost-ree-native-report-v1', 'unsupported native report')
    digest(report['artifact_sha256'])
    digest(report['raw_sha256'])
    require(report['artifact_sha256'] == target_sha256, 'report target digest rebound')
    require(report['operation'] == OPERATIONS[item['operation']] and
            canonical(report['parameters']) == canonical(parameters(item)), 'report query rebound')
    require(report['runtime_verified'] is False and report['reconstruction_authorized'] is False,
            'native report claims unsupported authority')
    require(report['confidence'] == ('derived' if item['operation'] == 'overview' else 'observed')
            and report['authority'] == 'shipped-artifact', 'invalid native confidence/authority')
    require(type(report['evidence_id']) is str and
            re.fullmatch(r'ev_[0-9a-f]{64}', report['evidence_id']), 'invalid evidence id')
    provider = report['provider']
    expected = {'id': 'rea-workflow', 'name': 'REA composed investigation workflow', 'version': '1'} \
        if item['operation'] == 'overview' else {'id': 'ghidra', 'name': 'Ghidra', 'version': '12.1.4'}
    require(type(provider) is dict and all(provider.get(k) == v for k, v in expected.items()),
            'invalid native provider')
    profile = report['analysis_profile']
    require(type(profile) is dict and profile.get('provider') == provider and
            type(profile.get('parameters')) is dict, 'invalid analysis profile')
    digest(profile.get('digest'))
    strings(report['limitations'])
    require(type(report['locations']) is list, 'locations required')
    strings(report['evidence_links'])
    for link in report['evidence_links']:
        require(re.fullmatch(r'ev_[0-9a-f]{64}', link), 'invalid evidence link')
    require(report['environment'] is None or type(report['environment']) is dict,
            'invalid environment')
    normalized(report['normalized_result'], item)
    return report


def graph(observations):
    edges, xrefs, sources = [], [], []
    for step, report in observations:
        path = f'step-{step:03d}/native/report.json'
        base = {'step': step, 'report': path, 'evidence_id': report['evidence_id'],
                'artifact_sha256': report['artifact_sha256'], 'confidence': report['confidence'],
                'authority': report['authority']}
        sources.append({**base, 'operation': report['operation'], 'limitations': report['limitations']})
        if report['operation'] == 'analyze_function':
            for index, edge in enumerate(report['normalized_result']['outgoing_references']):
                if edge['kind']['available'] is True:
                    edges.append({**base, 'relation': 'observed-reference',
                                  'source_address': edge['source_address'],
                                  'target_address': edge['target_address'], 'kind': edge['kind'],
                                  'json_pointer': f'/normalized_result/outgoing_references/{index}'})
        elif report['operation'] == 'xrefs':
            for index, address in enumerate(report['normalized_result']):
                xrefs.append({**base, 'relation': 'xref-source', 'address': address,
                              'json_pointer': f'/normalized_result/{index}'})
    return {'schema_version': 1, 'sources': sources, 'reference_edges': edges, 'xref_sources': xrefs,
            'runtime_verified': False, 'reconstruction_authorized': False,
            'equivalence': 'not-assessed', 'limitations': [
                'Provider observations only; no authenticated semantic evidence IDs or profile digests.',
                'Not a complete call graph; indirect/computed targets and missing references remain unknown.',
                'Xref source coordinates are not function identities or caller claims.']}
