"""Real HTTP read-admission burst against an isolated authored store; no execution.

This checks mixed list/detail overload and recovery, not a portable RSS guarantee,
log-flood soak, model/worker qualification, or hostile filesystem protection.
"""
import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor, as_completed
import hashlib
import http.client
import json
import os
from pathlib import Path
import secrets
import socket
import subprocess
import threading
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
    root.mkdir(parents=True)
    jobs = root / 'jobs'
    jobs.mkdir()
    fixture_hashes = {}
    fixture_bytes = 0
    for n in range(1, 2001):
        identifier = f'00000000-0000-4000-8000-{n:012}'
        record = dict(id=identifier, job_type='verify', status='pending',
                      created_at='2026-10-19T10:00:00Z', updated_at='2026-10-19T10:00:00Z',
                      input={'authored_load': 'x' * 4096}, description='Authored admission fixture',
                      result={'authored_load': 'y' * 8192}, error=None)
        data = json.dumps(record).encode('utf8')
        name = identifier + '.json'
        (jobs / name).write_bytes(data)
        fixture_hashes[name] = hashlib.sha256(data).hexdigest()
        fixture_bytes += len(data)
    token = secrets.token_urlsafe(32)
    with socket.socket() as listener:
        listener.bind(('127.0.0.1', 0))
        port = listener.getsockname()[1]
    env = {key: value for key, value in os.environ.items() if not key.startswith('GHOST_')}
    # Headless API avoids a UI build dependency; read routes remain token protected.
    env.update(HOST='127.0.0.1', PORT=str(port), GHOST_API_TOKEN=token,
               JOB_STORE_ROOT=str(jobs), WORKSPACE_ROOT=str(root / 'workspaces'),
               GHOST_RUNS_DIR=str(root / 'runs'), TMPDIR=str(root), TMP=str(root), TEMP=str(root))
    if os.name == 'nt':
        env['PATH'] = 'C:/msys64/mingw64/bin;' + env['PATH']
    stream = (root / 'server.log').open('wb')
    child = None
    passed = False
    samples = []
    failures = []

    def request(path):
        # The admitted 2,000-file scan measured 68.6s on the loaded Windows host.
        # This is a bounded safety probe, not a latency pass; retain real timings.
        connection = http.client.HTTPConnection('127.0.0.1', port, timeout=120)
        start = time.monotonic()
        try:
            connection.request('GET', path, headers={'Authorization': 'Bearer ' + token})
            response = connection.getresponse()
            body = response.read()
            return response.status, body, (time.monotonic() - start) * 1000
        finally:
            connection.close()

    try:
        child = subprocess.Popen([str(server)], cwd=root, env=env, stdin=subprocess.DEVNULL,
                                 stdout=stream, stderr=subprocess.STDOUT)
        deadline = time.monotonic() + 30
        ready = False
        while child.poll() is None and time.monotonic() < deadline:
            try:
                if request('/health')[0] == 200:
                    ready = True
                    break
            except (OSError, http.client.HTTPException):
                pass
            time.sleep(.1)
        assert ready, 'isolated admission server failed to start'
        status, body, _ = request('/api/v1/capabilities')
        assert status == 200 and json.loads(body)['execution']['enabled'] is False
        barrier = threading.Barrier(16, timeout=30)
        paths = ['/api/v1/console/jobs?limit=1'] * 12 + [
            '/api/v1/console/jobs/00000000-0000-4000-8000-000000000001'] * 4

        def burst(path):
            barrier.wait()
            status, body, milliseconds = request(path)
            kind = 'list' if '?' in path else 'detail'
            assert status in (200, 503), f'unexpected {kind} HTTP status {status}'
            data = json.loads(body)
            if status == 503:
                assert data == {'error': 'bounded job history unavailable'}, 'non-generic overload envelope'
            else:
                projections = data['jobs'] if kind == 'list' else [data]
                for projection in projections:
                    assert 'input' not in projection and 'result' not in projection
            return dict(kind=kind, status=status, milliseconds=milliseconds, response_bytes=len(body))

        with ThreadPoolExecutor(max_workers=16) as executor:
            for future in as_completed([executor.submit(burst, path) for path in paths]):
                try:
                    samples.append(future.result())
                except Exception as error:
                    failures.append(type(error).__name__)
        assert not failures, 'burst request failures: ' + ', '.join(failures)
        statuses = Counter(item['status'] for item in samples)
        assert statuses[200] > 0 and statuses[503] > 0, 'burst must observe successful admission and real overload refusal'
        status, body, recovery_ms = request('/api/v1/console/jobs/00000000-0000-4000-8000-000000000001')
        assert status == 200 and json.loads(body)['id'] == '00000000-0000-4000-8000-000000000001', 'shared admission did not recover after burst'
        after = {path.name: hashlib.sha256(path.read_bytes()).hexdigest() for path in jobs.glob('*.json')}
        assert after == fixture_hashes, 'read-only load changed persisted fixtures'
        passed = True
    finally:
        if child is not None:
            child.terminate()
            try:
                child.wait(timeout=15)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait(timeout=15)
        stream.close()
        log = (root / 'server.log').read_text(errors='replace')
        if token in log:
            raise RuntimeError('credential leaked to retained server log')
        receipt = dict(passed=passed, server_sha256=hashlib.sha256(server.read_bytes()).hexdigest(),
                       fixture_records=2000, fixture_serialized_bytes=fixture_bytes, concurrent_requests=16,
                       statuses=dict(Counter(item['status'] for item in samples)), samples=samples, failures=failures,
                       scope='Real HTTP mixed list/detail admission burst and recovery; not RSS or log-soak qualification')
        if passed:
            receipt.update(recovery_ms=recovery_ms, fixture_readback_unchanged=True)
        (root / 'receipt.json').write_text(json.dumps(receipt, indent=2), encoding='utf8')
        print(json.dumps(receipt))
    return 0 if passed else 1


if __name__ == '__main__':
    raise SystemExit(main())
