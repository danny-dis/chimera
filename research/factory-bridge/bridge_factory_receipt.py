"""Independent read-only verification of the frozen Factory slice's local evidence."""
from pathlib import Path
import os
import tempfile

from bridge_common import (canonical, capture, check_pin, file_pin, parse_json,
                           read_bytes, read_json, require, safe_path, sha256)
import re
import uuid


def factory_git(repo, *args):
    # Bound both pipes rather than trusting repository-dependent output sizes.
    with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR')) as scratch:
        result = capture(['git', '-C', str(repo), *args], Path(scratch) / 'capture', 20)
    require(result['exit_code'] == 0 and not result['unknown_effect'], 'git query failed')
    return result['stdout'].decode('utf-8', 'strict').strip()


def factory_repo_state(repo, allow_runs=False):
    repo = safe_path(repo, must_exist=True)
    require(factory_git(repo, 'rev-parse', '--show-prefix') == '', 'repo must be repository root')
    require(factory_git(repo, 'diff', '--name-only', 'HEAD') == '', 'tracked repository drift')
    status = factory_git(repo, 'status', '--porcelain=v1', '-z', '--untracked-files=all')
    for entry in status.split('\0'):
        if entry:
            require(allow_runs and entry.startswith('?? .ghost/runs/'), 'repository is not clean')
    tracked = factory_git(repo, 'ls-files', '-v', '-z').removesuffix('\0').split('\0')
    require(0 < len(tracked) <= 10000, 'unsupported tracked source inventory size')
    pins, total = [], 0
    for entry in tracked:
        require(entry.startswith('H '), 'hidden/sparse/conflicted tracked source forbidden')
        name = entry[2:]
        path = safe_path(repo / name, must_exist=True)
        total += path.stat().st_size
        require(total <= 128 * 1024 * 1024, 'tracked source byte budget exceeded')
        pin = file_pin(path)
        pin['path'] = name
        pins.append(pin)
    return {'path': str(repo), 'head': factory_git(repo, 'rev-parse', '--verify', 'HEAD'),
            'tracked_source_digest': sha256(canonical(pins))}


def factory_contract(approval):
    """Reconstruct the exact current Factory markdown parser's NLSpec, not prose."""
    lines = read_bytes(approval['spec']['path']).decode('utf-8', 'strict').splitlines()
    titles = [line for line in lines if line.startswith('# Spec:')]
    require(titles, 'missing spec title')
    title = titles[0]
    while title.startswith('# Spec:'):
        title = title[len('# Spec:'):]
    title = title.strip()
    sections = {'goal': [], 'context': [], 'acceptance': [], 'out': []}
    section = None
    for line in lines:
        text = line.strip()
        if text.startswith('## '):
            section = {'## Goal': 'goal', '## Context': 'context',
                       '## Acceptance Criteria': 'acceptance', '## Out of Scope': 'out'}.get(text)
        elif text and section is not None:
            prefix = '- [ ] ' if section == 'acceptance' and text.startswith('- [ ] ') else '- '
            if section != 'goal':
                while text.startswith(prefix):
                    text = text[len(prefix):]
            sections[section].append(text)
    spec = {'description': title + ('\n\n' + ' '.join(sections['goal']) if sections['goal'] else ''),
            'target_language': None, 'target_platform': None, 'references': [],
            'acceptance_criteria': sections['acceptance'],
            'constraints': sections['context'] + ['OUT OF SCOPE: ' + v for v in sections['out']]}
    plan = read_json(approval['checks']['path'])
    require(type(plan) is dict and set(plan) == {'schema_version', 'policy_id', 'checks'}
            and type(plan['schema_version']) is int and plan['schema_version'] == 1
            and type(plan['policy_id']) is str and plan['policy_id'].strip(), 'invalid check plan')
    checks = plan['checks']
    require(type(checks) is list and 0 < len(checks) <= 256
            and len(checks) == len(sections['acceptance']), 'incomplete check plan')
    criteria = []
    for index, check in enumerate(checks, 1):
        require(type(check) is dict and set(check) ==
                {'criterion_id', 'criterion_text', 'evaluator_id', 'command'}
                and all(type(v) is str and v.strip() for v in check.values()), 'invalid criterion check')
        require(check['criterion_id'] == 'criterion-' + str(index)
                and check['criterion_text'] == sections['acceptance'][index - 1], 'criterion mapping mismatch')
        criteria.append({'id': check['criterion_id'], 'text': check['criterion_text']})
    return {'schema_version': 1, 'spec': spec, 'base_commit': approval['repo']['head'],
            'policy_id': plan['policy_id'], 'criteria': criteria}, checks


def verify_factory_receipt(approval, before):
    """Accept only the unrepaired, single-worker frozen slice with retained commit."""
    repo = safe_path(approval['repo']['path'], must_exist=True)
    require(factory_repo_state(repo, allow_runs=True) == approval['repo'], 'original repository changed')
    runs = safe_path(repo / '.ghost' / 'runs', must_exist=True)
    for pin in before.values():
        check_pin(pin)
    logs = [p for p in runs.glob('*.jsonl') if p.name not in before]
    require(len(logs) == 1, 'expected exactly one newly created Factory runlog')
    log = safe_path(logs[0], must_exist=True)
    job = log.stem
    require(str(uuid.UUID(job)) == job, 'noncanonical Factory job UUID')
    raw = read_bytes(log)
    require(raw.endswith(b'\n') and len(raw.splitlines()) == 8, 'incomplete/duplicate Factory JSONL')
    events = [parse_json(line) for line in raw.splitlines()]
    kinds = ['run_created', 'worktree_created', 'worker_spawned', 'worker_finished',
             'diff_captured', 'tests_started', 'tests_finished', 'run_finished']
    fields = [{'kind', 'job_id', 'spec_summary'}, {'kind', 'path', 'base_branch'},
              {'kind', 'task_id', 'runtime', 'attempt'}, {'kind', 'attempt', 'exit_code'},
              {'kind', 'bytes', 'files_changed'}, {'kind', 'command'},
              {'kind', 'verdict', 'output_tail'}, {'kind', 'verdict', 'pr_url'}]
    for event, kind, keys in zip(events, kinds, fields):
        require(type(event) is dict and set(event) == keys and event['kind'] == kind,
                'malformed/out-of-order Factory event')
    require(events[0]['job_id'] == job and type(events[0]['spec_summary']) is str, 'Factory job mismatch')
    worktree = safe_path(repo.parent / ('ghost-run-' + job), must_exist=True)
    require(safe_path(events[1]['path'], must_exist=True) == worktree
            and events[1]['base_branch'] == approval['repo']['head'], 'Factory worktree/base mismatch')
    spawned, finished = events[2], events[3]
    require(type(spawned['task_id']) is str and str(uuid.UUID(spawned['task_id'])) == spawned['task_id']
            and spawned['runtime'] == 'custom:research-handoff'
            and type(spawned['attempt']) is int and spawned['attempt'] == 1
            and type(finished['attempt']) is int and finished['attempt'] == 1
            and type(finished['exit_code']) is int and finished['exit_code'] == 0, 'worker did not finish successfully')
    require(type(events[4]['bytes']) is int and events[4]['bytes'] > 0
            and type(events[4]['files_changed']) is int and events[4]['files_changed'] > 0, 'empty/invalid diff')
    require(events[5]['command'] == approval['test_command'] and events[6]['verdict'] == 'pass'
            and type(events[6]['output_tail']) is str and events[7]['verdict'] == 'pass'
            and events[7]['pr_url'] is None, 'tests/final outcome not local pass')
    require(factory_git(worktree, 'status', '--porcelain=v1', '--untracked-files=all') == '',
            'candidate is not clean')
    head = factory_git(worktree, 'rev-parse', 'HEAD')
    tree = factory_git(worktree, 'rev-parse', 'HEAD^{tree}')
    require(re.fullmatch(r'[0-9a-f]{40}', head) and re.fullmatch(r'[0-9a-f]{40}', tree)
            and head != approval['repo']['head']
            and factory_git(worktree, 'rev-parse', 'HEAD^@') == approval['repo']['head'],
            'candidate is not one retained commit on frozen base')
    require(factory_git(worktree, 'branch', '--show-current') == 'ghost/' + job,
            'candidate branch mismatch')
    common = '--git-common-dir'
    require(safe_path(factory_git(worktree, 'rev-parse', '--path-format=absolute', common), must_exist=True)
            == safe_path(factory_git(repo, 'rev-parse', '--path-format=absolute', common), must_exist=True),
            'candidate is not attached to target repository')
    changed = factory_git(worktree, 'diff', '--name-only', '--no-renames', '-z',
                          approval['repo']['head'], 'HEAD').removesuffix('\0').split('\0')
    require(changed and all(p and any(p == allowed or p.startswith(allowed + '/')
                                    for allowed in approval['allowed_paths']) for p in changed),
            'candidate changed paths exceed approval')
    for path in changed:
        safe_path(worktree / path)
    contract, checks = factory_contract(approval)
    require(canonical(read_json(log.with_suffix('.contract.json'))) == canonical(contract),
            'Factory contract differs from pinned specification/checks/base')
    final = read_json(log.with_suffix('.acceptance.json'))
    attempt = read_json(log.with_suffix('.attempt-1.acceptance.json'))
    for report in (final, attempt):
        require(type(report) is dict and set(report) ==
                {'status', 'reason', 'evidence', 'checks', 'attempt'}
                and report['status'] == 'passed' and type(report['reason']) is str
                and type(report['attempt']) is int and report['attempt'] == 1, 'acceptance did not pass')
    require(canonical(final['evidence']) == canonical(attempt['evidence'])
            and canonical(final['checks']) == canonical(attempt['checks']), 'acceptance reports disagree')
    evidence = final['evidence']
    require(type(evidence) is dict and set(evidence) == {'schema_version', 'contract', 'candidate_tree', 'results'}
            and type(evidence['schema_version']) is int and evidence['schema_version'] == 1
            and canonical(evidence['contract']) == canonical(contract)
            and evidence['candidate_tree'] == tree, 'acceptance contract/candidate mismatch')
    results, receipts = evidence['results'], final['checks']
    require(type(results) is list and type(receipts) is list
            and len(results) == len(receipts) == len(checks), 'incomplete acceptance results')
    for result, receipt, check in zip(results, receipts, checks):
        expected = safe_path(log.with_suffix('.attempt-1.' + check['criterion_id'] + '.output.txt'), must_exist=True)
        # Rust canonicalize emits this exact local extended spelling on Windows.
        # Compare the literal claim to independently constructed safe paths;
        # never open or normalize the untrusted device/UNC string itself.
        refs = [str(expected)]
        if os.name == 'nt':
            refs.append('\\\\?\\' + str(expected))
        require(type(result) is dict and set(result) ==
                {'criterion_id', 'status', 'evaluator_id', 'evidence_refs'}
                and result['criterion_id'] == check['criterion_id'] and result['status'] == 'passed'
                and result['evaluator_id'] == check['evaluator_id'] and type(result['evidence_refs']) is list
                and len(result['evidence_refs']) == 1
                and type(result['evidence_refs'][0]) is str and result['evidence_refs'][0] in refs,
                'criterion result/evaluator/output mismatch')
        require(type(receipt) is dict and set(receipt) == {'criterion_id', 'command', 'exit_code', 'output_ref'}
                and receipt['criterion_id'] == check['criterion_id'] and receipt['command'] == check['command']
                and type(receipt['exit_code']) is int and receipt['exit_code'] == 0
                and type(receipt['output_ref']) is str and receipt['output_ref'] in refs, 'criterion receipt mismatch')
    artifacts = sorted(runs.glob(job + '.*')) + sorted(runs.glob(job + '-worker-*.ndjson'))
    require(all(p.name not in before for p in artifacts) and len(artifacts) <= 1024,
            'preexisting/colliding/excessive Factory evidence')
    pins = [file_pin(p) for p in artifacts]
    require(sum(p['byte_len'] for p in pins) <= 128 * 1024 * 1024, 'Factory evidence byte budget')
    return {'job_id': job, 'runlog': file_pin(log), 'evidence_pins': pins,
            'candidate': {'worktree': str(worktree), 'commit': head, 'tree': tree,
                          'base': approval['repo']['head'], 'changed_paths': sorted(changed)}}
