"""Qualification of authored trusted-local reconstruction fixtures, not equivalence proofs."""
import hashlib
import json
import os
from pathlib import Path
import uuid
from ree_qualification_support import capture_run


def bounded_sum_cases():
    """Operator-authored finite cases; no automatic derivation or exact stderr contract."""
    valid = [('empty', [], 0), ('sixteen', [1000] * 16, 16000),
             ('endpoints', [-1000, 1000], 0), ('signed', [-7, 2, -3, 9], 1)]
    rows = [{'id': name, 'request': json.dumps({'values': values}), 'expected_exit': 0,
             'expected_value': value} for name, values, value in valid]
    invalid = [('seventeen', {'values': [0] * 17}), ('too-high', {'values': [1001]}),
               ('too-low', {'values': [-1001]}), ('fraction', {'values': [0.5]}),
               ('nonarray', {'values': 'not an array'}), ('missing-values', {}),
               ('null-values', {'values': None})]
    rows.extend({'id': name, 'request': json.dumps(value), 'expected_exit': 2}
                for name, value in invalid)
    rows.extend([{'id': 'malformed-json', 'request': '{', 'expected_exit': 1},
                 {'id': 'null-request', 'request': 'null', 'expected_exit': 1}])
    return rows


def qualify_bounded_sum(node, original, candidate, output, *, trusted_local=False, timeout=10):
    """Execute ONLY caller-approved authored trusted-local code with supplied Node.

    Exit 1 on malformed/null request is an observed selected fixture rejection
    semantic, not an inferred generic bounded-sum obligation. Stderr is retained,
    never compared to an invented exact error message contract.
    """
    if trusted_local is not True or not isinstance(timeout, (int, float)) or not 0 < timeout <= 600:
        raise RuntimeError('explicit trusted-local approval and bounded timeout required')
    programs = {name: Path(path).resolve(strict=True) for name, path in
                [('node', node), ('original', original), ('candidate', candidate)]}
    out = Path(output).resolve()
    if out.exists() or not out.parent.is_dir() or any(p.is_relative_to(out) for p in programs.values()):
        raise RuntimeError('boundary output must be fresh and not overlap programs')
    before = {name: {'path': str(path), 'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}
              for name, path in programs.items()}
    out.mkdir()
    cases = bounded_sum_cases()
    environment = {'SystemRoot': os.environ['SystemRoot']} if 'SystemRoot' in os.environ else {}
    case_bytes = json.dumps(cases, sort_keys=True).encode()
    report = {'status': 'failed', 'general_equivalence': False,
              'approval_authority': 'authored-fixture-contract', 'automatic_contract_derivation': False,
              'rejection_semantics': 'Selected fixture exits only; no exact stderr contract; null request and malformed JSON exit 1.',
              'programs': before, 'programs_before': before, 'cases': cases,
              'environment_keys': sorted(environment), 'node_heap_mb': 128,
              'cases_sha256': hashlib.sha256(case_bytes).hexdigest(), 'outcomes': []}
    try:
        for role in ['original', 'candidate']:
            for case in cases:
                prefix = out / (role + '-' + case['id'])
                stdout, stderr = prefix.with_suffix('.stdout'), prefix.with_suffix('.stderr')
                command = [str(programs['node']), '--max-old-space-size=128', '--', str(programs[role]), case['request']]
                result = capture_run(command, stdout, stderr, cwd=programs[role].parent, timeout=timeout, env=environment)
                matches = result.returncode == case['expected_exit']
                if case['expected_exit'] == 0:
                    try:
                        value = json.loads(result.stdout)
                        matches = matches and type(value) is int and value == case['expected_value']
                    except (ValueError, UnicodeError):
                        matches = False
                report['outcomes'].append({'program': role, 'case_id': case['id'],
                    'command': command, 'timeout_seconds': timeout, 'returncode': result.returncode,
                    'matches': matches, 'stdout_path': str(stdout), 'stderr_path': str(stderr),
                    'stdout_sha256': hashlib.sha256(result.stdout).hexdigest(),
                    'stderr_sha256': hashlib.sha256(result.stderr).hexdigest()})
        report['programs_after'] = {name: {'path': str(path), 'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}
                                    for name, path in programs.items()}
        report['status'] = 'passed' if (report['programs_after'] == before and
                             all(row['matches'] for row in report['outcomes'])) else 'failed'
    except Exception as error:
        report['error'] = type(error).__name__ + ': ' + str(error)
        raise
    finally:
        (out / 'boundary.json').write_text(json.dumps(report, indent=2), encoding='utf-8')
    return report


def _unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError('duplicate JSON field')
        result[key] = value
    return result


def _reject_constant(value):
    raise ValueError('nonstandard JSON constant: ' + value)


def qualify_builder_log(log_path, *, expected_job_id, expected_worktree, max_bytes=4 * 1024 * 1024):
    """Require a clean completed builder attempt; retries/failures are not qualified.

    This is a local exact-byte binding, not authentication of the log producer.
    CLI exit zero alone is deliberately insufficient. Unknown lifecycle extensions
    fail closed until this qualifier explicitly understands them.
    """
    try:
        if str(uuid.UUID(expected_job_id)) != expected_job_id:
            raise ValueError('expected job must be a canonical UUID')
        expected = Path(expected_worktree).resolve(strict=True)
        if not expected.is_dir() or type(max_bytes) is not int or max_bytes <= 0:
            raise ValueError('invalid expected worktree or byte limit')
        path = Path(log_path)
        with path.open('rb') as stream:
            raw = stream.read(max_bytes + 1)
        if not raw or len(raw) > max_bytes:
            raise ValueError('empty or oversized log')
        events = [json.loads(line, object_pairs_hook=_unique_object, parse_constant=_reject_constant)
                  for line in raw.decode('utf-8').splitlines()]
        sequence = ['run_created', 'worktree_created', 'worker_spawned', 'worker_finished',
                    'diff_captured', 'tests_started', 'tests_finished', 'run_finished']
        position = 0
        attempt = None
        for event in events:
            if not isinstance(event, dict):
                raise ValueError('event must be an object')
            kind = event.get('kind')
            if kind == 'worker_event' and position == 3:
                if type(event.get('attempt')) is not int or event['attempt'] != attempt or not isinstance(event.get('event'), dict):
                    raise ValueError('unmatched worker event')
                continue
            if position >= len(sequence) or kind != sequence[position]:
                raise ValueError('missing, duplicate, late or unsupported lifecycle event')
            position += 1
            if kind == 'run_created':
                if event.get('job_id') != expected_job_id:
                    raise ValueError('wrong job identity')
            elif kind == 'worktree_created':
                if not isinstance(event.get('path'), str) or not Path(event['path']).is_absolute() or Path(event['path']).resolve(strict=True) != expected:
                    raise ValueError('wrong canonical worktree')
            elif kind == 'worker_spawned':
                attempt = event.get('attempt')
                if type(attempt) is not int or attempt < 1:
                    raise ValueError('invalid attempt')
            elif kind == 'worker_finished':
                if type(event.get('attempt')) is not int or event['attempt'] != attempt or type(event.get('exit_code')) is not int or event['exit_code'] != 0:
                    raise ValueError('unsuccessful or unmatched final worker')
            elif kind == 'diff_captured':
                if any(type(event.get(key)) is not int or event[key] <= 0 for key in ['files_changed', 'bytes']):
                    raise ValueError('empty or invalid diff')
            elif kind in ['tests_finished', 'run_finished']:
                if event.get('verdict') != 'pass':
                    raise ValueError('non-pass typed verdict')
        if position != len(sequence):
            raise ValueError('incomplete builder run')
        return {'log_path': str(path.resolve()), 'log_sha256': hashlib.sha256(raw).hexdigest(),
                'job_id': expected_job_id, 'worktree': str(expected),
                'terminal_verdict': 'pass', 'test_verdict': 'pass', 'final_attempt': attempt}
    except (OSError, ValueError, TypeError, KeyError, RecursionError) as error:
        raise RuntimeError('builder log qualification failed: ' + str(error)) from error
