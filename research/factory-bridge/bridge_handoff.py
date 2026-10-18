"""One-use, opt-in engineering handoff. No adoption, merge, push or deployment."""
from pathlib import Path
import uuid
import re

from bridge_factory_receipt import factory_repo_state, verify_factory_receipt
from bridge_common import (BridgeError, canonical, capture, check_pin, file_pin, new_json,
                           parse_json, read_bytes, read_json, require, safe_path, sha256)
from bridge_findings import verify_collected_finding


def handoff_template(root, collection, spec, factory_pin, repo, worker_pin,
                     worker_args, test_command, worker_files, allowed_paths,
                     output, worker_timeout_secs=30):
    root, collection = safe_path(root, must_exist=True), safe_path(collection, must_exist=True)
    spec, repo = safe_path(spec, must_exist=True), safe_path(repo, must_exist=True)
    output = safe_path(output)
    require(not any(output.is_relative_to(p) for p in (repo, root / 'store', collection)),
            'approval output must be outside target repo/store/collection')
    require(not repo.is_relative_to(root) and not root.is_relative_to(repo)
            and not repo.is_relative_to(collection) and not collection.is_relative_to(repo),
            'overlapping repository/evidence paths')
    require(not spec.is_relative_to(repo) and not spec.is_relative_to(root / 'store')
            and not spec.is_relative_to(collection), 'spec must be operator-authored outside repo/store/collection')
    require(type(allowed_paths) is list and allowed_paths, 'allowed candidate paths required')
    seen = []
    for value in allowed_paths:
        require(type(value) is str and re.fullmatch(r'[A-Za-z0-9_./-]+', value),
                'invalid candidate path')
        parts = value.split('/')
        require(all(p and p not in ('.', '..') and not p.endswith('.') for p in parts)
                and not any(p.lower() in ('.git', '.ghost') for p in parts), 'unsafe candidate path')
        current = value.lower()
        require(not any(current == prior or current.startswith(prior + '/')
                        or prior.startswith(current + '/') for prior in seen), 'overlapping allowed paths')
        seen.append(current)
        safe_path(repo / value)
    require(type(worker_args) is list and all(type(v) is str and v and '\0' not in v for v in worker_args),
            'literal worker arguments required')
    require(type(test_command) is str and test_command.strip() and '\0' not in test_command,
            'nonblank literal test command required')
    require(type(worker_timeout_secs) is int and 1 <= worker_timeout_secs <= 3600, 'invalid worker timeout')
    require(type(worker_files) is list, 'worker files must be a list')
    for value in worker_files:
        path = safe_path(value, must_exist=True)
        require(not any(path.is_relative_to(p) for p in (root, collection, repo)),
                'private/target worker file forbidden')
    for value in worker_args + [test_command]:
        text = value.replace('\\', '/').lower()
        require(not any(str(p).replace('\\', '/').lower() in text for p in (root, collection)),
                'private research/evidence path disclosure forbidden')
    verify_collected_finding(root, collection)
    check_pin(factory_pin)
    check_pin(worker_pin)
    repo_state = factory_repo_state(repo, allow_runs=True)
    approval = {'schema_version': 1, 'bridge_root': str(root),
                'purpose': 'engineering_exercise', 'approved': False, 'operator': None,
                'disclosure_approved': False, 'operator_authored_task': False,
                'engineering_exercise_acknowledged': False,
                'production_adoption_allowed': False, 'collection': str(collection),
                'finding': file_pin(collection / 'finding.json'),
                'report': file_pin(collection / 'report.json'),
                'spec': file_pin(spec), 'checks': file_pin(str(spec) + '.checks.json'),
                'factory': factory_pin, 'worker': worker_pin,
                'repo': repo_state, 'worker_args': worker_args,
                'test_command': test_command, 'worker_files': [file_pin(p) for p in worker_files],
                'allowed_paths': allowed_paths, 'worker_timeout_secs': worker_timeout_secs}
    new_json(output, approval)
    return approval


def execute_handoff(root, approval_path, approval_digest, allow_trusted_local=False):
    root = safe_path(root, must_exist=True)
    attempts = safe_path(root / 'handoffs')
    attempts.mkdir(exist_ok=True)
    operation = attempts / str(uuid.uuid4())
    operation.mkdir()
    receipt = {'schema_version': 1, 'passed': False, 'unknown_effect': False,
               'production_adoption_allowed': False, 'purpose': 'engineering_exercise',
               'receipt_path': str(operation / 'receipt.json'), 'error': None}
    try:
        require(allow_trusted_local is True, 'trusted-local invocation consent required')
        require(type(approval_digest) is str and re.fullmatch(r'sha256:[0-9a-f]{64}', approval_digest),
                'invalid literal approval digest')
        raw = read_bytes(approval_path)
        require(sha256(raw) == approval_digest, 'approval bytes changed')
        approval = parse_json(raw)
        validate_handoff(root, approval, operation / 'preflight.json')
        approval_pin = file_pin(approval_path)
        require(approval_pin['sha256'] == approval_digest, 'approval changed during read')
        repo = Path(approval['repo']['path'])
        runs = safe_path(repo / '.ghost' / 'runs')
        before = {p.name: file_pin(p) for p in runs.glob('*') if p.is_file()} if runs.exists() else {}
        dispatch = safe_path(root / 'dispatch')
        dispatch.mkdir(exist_ok=True)
        new_json(dispatch / ('handoff-' + approval_digest[7:] + '.json'),
                 {'schema_version': 1, 'approval': approval_pin, 'receipt_path': receipt['receipt_path'],
                  'status': 'dispatch_intent', 'retry_allowed': False})
        receipt['unknown_effect'] = True  # Set before spawn; never an optimistic partial pass.
        command = [approval['factory']['path'], 'run', '--runtime', 'custom:research-handoff',
                   '--allow-trusted-local', '--spec', approval['spec']['path'], '--repo', str(repo),
                   '--worker-program', approval['worker']['path']]
        command += ['--worker-arg=' + value for value in approval['worker_args']]
        command += ['--test-cmd', approval['test_command'], '--worker-timeout-secs',
                    str(approval['worker_timeout_secs'])]
        receipt['command'] = command
        result = capture(command, operation / 'process', approval['worker_timeout_secs'] * 4 + 120)
        receipt['process'] = {k: v for k, v in result.items() if k not in ('stdout', 'stderr')}
        receipt['streams'] = [file_pin(operation / 'process' / (name + '.bin'))
                              for name in ('stdout', 'stderr')]
        require(result['exit_code'] == 0 and result['unknown_effect'] is False
                and result['timed_out'] is False, 'Factory process failed or has unknown effects')
        verified = verify_factory_receipt(approval, before)
        validate_handoff(root, approval, operation / 'postflight.json')
        check_pin(approval_pin)
        # Reparse current runlog/acceptance and git tree after all other final checks.
        final = verify_factory_receipt(approval, before)
        require(canonical(final) == canonical(verified), 'Factory evidence changed during final verification')
        validate_handoff(root, approval, operation / 'final-inputs.json')
        require(factory_repo_state(final['candidate']['worktree'])['head'] == final['candidate']['commit'],
                'candidate changed during final input verification')
        for field in ('finding', 'report', 'spec', 'checks', 'factory', 'worker'):
            check_pin(approval[field])
        for pin in approval['worker_files']:
            check_pin(pin)
        for pin in final['evidence_pins']:
            check_pin(pin)
        for pin in receipt['streams']:
            check_pin(pin)
        check_pin(approval_pin)
        receipt.update(final)
        receipt.update(passed=True, unknown_effect=False)
    except (Exception, KeyboardInterrupt) as error:
        # Boundary failures must preserve a conservative receipt, including
        # unexpected parser/capture exceptions. No exception is a partial pass.
        receipt['error'] = type(error).__name__ + ': ' + str(error)
    new_json(operation / 'receipt.json', receipt)
    return receipt


def validate_handoff(root, approval, output):
    require(type(approval) is dict, 'approval must be an object')
    for field in ('approved', 'disclosure_approved', 'operator_authored_task',
                  'engineering_exercise_acknowledged'):
        require(approval.get(field) is True, 'explicit ' + field + ' consent required')
    require(type(approval.get('operator')) is str and approval['operator'].strip(),
            'nonblank operator required; bridge does not attest human identity')
    require(type(approval.get('repo')) is dict and set(approval['repo']) == {'path', 'head', 'tracked_source_digest'},
            'invalid repository binding')
    for field in ('finding', 'report', 'spec', 'checks', 'factory', 'worker'):
        check_pin(approval[field])
    require(type(approval['worker_files']) is list, 'invalid worker file list')
    for pin in approval['worker_files']:
        check_pin(pin)
    expected = handoff_template(root, approval['collection'], approval['spec']['path'],
                                approval['factory'], approval['repo']['path'], approval['worker'],
                                approval['worker_args'], approval['test_command'],
                                [p['path'] for p in approval['worker_files']], approval['allowed_paths'],
                                output, approval['worker_timeout_secs'])
    for field in ('approved', 'operator', 'disclosure_approved', 'operator_authored_task',
                  'engineering_exercise_acknowledged'):
        expected[field] = approval[field]
    require(canonical(expected) == canonical(approval), 'approval schema, pins or repository changed')
    binding = verify_collected_finding(root, approval['collection'])['finding']
    require(binding['report_status'] == 'completed'
            and binding['production_adoption_allowed'] is False
            and binding['finding']['adoption_eligible'] is False,
            'only completed, non-adoptable engineering findings may be handed off')
