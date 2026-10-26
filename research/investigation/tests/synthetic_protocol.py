"""Explicitly SYNTHETIC native protocol fixtures; never executes Ghidra or targets."""
from pathlib import Path
from investigation_contract import OPERATIONS, parameters
from investigation_graph import FLAGS
from bridge_common import file_pin, new_bytes, new_json, read_json, sha256


def procedure():
    return {'address': '0x140001000', 'name': 'synthetic_entry',
            'classification': {'external': False, 'thunk': False, 'thunk_target': None,
                               'provenance': 'ghidra-function-manager'},
            'body': {'available': True, 'provenance': 'ghidra-function-body-address-set',
                     'ranges': [{'start': '0x140001000', 'end': '0x140001000'}],
                     'total_bytes': 1, 'span_bytes': 1, 'non_contiguous': False, 'contains_entry': True},
            'signature': None, 'locals': []}


def normalized(item):
    op = item['operation']
    if op == 'overview':
        return {'document': 'synthetic', 'segment_count': 0, 'segments': [],
                'procedure_count': 1, 'string_count': 0}
    if op == 'search-procedures':
        return [{'address': '0x140001000', 'value': 'synthetic_entry'}]
    if op == 'xrefs':
        return ['0x140001000', 'ram:0x140001004']
    if op == 'read-bytes':
        return {'address': item['selector'], 'requested_bytes': item['length'],
                'returned_bytes': item['length'], 'bytes_hex': '90' * item['length'], 'complete': True}
    result = {'procedure': procedure(), 'limitations': [
        'SYNTHETIC only: indirect/computed targets unknown; no Ghidra execution.',
        'Ghidra provider inference is not runtime verification.']}
    if op == 'instructions':
        return {**result, 'instructions': ['0x140001000 RET']}
    kind = {key: False for key in FLAGS}
    kind.update({'available': True, 'type': 'UNCONDITIONAL_CALL', 'call': True, 'flow': True,
                 'provenance': 'ghidra-reference-manager', 'operand_index': 0})
    edge = {'source_address': '0x140001000', 'target_address': '0x140002000',
            'source_procedure': procedure(), 'target_procedure': None, 'kind': kind}
    return {**result, 'pseudocode': 'SYNTHETIC, not decompiled', 'assembly': [], 'comments': [],
            'callers': [], 'callees': [], 'incoming_references': [], 'outgoing_references': [edge],
            'unresolved_calls': [{'address': '0x140001000', 'reason': 'synthetic unknown target'}],
            'referenced_strings': [], 'referenced_names': [], 'basic_blocks': [],
            'native_api': None, 'native_value_flow': None}


def make_request(root, queries=None):
    root = Path(root)
    for name in ('targets', 'tools', 'evidence', 'ghidra', 'java'):
        (root / name).mkdir()
    paths = {'binary': root / 'tools/ghost-ree-native.exe', 'node': root / 'tools/node.exe',
             'rea': root / 'tools/dispatcher.js', 'target': root / 'targets/synthetic.exe'}
    for name, path in paths.items():
        path.write_bytes(('SYNTHETIC NONEXECUTABLE ' + name).encode())
    for name in ('ghidra/Ghidra/application.properties', 'ghidra/support/LaunchSupport.jar',
                 'ghidra/Ghidra/Framework/Utility/lib/Utility.jar', 'java/bin/java.exe',
                 'java/bin/javac.exe', 'java/release'):
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(('SYNTHETIC NONEXECUTABLE ' + name).encode())
    return {'schema_version': 1, **{k: file_pin(p) for k, p in paths.items()},
            'ghidra': str(root / 'ghidra'), 'java_home': str(root / 'java'),
            'allowed_root': str(root / 'targets'),
            'queries': queries or [{'operation': 'function', 'selector': 'synthetic_entry'},
                                   {'operation': 'xrefs', 'selector': '0x140001000'}],
            'limits': {'max_steps': 8, 'total_timeout_secs': 300,
                       'stdout_bytes': 8000000, 'stderr_bytes': 8000000},
            'output': str(root / 'evidence/session')}


class SyntheticCapture:
    """Writes invented, explicitly labelled protocol bytes; not an engine oracle."""
    def __init__(self, request, change=None):
        self.request, self.change, self.calls = request, change, []

    def __call__(self, args, output, timeout, limit):
        self.calls.append(args)
        output.mkdir()
        step = output.parent
        intent = read_json(step / 'intent.json')
        item = intent['query']
        native = step / 'native'
        native.mkdir()
        provider = {'id': 'rea-workflow', 'name': 'REA composed investigation workflow', 'version': '1'} \
            if item['operation'] == 'overview' else {'id': 'ghidra', 'name': 'Ghidra', 'version': '12.1.4'}
        result = normalized(item)
        raw = {'evidence_id': 'ev_' + 'a' * 64, 'subject': {
            'name': 'synthetic.exe', 'format': 'pe', 'architecture': 'x86_64',
            'local_path': self.request['target']['path'],
            'digest': {'sha256': self.request['target']['sha256'][7:]}},
            'predicate_type': 'rea.analysis', 'operation': OPERATIONS[item['operation']],
            'provider': provider, 'analysis_profile': {'provider': provider,
                'parameters': {'SYNTHETIC_PROTOCOL_FIXTURE': True}, 'digest': 'b' * 64},
            'parameters': parameters(item), 'normalized_result': result, 'raw_result': None,
            'confidence': 'derived' if item['operation'] == 'overview' else 'observed',
            'authority': 'shipped-artifact', 'environment': None, 'locations': [],
            'evidence_links': [], 'limitations': ['SYNTHETIC protocol fixture, no engine execution.']}
        report = {k: v for k, v in raw.items() if k not in ('subject', 'predicate_type', 'raw_result')}
        report.update(schema='ghost-ree-native-report-v1', artifact_sha256=raw['subject']['digest']['sha256'],
                      runtime_verified=False, reconstruction_authorized=False)
        if item['operation'] in ('function', 'instructions'):
            report['limitations'] = raw['limitations'] + result['limitations']
        if self.change:
            self.change(raw, report)
        new_json(native / 'analysis.stdout', raw)
        report['raw_sha256'] = file_pin(native / 'analysis.stdout')['sha256'][7:]
        new_json(native / 'report.json', report)
        for stage in ('node-version', 'rea-version', 'analysis'):
            if stage != 'analysis':
                new_bytes(native / (stage + '.stdout'), b'SYNTHETIC version\n')
            new_bytes(native / (stage + '.stderr'), b'')
            receipt = {'exit_code': 0, 'capture': 'file-streamed'}
            for stream in ('stdout', 'stderr'):
                data = (native / (stage + '.' + stream)).read_bytes()
                receipt[stream + '_bytes'] = len(data)
                receipt[stream + '_sha256'] = sha256(data)[7:]
            new_json(native / (stage + '.json'), receipt)
        new_json(native / 'manifest.json', {'state': 'complete', 'input_unchanged': True,
            'selected_tools_unchanged': True, 'query': item,
            'config': {'node': self.request['node']['path'], 'dispatcher': self.request['rea']['path']},
            'raw_sha256': report['raw_sha256'],
            'report_sha256': file_pin(native / 'report.json')['sha256'][7:]})
        new_json(output / 'intent.json', {'command': args, 'timeout_secs': timeout,
                                        'limit': limit, 'status': 'intent'})
        new_json(output / 'stdout.bin', report)
        new_bytes(output / 'stderr.bin', b'')
        terminal = {'command': args, 'valid': True, 'unknown_effect': False, 'timed_out': False,
                    'output_limit_exceeded': False, 'interrupted': False, 'parent_killed': False,
                    'pipes_complete': True, 'exit_code': 0, 'duration_secs': 0.000001}
        for stream in ('stdout', 'stderr'):
            data = (output / (stream + '.bin')).read_bytes()
            terminal[stream] = {'sha256': sha256(data), 'byte_len': len(data)}
        new_json(output / 'process.json', terminal)
        return {'stdout': b'IGNORED: files are authoritative'}
