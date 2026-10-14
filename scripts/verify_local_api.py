"""Exercise real Ghost server/client binaries against disposable Git fixtures.

This is a deterministic integration probe, not a model-capability benchmark.
Artifacts are retained in --output. The probe never changes a user's repository.
"""
import argparse
import json
import os
from pathlib import Path
import secrets
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request


def free_port():
    with socket.socket() as sock:
        sock.bind(('127.0.0.1', 0))
        return sock.getsockname()[1]


def http(base, path, token=None, body=None):
    headers = {'Content-Type': 'application/json'}
    if token:
        headers['Authorization'] = 'Bearer ' + token
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(base + path, data=data, headers=headers)
    try:
        with urllib.request.urlopen(request, timeout=5) as response:
            return response.status, json.load(response)
    except urllib.error.HTTPError as exc:
        return exc.code, json.loads(exc.read())


def wait_health(base, child):
    deadline = time.monotonic() + 60
    while time.monotonic() < deadline:
        if child.poll() is not None:
            raise RuntimeError('Server exited before becoming ready')
        try:
            if http(base, '/health')[0] == 200:
                return
        except (OSError, urllib.error.URLError):
            pass
        time.sleep(0.1)
    raise TimeoutError('Server readiness exceeded 60 seconds')


def wait_job(base, token, job_id, statuses):
    deadline = time.monotonic() + 60
    while time.monotonic() < deadline:
        code, job = http(base, '/api/v1/jobs/' + job_id, token)
        if code != 200:
            raise RuntimeError('Job read failed: ' + str(code))
        if job['status'] in statuses:
            return job
        time.sleep(0.1)
    raise TimeoutError('Job failed to reach ' + repr(statuses))


def git(repo, *args):
    return subprocess.run(['git', '-C', str(repo), *args], capture_output=True,
                          text=True, check=True).stdout.strip()


def stop(child):
    if child.poll() is None:
        child.terminate()
        try:
            child.wait(timeout=15)
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait(timeout=10)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--server', type=Path, required=True)
    parser.add_argument('--cli', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    root = args.output.resolve()
    root.mkdir(parents=True, exist_ok=False)
    checks = []
    child = None
    log = None
    def check(name, condition):
        checks.append({'name': name, 'pass': bool(condition)})
        if not condition:
            raise AssertionError(name)
    try:
        repo = root / 'target'
        repo.mkdir()
        git(repo, 'init')
        git(repo, 'config', 'user.name', 'Ghost integration probe')
        git(repo, 'config', 'user.email', 'probe@localhost')
        git(repo, 'config', 'commit.gpgsign', 'false')
        git(repo, 'config', 'core.autocrlf', 'false')
        (repo / 'README.md').write_text('Integration fixture\n')
        git(repo, 'add', 'README.md')
        git(repo, 'commit', '-qm', 'fixture baseline')
        original_head = git(repo, 'rev-parse', 'HEAD')
        spec = root / 'spec.md'
        spec.write_text('# Spec: write greeting\n\n## Goal\nCreate greeting.txt.\n\n## Acceptance Criteria\n- [ ] greeting.txt contains hello\\n\n')
        worker = root / 'worker.py'
        worker.write_text("import json,sys,time\nfrom pathlib import Path\nr=json.load(sys.stdin)\nPath(r['workspace'], 'greeting.txt').write_text('hello\\n')\nif '--slow' in sys.argv: time.sleep(30)\nprint(json.dumps({'type':'final','message':'fixture worker complete'}))\n")
        token = secrets.token_urlsafe(24)
        port = free_port()
        base = 'http://127.0.0.1:' + str(port)
        env = os.environ.copy()
        env.update(HOST='127.0.0.1', PORT=str(port), JOB_STORE_ROOT=str(root / 'jobs'),
                   WORKSPACE_ROOT=str(root / 'workspaces'), GHOST_RUNS_DIR=str(root / 'runs'),
                   GHOST_API_TOKEN=token, GHOST_ALLOW_TRUSTED_LOCAL='1',
                   GHOST_MAX_CONCURRENT='1', GHOST_MAX_QUEUED='4')
        log = (root / 'server.log').open('wb')
        child = subprocess.Popen([str(args.server.resolve())], cwd=root, env=env,
                                 stdout=log, stderr=subprocess.STDOUT)
        wait_health(base, child)
        check('health live', http(base, '/health')[0] == 200)
        check('unauthenticated list rejected', http(base, '/api/v1/jobs')[0] == 401)
        check('wrong bearer rejected', http(base, '/api/v1/jobs', 'wrong-fixture-token')[0] == 401)
        check('authenticated list initially empty', http(base, '/api/v1/jobs', token)[1] == {'jobs': []})
        input_data = {'spec_path': str(spec), 'repo': str(repo),
                      'test_cmd': "python -c \"from pathlib import Path; assert Path('greeting.txt').read_text() == 'hello\\n'\"",
                      'runtime': 'custom:fixture', 'worker_program': sys.executable,
                      'worker_arg': [str(worker)], 'worker_timeout_secs': 45,
                      'allow_trusted_local': True}
        Path(str(spec) + '.checks.json').write_text(json.dumps({
            'schema_version': 1, 'policy_id': 'trusted-local-api-journey-v1',
            'checks': [{'criterion_id': 'criterion-1',
                        'criterion_text': 'greeting.txt contains hello\\n',
                        'evaluator_id': 'local-greeting-content-v1',
                        'command': input_data['test_cmd']}]
        }), encoding='utf-8')
        invalid = dict(input_data, allow_trusted_local=False)
        check('unacknowledged execution rejected', http(base, '/api/v1/jobs', token, {'type': 'generate', 'input': invalid})[0] == 400)
        invalid = dict(input_data, worker_arg=['good', 42])
        check('mixed worker argument types rejected', http(base, '/api/v1/jobs', token, {'type': 'generate', 'input': invalid})[0] == 400)
        invalid = dict(input_data, worker_timeout_secs='unbounded')
        check('wrong timeout type rejected', http(base, '/api/v1/jobs', token, {'type': 'generate', 'input': invalid})[0] == 400)
        check('invalid job id rejected', http(base, '/api/v1/jobs/not-a-uuid', token)[0] == 400)
        check('rejected inputs left no records', http(base, '/api/v1/jobs', token)[1] == {'jobs': []})
        code, created = http(base, '/api/v1/jobs', token, {'type': 'generate', 'input': input_data})
        check('job created by real HTTP', code == 201)
        job = wait_job(base, token, created['id'], {'succeeded', 'failed'})
        check('real worker and verifier succeeded', job['status'] == 'succeeded')
        result = job['result']
        check('terminal result contains pass', result['verdict'] == 'pass')
        check('run log exists', Path(result['run_log']).is_file())
        check('evidence exists', Path(result['evidence']).is_file())
        check('patch exists', Path(result['patch']).is_file())
        check('primary checkout unchanged', git(repo, 'rev-parse', 'HEAD') == original_head and git(repo, 'status', '--porcelain') == '')
        check('terminal cancellation rejected', http(base, '/api/v1/jobs/' + job['id'] + '/cancel', token, {})[0] == 409)
        cli_env = dict(env, GHOST_SERVER_URL=base)
        response = subprocess.run([str(args.cli.resolve()), 'job', 'get', job['id']], env=cli_env,
                                  capture_output=True, text=True, timeout=15)
        check('built CLI reads authenticated live job', response.returncode == 0 and json.loads(response.stdout)['id'] == job['id'])
        slow_input = dict(input_data, worker_arg=[str(worker), '--slow'])
        code, slow = http(base, '/api/v1/jobs', token, {'type': 'generate', 'input': slow_input})
        check('slow job admitted', code == 201)
        wait_job(base, token, slow['id'], {'running'})
        duplicate_env = dict(env, PORT=str(free_port()))
        duplicate = subprocess.Popen([str(args.server.resolve())], cwd=root, env=duplicate_env,
                                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            duplicate.wait(timeout=15)
            check('second scheduler authority refused', duplicate.returncode != 0)
        finally:
            stop(duplicate)
        check('duplicate startup did not corrupt live job', http(base, '/api/v1/jobs/' + slow['id'], token)[1]['status'] == 'running')
        code, cancelled = http(base, '/api/v1/jobs/' + slow['id'] + '/cancel', token, {})
        check('running cancellation accepted', code == 200 and cancelled['status'] == 'cancelled')
        time.sleep(0.5)
        check('cancelled record stays terminal', http(base, '/api/v1/jobs/' + slow['id'], token)[1]['status'] == 'cancelled')
        code, interrupted = http(base, '/api/v1/jobs', token, {'type': 'generate', 'input': slow_input})
        check('restart fixture admitted', code == 201)
        wait_job(base, token, interrupted['id'], {'running'})
        stop(child)
        child = subprocess.Popen([str(args.server.resolve())], cwd=root, env=env,
                                 stdout=log, stderr=subprocess.STDOUT)
        wait_health(base, child)
        reconciled = wait_job(base, token, interrupted['id'], {'failed'})
        check('restart interrupted job reconciled as failed', 'interrupt' in reconciled.get('error', '').lower())
        check('restart preserves successful evidence', http(base, '/api/v1/jobs/' + job['id'], token)[1]['result'] == result)
        check('restart preserves cancellation', http(base, '/api/v1/jobs/' + slow['id'], token)[1]['status'] == 'cancelled')
        response = subprocess.run([str(args.cli.resolve()), 'job', 'list'], env=cli_env,
                                  capture_output=True, text=True, timeout=15)
        check('built CLI lists persisted records after restart', response.returncode == 0 and len(json.loads(response.stdout)['jobs']) == 3)
    finally:
        if child is not None:
            stop(child)
        if log is not None:
            log.close()
        report = {'checks': checks, 'passed': sum(c['pass'] for c in checks),
                  'failed': sum(not c['pass'] for c in checks), 'total': len(checks),
                  'artifact_root': str(root), 'probe': 'real binaries; deterministic fixture worker, not an LLM benchmark'}
        (root / 'report.json').write_text(json.dumps(report, indent=2))
        print(json.dumps(report, indent=2))


if __name__ == '__main__':
    main()
