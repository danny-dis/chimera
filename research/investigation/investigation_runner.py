"""Bounded serial native CLI runner and strictly read-only journal replay.

The deadline includes admission and hashing; capture has bounded cleanup which
can outlast that deadline. Native stages each get one third of remaining time.
All retained native and outer stdout/stderr bytes count against aggregate limits.
Each gets one fourth of its remaining stream allowance (three native stages plus
outer capture); the outer capture conservatively uses the smaller stream cap.
Native runtime/cache files are subject to a post-capture retained-size admission,
not live disk quotas. Trusted local process supervision is not containment.
"""
from pathlib import Path
import time
from investigation_contract import (TOOL_SCOPE, check_inputs, command, fields,
                                    request, selected_tools)
from investigation_graph import graph
from investigation_resources import admit as admit_resources, verify as verify_resources
from investigation_store import assess, inventory, stream_sizes
from bridge_common import (BridgeError, canonical, capture, check_pin, file_pin,
                           new_json, read_json, require, safe_path)


def _result(journal):
    accepted = [(e['index'], e['report']) for e in journal['steps']
                if e['assessment']['state'] == 'accepted' and
                e['dispatch_error'] is None and e['input_error'] is None]
    complete = journal['stop'] == 'complete'
    return {'schema_version': 1, 'status': 'completed' if complete else 'unknown',
            'unknown_effect': any(e['assessment']['state'] != 'accepted' or
                                  e['dispatch_error'] is not None or e['input_error'] is not None
                                  for e in journal['steps']),
            'stop': journal['stop'], 'steps': [{k: v for k, v in e.items() if k != 'report'}
                                             for e in journal['steps']],
            'graph': graph(accepted), 'tool_integrity_scope': TOOL_SCOPE,
            'target_execution_authorized': False, 'trust_mode': 'trusted-local-not-sandboxed',
            'binary_identity_scope': 'executable-pin-not-Cargo-source-proof'}


def run(request_path, trusted_local=False, allow_engine_execution=False,
        allow_loopback_ipc=False, capture_fn=capture, *, resource_policy_path=None,
        resource_policy_sha256=None):
    started = time.monotonic()
    for consent in (trusted_local, allow_engine_execution, allow_loopback_ipc):
        require(type(consent) is bool and consent is True, 'three explicit execution consents required')
    resources = admit_resources(resource_policy_path, resource_policy_sha256,
                                injected_runner=capture_fn is not capture)
    request_path = safe_path(request_path, must_exist=True)
    request_pin = file_pin(request_path)
    value = request(read_json(request_path))
    pins = selected_tools(value)
    check_pin(request_pin)
    output = safe_path(value['output'])
    require(not request_path.is_relative_to(output), 'request overlaps output')
    try:
        output.mkdir(exist_ok=False)
    except OSError as error:
        raise BridgeError('session collision/reservation failed: ' + str(error)) from error
    new_json(output / 'request.json', value)
    new_json(output / 'session.json', {'schema_version': 1, 'request_source': request_pin,
                                      'request_pin': file_pin(output / 'request.json'),
                                      'selected_pins': pins, 'tool_integrity_scope': TOOL_SCOPE,
                                      'resource_admission': resources,
                                      'trusted_local': True, 'allow_engine_execution': True,
                                      'allow_loopback_ipc': True, 'target_execution_authorized': False})
    journal = {'schema_version': 1, 'steps': [], 'stop': 'complete', 'elapsed_secs': 0}
    used = {'stdout': 0, 'stderr': 0}
    deadline = started + value['limits']['total_timeout_secs']
    for index, item in enumerate(value['queries']):
        remaining = deadline - time.monotonic()
        caps = {name: (value['limits'][name + '_bytes'] - used[name]) // 4 for name in used}
        if remaining <= .003 or min(caps.values()) < 1:
            journal['stop'] = 'budget'
            break
        try:
            if resource_policy_path is not None:
                admit_resources(resource_policy_path, resource_policy_sha256)
            check_inputs(value, pins)
            check_pin(request_pin)
        except (BridgeError, OSError) as error:
            journal['stop'] = 'input-drift'
            journal['input_error'] = str(error)
            break
        remaining = deadline - time.monotonic()
        if remaining <= .003:
            journal['stop'] = 'budget'
            break
        step = output / f'step-{index:03d}'
        step.mkdir(exist_ok=False)
        ms = min(100000, int(remaining * 1000 / 3))
        args = command(value, item, step / 'native', ms, caps['stdout'], caps['stderr'])
        intent = {'schema_version': 1, 'step': index, 'query': item, 'command': args,
                  'timeout_secs': remaining, 'deadline_ms': ms, 'stdout_cap': caps['stdout'],
                  'stderr_cap': caps['stderr'], 'capture_limit': min(caps.values())}
        new_json(step / 'intent.json', intent)  # Durable before any native dispatch.
        dispatch_error = input_error = None
        try:
            capture_fn(args, step / 'capture', remaining, limit=intent['capture_limit'])
        except (Exception, KeyboardInterrupt) as error:
            dispatch_error = str(error) or type(error).__name__
        assessment, report = assess(step, value, index)
        try:
            check_inputs(value, pins)
            check_pin(request_pin)
        except (BridgeError, OSError) as error:
            input_error = str(error)
        snapshot = inventory(step)
        sizes = stream_sizes(snapshot)
        used = {name: used[name] + sizes[name] for name in used}
        entry = {'index': index, 'assessment': assessment, 'dispatch_error': dispatch_error,
                 'input_error': input_error, 'snapshot': snapshot, 'report': report}
        journal['steps'].append(entry)
        if any(used[name] > value['limits'][name + '_bytes'] for name in used):
            journal['stop'] = 'budget'
        elif time.monotonic() > deadline:
            journal['stop'] = 'budget'
        elif dispatch_error is not None or input_error is not None or report is None:
            journal['stop'] = 'step-unknown'
        if journal['stop'] != 'complete':
            break
    journal['elapsed_secs'] = time.monotonic() - started
    result = _result(journal)
    new_json(output / 'journal.json', journal)
    new_json(output / 'result.json', result)
    new_json(output / 'seal.json', {'schema_version': 1, 'snapshot': inventory(output)})
    if result['status'] == 'completed':
        require(canonical(replay(output)) == canonical(result), 'final replay mismatch')
    return result


def replay(directory):
    """No capture calls, repair, writes or resumes, even without a terminal seal."""
    directory = safe_path(directory, must_exist=True)
    require(directory.is_dir(), 'session directory required')
    session = read_json(directory / 'session.json')
    fields(session, {'schema_version', 'request_source', 'request_pin', 'selected_pins',
                     'resource_admission',
                     'tool_integrity_scope', 'trusted_local', 'allow_engine_execution',
                     'allow_loopback_ipc', 'target_execution_authorized'}, 'session')
    require(type(session['schema_version']) is int and session['schema_version'] == 1 and
            session['tool_integrity_scope'] == TOOL_SCOPE, 'invalid session schema/scope')
    for key in ('trusted_local', 'allow_engine_execution', 'allow_loopback_ipc'):
        require(session[key] is True, 'session consent missing')
    require(session['target_execution_authorized'] is False, 'target execution forbidden')
    verify_resources(session['resource_admission'])
    require(session['request_pin']['path'] == str(directory / 'request.json'), 'request location rebound')
    check_pin(session['request_source'])
    check_pin(session['request_pin'])
    value = request(read_json(directory / 'request.json'))
    require(safe_path(value['output']) == directory, 'session directory rebound')
    check_inputs(value, session['selected_pins'])
    if not (directory / 'seal.json').exists():
        # Absence is unresolved, never an invitation to resume/spawn.
        inventory(directory)
        return {'schema_version': 1, 'status': 'unknown', 'unknown_effect': True,
                'stop': 'missing-terminal-seal', 'graph': graph([])}
    seal = read_json(directory / 'seal.json')
    fields(seal, {'schema_version', 'snapshot'}, 'seal')
    require(type(seal['schema_version']) is int and seal['schema_version'] == 1, 'invalid seal schema')
    require(canonical(inventory(directory, exclude=('seal.json',))) == canonical(seal['snapshot']),
            'session bytes/set drift (missing, changed or added artifact)')
    journal = read_json(directory / 'journal.json')
    require(type(journal) is dict and set(journal) in (
        {'schema_version', 'steps', 'stop', 'elapsed_secs'},
        {'schema_version', 'steps', 'stop', 'elapsed_secs', 'input_error'}), 'invalid journal fields')
    require(type(journal['schema_version']) is int and journal['schema_version'] == 1 and
            type(journal['steps']) is list and len(journal['steps']) <= len(value['queries']),
            'invalid journal schema/step budget')
    require(journal['stop'] in ('complete', 'budget', 'input-drift', 'step-unknown'), 'invalid stop')
    elapsed = journal['elapsed_secs']
    require(type(elapsed) in (int, float) and elapsed >= 0, 'invalid elapsed time')
    used, durations = {'stdout': 0, 'stderr': 0}, 0
    for index, entry in enumerate(journal['steps']):
        fields(entry, {'index', 'assessment', 'dispatch_error', 'input_error', 'snapshot', 'report'},
               'journal entry')
        require(type(entry['index']) is int and entry['index'] == index, 'step sequence rebound')
        for key in ('dispatch_error', 'input_error'):
            require(entry[key] is None or type(entry[key]) is str, 'invalid error metadata')
        step = directory / f'step-{index:03d}'
        require(canonical(inventory(step)) == canonical(entry['snapshot']), 'step bytes/set drift')
        intent = read_json(step / 'intent.json')
        caps = {name: (value['limits'][name + '_bytes'] - used[name]) // 4 for name in used}
        require(all(intent.get(name + '_cap') == cap for name, cap in caps.items()),
                'step stream budget rebound')
        require(intent['deadline_ms'] <= int(intent['timeout_secs'] * 1000 / 3),
                'native stage deadline amplification')
        assessment, report = assess(step, value, index)
        require(canonical(assessment) == canonical(entry['assessment']) and
                canonical(report) == canonical(entry['report']), 'step assessment/report drift')
        require(index == len(journal['steps']) - 1 or (report is not None and
                entry['dispatch_error'] is None and entry['input_error'] is None),
                'dispatch continued after uncertain step')
        sizes = stream_sizes(entry['snapshot'])
        used = {name: used[name] + sizes[name] for name in used}
        process = step / 'capture/process.json'
        if process.exists():
            duration = read_json(process).get('duration_secs')
            if type(duration) in (int, float) and duration >= 0:
                durations += duration
    if journal['stop'] == 'complete':
        require(len(journal['steps']) == len(value['queries']) and
                all(e['assessment']['state'] == 'accepted' and e['dispatch_error'] is None and
                    e['input_error'] is None for e in journal['steps']), 'false completion')
        require(elapsed <= value['limits']['total_timeout_secs'] and durations <= elapsed and
                all(used[n] <= value['limits'][n + '_bytes'] for n in used), 'aggregate budget exceeded')
    expected = _result(journal)
    require(canonical(read_json(directory / 'result.json')) == canonical(expected),
            'result/graph rederivation mismatch')
    return expected
