"""Read-only evidence checks and bounded whole-session byte inventories.

Local create-only journals detect accidental drift, not a hostile writer who
rewrites the entire journal and its seal. Failed/incomplete captures stay unknown.
"""
from pathlib import Path
from investigation_contract import command, fields, integer, parameters, OPERATIONS
from investigation_graph import validate_report
from bridge_common import (BridgeError, canonical, file_pin, read_bytes, read_json,
                           require, safe_path, sha256)

MAX_FILES = 512
MAX_RETAINED = 64 * 1024 * 1024


def inventory(directory, exclude=()):
    directory = safe_path(directory, must_exist=True)
    require(directory.is_dir(), 'evidence directory required')
    files, dirs, pending, total = [], [], [directory], 0
    while pending:
        parent = pending.pop()
        for child in sorted(parent.iterdir()):
            require(len(files) + len(dirs) < MAX_FILES, 'evidence entry count limit')
            child = safe_path(child, must_exist=True)
            relative = child.relative_to(directory).as_posix()
            if relative in exclude:
                continue
            if child.is_dir():
                dirs.append(relative)
                pending.append(child)
            else:
                pin = file_pin(child)
                require(pin['byte_len'] <= 24 * 1024 * 1024, 'evidence file size limit')
                total += pin['byte_len']
                require(total <= MAX_RETAINED, 'retained evidence size limit')
                files.append(pin)
    return {'files': sorted(files, key=lambda p: p['path']), 'directories': sorted(dirs)}


def stream_sizes(snapshot):
    result = {'stdout': 0, 'stderr': 0}
    for pin in snapshot['files']:
        name = Path(pin['path']).name
        for stream in result:
            if name == stream + '.bin' or name.endswith('.' + stream):
                result[stream] += pin['byte_len']
    return result


def verify_capture(step, intent):
    output = step / 'capture'
    captured_intent, terminal = read_json(output / 'intent.json'), read_json(output / 'process.json')
    require(captured_intent == {'command': intent['command'], 'timeout_secs': intent['timeout_secs'],
                                'limit': intent['capture_limit'], 'status': 'intent'},
            'capture intent rebound')
    require(terminal.get('command') == intent['command'], 'capture terminal command rebound')
    for key, expected in {'valid': True, 'unknown_effect': False, 'timed_out': False,
                          'output_limit_exceeded': False, 'interrupted': False,
                          'parent_killed': False, 'pipes_complete': True}.items():
        require(terminal.get(key) is expected, 'capture uncertain: ' + key)
    require(type(terminal.get('exit_code')) is int and terminal['exit_code'] == 0,
            'native process exit not successful')
    duration = terminal.get('duration_secs')
    require(type(duration) in (int, float) and 0 <= duration <= intent['timeout_secs'],
            'capture exceeded aggregate deadline')
    for name in ('stdout', 'stderr'):
        raw = read_bytes(output / (name + '.bin'), intent['capture_limit'])
        require(terminal.get(name) == {'sha256': sha256(raw), 'byte_len': len(raw)},
                'capture stream receipt mismatch')
    return terminal


def step_report(step, value, index):
    """Validate persisted bytes only; never dispatch or modify an artifact."""
    intent = read_json(step / 'intent.json')
    fields(intent, {'schema_version', 'step', 'query', 'command', 'timeout_secs', 'deadline_ms',
                    'stdout_cap', 'stderr_cap', 'capture_limit'}, 'step intent')
    integer(intent['schema_version'], 1, 1, 'step schema')
    integer(intent['step'], index, index, 'step number')
    require(canonical(intent['query']) == canonical(value['queries'][index]), 'step query rebound')
    integer(intent['deadline_ms'], 1, 100000, 'native deadline')
    for name in ('stdout_cap', 'stderr_cap', 'capture_limit'):
        integer(intent[name], 1, 24 * 1024 * 1024, name)
    require(type(intent['timeout_secs']) in (float, int) and
            0 < intent['timeout_secs'] <= value['limits']['total_timeout_secs'], 'invalid step timeout')
    require(intent['capture_limit'] == min(intent['stdout_cap'], intent['stderr_cap']),
            'capture cap differs from conservative per-stream bound')
    expected = command(value, value['queries'][index], step / 'native', intent['deadline_ms'],
                       intent['stdout_cap'], intent['stderr_cap'])
    require(intent['command'] == expected, 'native argv rebound')
    verify_capture(step, intent)
    native = step / 'native'
    manifest = read_json(native / 'manifest.json')
    require(manifest.get('state') == 'complete' and manifest.get('input_unchanged') is True
            and manifest.get('selected_tools_unchanged') is True, 'native manifest incomplete')
    require(canonical(manifest.get('query')) == canonical(value['queries'][index]),
            'native manifest query rebound')
    config = manifest.get('config')
    require(type(config) is dict and config.get('node') == value['node']['path'] and
            config.get('dispatcher') == value['rea']['path'], 'native manifest tool rebound')
    report_bytes = read_bytes(native / 'report.json')
    report = validate_report(read_json(native / 'report.json'), value['queries'][index],
                             value['target']['sha256'][7:])
    require(manifest.get('report_sha256') == sha256(report_bytes)[7:] and
            manifest.get('raw_sha256') == report['raw_sha256'], 'native manifest hash mismatch')
    for name in ('node-version', 'rea-version', 'analysis'):
        receipt = read_json(native / (name + '.json'))
        require(type(receipt.get('exit_code')) is int and receipt['exit_code'] == 0 and
                receipt.get('capture') == 'file-streamed', 'native stage incomplete')
        for stream in ('stdout', 'stderr'):
            raw = read_bytes(native / (name + '.' + stream), intent[stream + '_cap'])
            require(type(receipt.get(stream + '_bytes')) is int and
                    receipt[stream + '_bytes'] == len(raw) and
                    receipt.get(stream + '_sha256') == sha256(raw)[7:], 'native stage stream mismatch')
    raw_bytes = read_bytes(native / 'analysis.stdout')
    require(sha256(raw_bytes)[7:] == report['raw_sha256'], 'native raw digest mismatch')
    raw = read_json(native / 'analysis.stdout')
    require(type(raw) is dict and raw.get('predicate_type') == 'rea.analysis', 'invalid raw envelope')
    for key in ('operation', 'parameters', 'evidence_id', 'provider', 'analysis_profile',
                'normalized_result', 'confidence', 'authority', 'locations', 'evidence_links', 'environment'):
        require(key in raw and canonical(raw[key]) == canonical(report[key]), 'raw/report rebound: ' + key)
    require(raw['operation'] == OPERATIONS[value['queries'][index]['operation']] and
            canonical(raw['parameters']) == canonical(parameters(value['queries'][index])),
            'raw query rebound')
    subject = raw.get('subject')
    require(type(subject) is dict and type(subject.get('digest')) is dict and
            subject['digest'].get('sha256') == report['artifact_sha256'], 'raw target rebound')
    require(safe_path(subject.get('local_path'), must_exist=True).samefile(value['target']['path']),
            'raw subject path rebound')
    limitations = raw.get('limitations')
    require(type(limitations) is list, 'raw limitations missing')
    if value['queries'][index]['operation'] in ('function', 'instructions'):
        limitations = limitations + report['normalized_result']['limitations']
    require(canonical(limitations) == canonical(report['limitations']), 'limitations rebound')
    require(canonical(read_json(step / 'capture/stdout.bin')) == canonical(report),
            'outer stdout/report mismatch')
    return report


def assess(step, value, index):
    try:
        report = step_report(step, value, index)
        return {'state': 'accepted', 'reason': None}, report
    except (BridgeError, OSError, KeyError, TypeError, ValueError) as error:
        return {'state': 'unknown', 'reason': str(error)}, None
