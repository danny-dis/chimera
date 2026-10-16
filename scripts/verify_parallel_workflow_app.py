"""Real parallel Factory CLI/application acceptance with deterministic fixture bytes.

No inference/build/install is performed. The supplied CLI is frozen, not built here;
source hashes record observed inputs, not an attestation of binary compilation.
"""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import sqlite3
import sys
import uuid

from verify_workflow_app import ROOT, EXAMPLE, browser_checks, command, evaluate, git

WORKER = EXAMPLE / 'parallel_worker.py'
UI_CHECK = EXAMPLE / 'parallel_checks.py'
NAMES = {'storage': 'storage.py', 'api': 'server.py', 'ui': 'index.html'}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write_json(path, value):
    with path.open('x', encoding='utf-8') as stream:
        json.dump(value, stream, indent=2)


def identities(paths):
    return {str(path): digest(path) for path in sorted(set(paths))}


def inventory(root):
    return {p.relative_to(root).as_posix(): digest(p)
            for p in sorted(root.rglob('*')) if p.is_file()}


def freeze_sources(output):
    names = git(ROOT, 'ls-files', '--', 'Cargo.toml', 'Cargo.lock',
                'rust-toolchain.toml', 'rust-toolchain', 'crates',
                'scripts/verify_workflow_app.py', 'examples/task-tracker').splitlines()
    paths = [ROOT / name for name in names]
    paths += [Path(__file__).resolve(), WORKER, UI_CHECK]
    paths += [p for p in (ROOT / 'crates').rglob('*')
              if p.is_file() and (p.suffix == '.rs' or p.name == 'Cargo.toml')]
    frozen = identities(paths)
    for source in sorted(set(paths)):
        target = output / 'source-snapshot' / source.relative_to(ROOT)
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, target)
        assert digest(target) == frozen[str(source)]
    write_json(output / 'source-identities.json', frozen)
    return frozen


def make_plan(output):
    nodes, inputs = [], []
    criteria = {
        'storage': 'SQLite tasks can be created updated and reopened',
        'api': 'HTTP task creation update validation and restart persistence pass',
        'ui': 'Accessible static task UI binds the agreed HTTP API without requiring a running sibling',
    }
    goals = {
        'storage': 'Implement persistent Store(path), list(), create(title), update(id,done), with explicit SQLite connection closure.',
        'api': 'Implement loopback HTTP GET/POST /api/tasks and PATCH /api/tasks/<id> using storage.Store, JSON port announcement, validation, and optional index.html serving.',
        'ui': 'Implement accessible Task Tracker HTML/vanilla JavaScript: Task title textbox, Add task button, Complete <title> checkboxes, live status, safe textContent rendering, GET/POST/PATCH API bindings.',
    }
    python = f"'{Path(sys.executable).as_posix()}' -B"
    for node, owned in NAMES.items():
        spec = output / f'{node}.md'
        criterion = criteria[node]
        spec.write_text(f'# Spec: [{node}] task-tracker\n## Goal\n{goals[node]}\n'
                        f'## Acceptance Criteria\n- [ ] {criterion}\n'
                        f'## Constraints\n- Write only {owned}. No publishing.\n', encoding='utf-8')
        check = (f"{python} '{UI_CHECK.as_posix()}'" if node == 'ui'
                 else f"{python} '{(EXAMPLE / 'evaluate.py').as_posix()}' {node}")
        checks = Path(str(spec) + '.checks.json')
        write_json(checks, {'schema_version': 1, 'policy_id': 'parallel-task-tracker-fixture-v1',
                           'checks': [{'criterion_id': 'criterion-1', 'criterion_text': criterion,
                                       'evaluator_id': 'independent-static-ui-v1' if node == 'ui' else 'independent-real-process-v1',
                                       'command': check}]})
        nodes.append({'id': node, 'depends_on': [] if node == 'storage' else ['storage'],
                      'spec': str(spec), 'test_command': check, 'owns': [owned]})
        inputs += [spec, checks]
    plan = output / 'plan.json'
    write_json(plan, {'schema_version': 1, 'nodes': nodes,
                      'final_command': f"{python} '{(EXAMPLE / 'evaluate.py').as_posix()}' full"})
    return plan, identities([plan, *inputs])


def traces(trace):
    records = []
    for directory in sorted(trace.iterdir()):
        assert directory.is_dir(), f'unexpected trace entry: {directory}'
        start = json.loads((directory / 'start.json').read_text(encoding='utf-8'))
        finish = json.loads((directory / 'finish.json').read_text(encoding='utf-8'))
        records.append({'path': str(directory), 'start': start, 'finish': finish})
    return records


def verify_overlap(trace, checkpoint, token):
    records = traces(trace)
    assert sorted(r['start']['node'] for r in records) == ['api', 'storage', 'ui'], 'unexpected dispatch/repair count'
    by_node = {r['start']['node']: r for r in records}
    storage_commit = checkpoint['current_commit']
    storage_hash = digest(Path(checkpoint['current_repo']) / 'storage.py')
    for node, record in by_node.items():
        start, finish = record['start'], record['finish']
        assert start['token'] == finish['token'] == token
        assert start['clock'] == finish['clock'] == 'perf_counter_ns'
        assert start['pid'] == finish['pid'] and finish['node'] == node
        assert not start['repair'] and not start['git_status']
        assert start['start_ns'] < finish['end_ns']
        assert finish['written_path'] == NAMES[node]
        assert finish['written_sha256'] == digest(EXAMPLE / 'templates' / NAMES[node])
    api, ui = by_node['api'], by_node['ui']
    for record in [api, ui]:
        start = record['start']
        assert start['base_commit'] == storage_commit
        assert start['storage_sha256'] == storage_hash
        assert start['files_at_dispatch'] == {'storage.py': True, 'server.py': False, 'index.html': False}
        assert set(start['tracked_files']) == {'.gitignore', 'README.md', 'storage.py'}
        workspace = Path(start['workspace'])
        assert git(workspace, 'rev-parse', 'HEAD^') == storage_commit
    assert api['start']['workspace'] != ui['start']['workspace']
    assert api['start']['pid'] != ui['start']['pid']
    for record, peer in [(api, ui), (ui, api)]:
        assert record['finish']['peer']['pid'] == peer['start']['pid']
        assert Path(record['finish']['peer']['path']).parent == Path(peer['path'])
    overlap = min(r['finish']['end_ns'] for r in [api, ui]) - max(r['start']['start_ns'] for r in [api, ui])
    assert overlap > 0, 'builder lifetimes did not overlap'
    assert by_node['storage']['finish']['end_ns'] < min(api['start']['start_ns'], ui['start']['start_ns'])
    return {'overlap_ns': overlap, 'same_base_commit': storage_commit,
            'distinct_workspaces': [api['start']['workspace'], ui['start']['workspace']],
            'dispatches': records}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--cli', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    if not __debug__:
        parser.error('assertions must be enabled; do not use Python -O')
    cli = args.cli.resolve(strict=True)
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    source_hashes = freeze_sources(output)
    cli_hash = digest(cli)
    frozen_cli = output / ('frozen-cli' + cli.suffix)
    shutil.copy2(cli, frozen_cli)
    assert digest(frozen_cli) == cli_hash
    trace = output / 'dispatch-traces'
    trace.mkdir()
    token = uuid.uuid4().hex
    repo = output / 'input-repo'
    repo.mkdir()
    git(repo, 'init')
    git(repo, 'config', 'user.name', 'Fixture')
    git(repo, 'config', 'user.email', 'fixture@example.invalid')
    git(repo, 'config', 'commit.gpgsign', 'false')
    (repo / '.gitignore').write_text('__pycache__/\n*.db\n', encoding='utf-8')
    (repo / 'README.md').write_text('Deterministic parallel task-tracker disposable input.\n', encoding='utf-8')
    git(repo, 'add', '.gitignore', 'README.md')
    git(repo, 'commit', '-m', 'fixture baseline')
    base = git(repo, 'rev-parse', 'HEAD')
    original_tree = git(repo, 'rev-parse', 'HEAD^{tree}')
    plan, input_hashes = make_plan(output)
    state_dir = output / 'state'
    run = [frozen_cli, 'workflow', 'run', '--plan', plan, '--repo', repo,
           '--state-dir', state_dir, '--worker-program', sys.executable,
           '--worker-arg', WORKER, '--worker-arg', trace, '--worker-arg', token,
           '--allow-trusted-local', '--worker-timeout-secs', '60', '--max-workers', '2']
    command([*run, '--step'], repo, output / 'storage-step.log')
    checkpoint = json.loads((state_dir / 'state.json').read_text(encoding='utf-8'))
    assert not checkpoint['accepted'] and checkpoint['nodes']['storage']['status'] == 'accepted'
    assert all(checkpoint['nodes'][n]['status'] == 'pending' for n in ['api', 'ui'])
    assert [r['start']['node'] for r in traces(trace)] == ['storage']
    write_json(output / 'storage-checkpoint.json', checkpoint)
    command([*run, '--step'], repo, output / 'parallel-wave-step.log')
    wave = json.loads((state_dir / 'state.json').read_text(encoding='utf-8'))
    assert all(n['status'] == 'accepted' for n in wave['nodes'].values())
    assert not wave['accepted'] and wave['final_state']['status'] == 'pending', 'step did not stop at wave checkpoint'
    write_json(output / 'parallel-wave-checkpoint.json', wave)
    overlap = verify_overlap(trace, checkpoint, token)
    dispatch_before_final = inventory(trace)
    command(run, repo, output / 'final-resume.log')
    state = json.loads((state_dir / 'state.json').read_text(encoding='utf-8'))
    assert state['accepted'] and state['final_state']['status'] == 'accepted'
    assert all(n['status'] == 'accepted' for n in state['nodes'].values())
    assert dispatch_before_final == inventory(trace), 'final resume replayed a builder'
    retained_before = inventory(state_dir / 'runs')
    integration_before = inventory(state_dir / 'integrations')
    command(run, repo, output / 'accepted-resume.log')
    assert retained_before == inventory(state_dir / 'runs'), 'accepted resume changed retained run evidence'
    assert integration_before == inventory(state_dir / 'integrations'), 'accepted resume changed integration evidence'
    assert dispatch_before_final == inventory(trace), 'accepted resume dispatched a worker'
    assert state == json.loads((state_dir / 'state.json').read_text(encoding='utf-8'))
    assert git(repo, 'rev-parse', 'HEAD') == base and not git(repo, 'status', '--porcelain')
    assert git(repo, 'rev-parse', 'HEAD^{tree}') == original_tree
    reconstruction = output / 'reconstructed'
    command(['git', 'clone', '--no-hardlinks', '--no-checkout', repo, reconstruction], output, output / 'clone.log')
    git(reconstruction, 'checkout', '--detach', state['current_commit'])
    assert git(reconstruction, 'rev-parse', 'HEAD') == state['current_commit']
    from parallel_checks import ui_checks
    checks = evaluate(reconstruction, 'storage') + ui_checks(reconstruction)
    checks += evaluate(reconstruction, 'full') + browser_checks(reconstruction, output)
    connection = sqlite3.connect(output / 'browser.db')
    try:
        assert connection.execute('SELECT title, done FROM tasks ORDER BY id').fetchall() == [('Browser acceptance task', 1)]
    finally:
        connection.close()
    checks += ['saved-sqlite-browser-row', 'storage-checkpoint-resume', 'parallel-wave-step-checkpoint',
               'concurrent-builder-overlap', 'isolated-builders-same-storage-base',
               'no-sibling-files-at-dispatch', 'accepted-resume-no-replay', 'original-input-unchanged',
               'exact-accepted-commit-reconstructed', 'frozen-source-and-cli-identities']
    assert not git(reconstruction, 'status', '--porcelain')
    assert source_hashes == identities([Path(p) for p in source_hashes])
    assert input_hashes == identities([Path(p) for p in input_hashes])
    assert digest(cli) == digest(frozen_cli) == cli_hash
    receipt = {'status': 'passed', 'kind': 'deterministic-fixture-not-model-generation',
               'seeded_defect': False, 'cli_source_binding': 'operator-supplied binary; observed source hashes only',
               'cli': str(cli), 'frozen_cli': str(frozen_cli), 'cli_sha256': cli_hash,
               'worker_script': str(WORKER), 'worker_sha256': source_hashes[str(WORKER)],
               'source_identities': source_hashes, 'input_identities': input_hashes,
               'base_commit': base, 'commit': state['current_commit'], 'artifact': str(reconstruction),
               'max_workers': 2, 'overlap': overlap, 'checks': checks, 'check_count': len(checks),
               'accepted_resume_replayed_workers': False,
               'scope': 'trusted-local fixture; no hostile-code isolation or real-model qualification'}
    write_json(output / 'receipt.json', receipt)
    print(json.dumps(receipt))


if __name__ == '__main__':
    sys.path.insert(0, str(EXAMPLE))
    main()
