"""Qualify a built console against a real isolated Rust server. No model/worker calls.

Authored persisted jobs are test data only. Output must be a NEW absolute directory.
"""
import argparse
import hashlib
import http.client
import json
import os
from pathlib import Path
import secrets
import shutil
import socket
import subprocess
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--server', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    server = args.server.resolve(strict=True)
    root = args.output.resolve()
    if not args.output.is_absolute() or root.exists():
        parser.error('output must be a new absolute directory')
    repo = Path(__file__).resolve().parent.parent
    node = shutil.which('node')
    if not node:
        raise RuntimeError('Node is required only for browser qualification')
    node_version = subprocess.run([node, '--version'], check=True, capture_output=True, text=True, timeout=30).stdout.strip()
    if node_version != 'v' + (repo / '.node-version').read_text().strip():
        raise RuntimeError('Browser qualification requires the Node version pinned in .node-version')
    ui = repo / 'packages/ghost-ui/dist'
    if not (ui / 'index.html').is_file():
        parser.error('build packages/ghost-ui before verification')
    root.mkdir(parents=True)
    jobs = root / 'jobs'
    jobs.mkdir()
    for n in range(1, 55):
        job_id = f'00000000-0000-4000-8000-{n:012}'
        data = dict(id=job_id, job_type='verify', status='failed' if n == 54 else 'pending',
                    created_at='2026-10-19T10:00:00Z', updated_at='2026-10-19T10:00:00Z',
                    input={}, description=f'Authored console fixture {n}', result=None,
                    error='Fixture verification failed: deliberately rejected candidate.' if n == 54 else None)
        (jobs / (job_id + '.json')).write_text(json.dumps(data), encoding='utf8')
    initial = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in jobs.glob('*.json')}
    token = secrets.token_urlsafe(32)
    with socket.socket() as listener:
        listener.bind(('127.0.0.1', 0))
        port = listener.getsockname()[1]
    env = {k: v for k, v in os.environ.items() if not k.startswith('GHOST_')}
    env.update(HOST='127.0.0.1', PORT=str(port), GHOST_API_TOKEN=token, GHOST_UI_DIR=str(ui),
               JOB_STORE_ROOT=str(jobs), WORKSPACE_ROOT=str(root/'workspaces'), GHOST_RUNS_DIR=str(root/'runs'),
               GHOST_CONSOLE_URL=f'http://127.0.0.1:{port}', GHOST_CONSOLE_TEST_TOKEN=token,
               GHOST_CONSOLE_OUTPUT=str(root).replace('\\', '/'))
    if os.environ.get('GHOST_BROWSER_CHANNEL'):
        env['GHOST_BROWSER_CHANNEL'] = os.environ['GHOST_BROWSER_CHANNEL']
    runtime_tmp = Path(os.environ.get('TMPDIR') or os.environ.get('RUNNER_TEMP') or str(root / 'runtime-temp'))
    runtime_tmp.mkdir(parents=True, exist_ok=True)
    env.update(TEMP=str(runtime_tmp), TMP=str(runtime_tmp), TMPDIR=str(runtime_tmp))
    if os.name == 'nt':
        env['PATH'] = 'C:/msys64/mingw64/bin;' + env['PATH']
    process = None
    streams = []

    def get(path):
        client = http.client.HTTPConnection('127.0.0.1', port, timeout=10)
        try:
            client.request('GET', path, headers={'Authorization': 'Bearer ' + token})
            response = client.getresponse()
            return response.status, response.read()
        finally:
            client.close()

    def start(generation):
        stream = (root/f'server-{generation}.log').open('wb')
        streams.append(stream)
        child = subprocess.Popen([str(server)], cwd=root, env=env, stdin=subprocess.DEVNULL, stdout=stream, stderr=subprocess.STDOUT)
        deadline = time.monotonic() + 30
        while child.poll() is None and time.monotonic() < deadline:
            try:
                if get('/health')[0] == 200:
                    return child
            except OSError:
                pass
            time.sleep(.1)
        child.terminate()
        child.wait(timeout=15)
        raise RuntimeError('Isolated server failed to start; inspect retained server log')

    def stop(child):
        child.terminate()
        try:
            child.wait(timeout=15)
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait(timeout=15)

    passed = False
    try:
        process = start(1)
        before_status, before = get('/api/v1/console/jobs?limit=100')
        assert before_status == 200 and len(json.loads(before)['jobs']) == 54
        p = subprocess.run([node, str(repo/'node_modules/@playwright/test/cli.js'), 'test', '--config', str(repo/'playwright.config.ts'), '--workers=1'], cwd=repo, env=env, timeout=240)
        if p.returncode:
            return p.returncode
        stop(process)
        process = None
        process = start(2)
        assert get('/api/v1/console/jobs?limit=100') == (before_status, before), 'restart projection changed'
        after = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in jobs.glob('*.json')}
        assert initial == after, 'read-only console altered persisted job fixtures'
        passed = True
    finally:
        if process is not None:
            stop(process)
        for stream in streams:
            stream.close()
        logs = ''.join(p.read_text(errors='replace') for p in root.glob('server-*.log'))
        if token in logs:
            raise RuntimeError('Token leaked into retained server logs')
        assets = {str(p.relative_to(ui)): hashlib.sha256(p.read_bytes()).hexdigest() for p in ui.rglob('*') if p.is_file()}
        receipt = dict(passed=passed, server=str(server), server_sha256=hashlib.sha256(server.read_bytes()).hexdigest(),
                       node=node, node_version=node_version,
                       ui_assets=assets, fixture_jobs=54, restart_readback=passed,
                       scope='Real Rust/browser read-only authored fixture journey, not worker/model qualification')
        (root/'receipt.json').write_text(json.dumps(receipt, indent=2), encoding='utf8')
        print(json.dumps(receipt))
    return 0 if passed else 1


if __name__ == '__main__':
    raise SystemExit(main())
