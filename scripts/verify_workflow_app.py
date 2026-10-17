"""Execute a deterministic multi-slice app journey through the real Factory CLI.

This is an orchestration/acceptance fixture, not a real-model generation claim.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
EXAMPLE = ROOT / 'examples/task-tracker'
sys.path.insert(0, str(EXAMPLE))
from evaluate import evaluate, server


def command(args, cwd, log=None):
    result = subprocess.run([str(x) for x in args], cwd=cwd, capture_output=True,
                            text=True, encoding='utf-8', errors='replace', timeout=900)
    if log:
        log.write_text(result.stdout + '\n' + result.stderr, encoding='utf-8')
    if result.returncode:
        raise RuntimeError(f'command failed ({result.returncode}): {args[0]}: {result.stderr[-1800:]}')
    return result.stdout.strip()


def git(repo, *args):
    return command(['git', '-C', repo, *args], repo)


def browser_checks(repo, output):
    from playwright.sync_api import sync_playwright
    errors = []
    db = output / 'browser.db'
    with sync_playwright() as engine:
        browser = engine.chromium.launch(headless=True)
        page = browser.new_page(viewport={'width': 1000, 'height': 750})
        page.on('pageerror', lambda error: errors.append(str(error)))
        page.on('console', lambda message: errors.append(message.text) if message.type == 'error' else None)
        try:
            with server(repo, db) as url:
                page.goto(url, wait_until='networkidle')
                page.get_by_role('textbox', name='Task title').fill('Browser acceptance task')
                page.get_by_role('button', name='Add task').click()
                checkbox = page.get_by_role('checkbox', name='Complete Browser acceptance task')
                checkbox.wait_for()
                checkbox.check()
                page.wait_for_function("document.querySelector('li.done') !== null")
                page.reload(wait_until='networkidle')
                assert checkbox.is_checked()
                page.screenshot(path=str(output / 'app-browser.png'), full_page=True)
            with server(repo, db) as url:
                page.goto(url, wait_until='networkidle')
                assert page.get_by_role('checkbox', name='Complete Browser acceptance task').is_checked()
            assert not errors, errors
        finally:
            browser.close()
    return ['browser-create-task', 'browser-complete-task', 'browser-reload', 'browser-process-restart', 'browser-no-console-errors']


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--cli', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--worker-script', type=Path, help='Explicit external protocol adapter; not automatically labelled a model')
    parser.add_argument('--max-repairs', type=int, choices=(0, 1, 2), help='Opt into the explicit scoped workflow repair policy')
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    cli = args.cli.resolve(strict=True)
    before = hashlib.sha256(cli.read_bytes()).hexdigest()
    repo = output / 'input-repo'
    repo.mkdir()
    git(repo, 'init')
    git(repo, 'config', 'user.name', 'Fixture')
    git(repo, 'config', 'user.email', 'fixture@example.invalid')
    git(repo, 'config', 'commit.gpgsign', 'false')
    (repo / '.gitignore').write_text('__pycache__/\n*.db\n', encoding='utf-8')
    (repo / 'README.md').write_text('Factory task-tracker disposable input.\n', encoding='utf-8')
    git(repo, 'add', '.gitignore', 'README.md')
    git(repo, 'commit', '-m', 'fixture baseline')
    base = git(repo, 'rev-parse', 'HEAD')
    nodes = []
    for node, dependencies, mode, owned in [('storage', [], 'storage', 'storage.py'), ('api', ['storage'], 'api', 'server.py'), ('ui', ['api'], 'full', 'index.html')]:
        spec = output / (node + '.md')
        criterion = {'storage': 'SQLite tasks can be created updated and reopened', 'api': 'HTTP task creation update validation and restart persistence pass', 'ui': 'Task Tracker page is served alongside the working task API'}[node]
        interfaces = {
            'storage': 'Write storage.py using sqlite3. Expose Store(path), list()->list[dict], create(title)->dict, update(id,done)->dict. Each task is {id:integer,title:string,done:boolean}. create trims titles and rejects blank/nonstring or >200 characters with ValueError. update requires a boolean done and raises KeyError for missing id. Data persists across Store reopen. Close every SQLite connection explicitly. Only write storage.py.',
            'api': 'Write server.py importing Store from storage.py. A standard-library HTTP service binds only 127.0.0.1. CLI --port accepts 0, --db is required. Print one flushed JSON line {"host":"127.0.0.1","port":actual_bound_port} on startup. GET /api/tasks returns task array (200). POST /api/tasks with {"title":string} returns created task (201). PATCH /api/tasks/<id> with {"done":boolean} returns updated task (200). Invalid title/done gives 422 JSON; missing id gives 404 JSON. GET / serves index.html from current directory if present (text/html). Suppress normal access logs, bound request bodies. No dependencies. Only write server.py.',
            'ui': 'Write index.html, a complete accessible Task Tracker page with responsive styling and vanilla JavaScript. Include textbox accessible name Task title, button Add task, task list with checkbox accessible name Complete <task title>. Use GET/POST /api/tasks and PATCH /api/tasks/<id> with done boolean. Show task titles using textContent, never innerHTML. Completion persists on reload. Display errors in a live status element. Include inline data favicon to avoid console 404s. Only write index.html.',
        }
        spec.write_text(f'# Spec: [{node}] task-tracker\n## Goal\n{interfaces[node]}\n## Acceptance Criteria\n- [ ] {criterion}\n## Constraints\n- Write only {owned}. No publishing.\n', encoding='utf-8')
        evaluator = f"'{Path(sys.executable).as_posix()}' -B '{(EXAMPLE / 'evaluate.py').as_posix()}' {mode}"
        Path(str(spec) + '.checks.json').write_text(json.dumps({'schema_version': 1, 'policy_id': 'task-tracker-fixture-v1', 'checks': [{'criterion_id': 'criterion-1', 'criterion_text': criterion, 'evaluator_id': 'independent-real-process-v1', 'command': evaluator}]}, indent=2), encoding='utf-8')
        nodes.append({'id': node, 'depends_on': dependencies, 'spec': str(spec), 'test_command': evaluator, 'owns': [owned]})
    plan = output / 'plan.json'
    manifest = {'schema_version': 1, 'nodes': nodes, 'final_command': nodes[-1]['test_command']}
    if args.max_repairs is not None:
        manifest['repair'] = {'max_repairs': args.max_repairs}
    plan.write_text(json.dumps(manifest, indent=2), encoding='utf-8')
    inputs = [plan, *[Path(n['spec']) for n in nodes], *[Path(n['spec'] + '.checks.json') for n in nodes]]
    identities = {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in inputs}
    state_dir = output / 'state'
    worker = args.worker_script.resolve(strict=True) if args.worker_script else EXAMPLE / 'worker.py'
    run = [cli, 'workflow', 'run', '--plan', plan, '--repo', repo, '--state-dir', state_dir, '--worker-program', sys.executable, '--worker-arg', worker, '--allow-trusted-local', '--worker-timeout-secs', '240' if args.worker_script else '60']
    command([*run, '--step'], repo, output / 'step.log')
    checkpoint = json.loads((state_dir / 'state.json').read_text())
    assert checkpoint['nodes']['storage']['status'] == 'accepted' and not checkpoint['accepted']
    command(run, repo, output / 'resume.log')
    state = json.loads((state_dir / 'state.json').read_text())
    assert state['accepted'] and all(n['status'] == 'accepted' for n in state['nodes'].values())
    logs_before = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in (state_dir / 'runs').glob('*') if p.is_file()}
    command(run, repo, output / 'accepted-resume.log')
    assert logs_before == {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in (state_dir / 'runs').glob('*') if p.is_file()}, 'accepted resume replayed work'
    if not args.worker_script:
        api_log = Path(state['nodes']['api']['run_log'])
        first = json.loads(api_log.with_suffix('.attempt-1.acceptance.json').read_text())
        second = json.loads(api_log.with_suffix('.attempt-2.acceptance.json').read_text())
        assert first['status'] == 'failed' and second['status'] == 'passed', 'seeded API defect was not rejected and repaired'
    assert git(repo, 'rev-parse', 'HEAD') == base and not git(repo, 'status', '--porcelain')
    reconstruction = output / 'reconstructed'
    command(['git', 'clone', '--no-hardlinks', '--no-checkout', repo, reconstruction], output, output / 'clone.log')
    git(reconstruction, 'checkout', '--detach', state['current_commit'])
    checks = evaluate(reconstruction, 'full') + browser_checks(reconstruction, output)
    assert not git(reconstruction, 'status', '--porcelain')
    assert identities == {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in inputs}
    assert hashlib.sha256(cli.read_bytes()).hexdigest() == before
    repair_identities = {}
    if args.max_repairs is not None:
        assert state['contract']['repair'] == manifest['repair']
        for node in nodes:
            log = Path(state['nodes'][node['id']]['run_log'])
            policy = json.loads(log.with_suffix('.repair.json').read_text())
            assert policy['policy'] == manifest['repair'] and policy['owns'] == node['owns']
            report = json.loads(log.with_suffix('.acceptance.json').read_text())
            assert 1 <= report['attempt'] <= 1 + args.max_repairs
            for attempt in range(1, report['attempt'] + 1):
                for suffix in ('worker.patch', 'worker.tree', 'verification.patch', 'verification.tree', 'regression.txt', 'acceptance.json'):
                    path = log.with_suffix(f'.attempt-{attempt}.{suffix}')
                    repair_identities[str(path)] = hashlib.sha256(path.read_bytes()).hexdigest()
        checks.extend(['explicit-repair-policy-frozen', 'repair-attempt-artifacts-retained', 'accepted-resume-preserves-repair-evidence'])
    assert len(checks) == len(set(checks)), 'duplicate app checks'
    receipt = {'status': 'passed', 'kind': 'external-explicit-worker' if args.worker_script else 'deterministic-fixture-not-model-generation', 'worker_script': str(worker), 'worker_sha256': hashlib.sha256(worker.read_bytes()).hexdigest(), 'cli_sha256': before, 'commit': state['current_commit'], 'artifact': str(reconstruction), 'checks': checks, 'seeded_defect_rejected_then_repaired': None if args.worker_script else True, 'safe_checkpoint_resumed': True, 'accepted_resume_replayed_workers': False, 'input_identities': identities}
    if args.max_repairs is not None:
        receipt.update(repair_policy=manifest['repair'], repair_evidence_sha256=repair_identities)
    (output / 'receipt.json').write_text(json.dumps(receipt, indent=2), encoding='utf-8')
    print(json.dumps(receipt))


if __name__ == '__main__':
    main()
