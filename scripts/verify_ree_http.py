"""Qualify authenticated local HTTP inspection/cancellation and exact restart read-back.

Requires an operator-provided current build receipt and pinned Node/REA. Never
installs, builds, retries a failed provider, or reuses a prior qualification root.
"""
import argparse
import hashlib
import http.client
import io
import json
import os
from pathlib import Path
import secrets
import shutil
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

from ree_qualification_support import capture_run, qualification_output, require_server_binary
from verify_ree import digest
from verify_ree_factory import require_build_provenance, tree

MAX_BODY = 8 * 1024 * 1024


def sha(data):
    return hashlib.sha256(data).hexdigest()


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def write_json(path, value):
    with Path(path).open('x', encoding='utf-8') as stream:
        json.dump(value, stream, indent=2, ensure_ascii=False)
        stream.flush()
        os.fsync(stream.fileno())


class ResponseCapture:
    """Bounded exact bodies (including errors); incomplete prefixes never parse.

    Each request has a unique body file, even transport failures with zero bytes.
    No request headers, bearer token, environment, or exception text is recorded.
    """
    def __init__(self, root, *, max_body=MAX_BODY, max_total=256 * 1024 * 1024,
                 max_responses=20000):
        require(0 < max_body <= MAX_BODY and max_total > 0 and max_responses > 0,
                'invalid capture quota')
        self.root = Path(root)
        self.root.mkdir(exist_ok=False)
        self.index = (self.root / 'index.jsonl').open('x', encoding='utf-8')
        self.sequence = 0
        self.total = 0
        self.max_body, self.max_total, self.max_responses = max_body, max_total, max_responses

    def capacity(self):
        require(self.sequence < self.max_responses and self.total < self.max_total,
                'HTTP capture quota exhausted')

    def retain(self, method, path, request_body, status, headers, stream, *,
               deadline=None, transport_error=None):
        self.capacity()
        self.sequence += 1
        name = f'{self.sequence:08d}.body'
        limit = min(self.max_body, self.max_total - self.total)
        body = bytearray()
        error = transport_error
        complete = False
        try:
            while error is None:
                if deadline is not None and time.perf_counter() >= deadline:
                    raise TimeoutError()
                # read1 avoids read(n)'s hidden partial loss on a slow socket.
                read = getattr(stream, 'read1', stream.read)
                chunk = read(min(65536, limit - len(body) + 1))
                if not chunk:
                    complete = True
                    break
                room = limit - len(body)
                body.extend(chunk[:room])
                if len(chunk) > room:
                    error = 'body_or_total_quota_exceeded'
        except http.client.IncompleteRead as exc:
            room = limit - len(body)
            body.extend(exc.partial[:room])
            error = 'IncompleteRead'
        except (OSError, urllib.error.URLError, http.client.HTTPException) as exc:
            error = type(exc).__name__
        content_length = next((v for k, v in headers.items() if k.lower() == 'content-length'), None)
        if complete and content_length is not None:
            if not str(content_length).isdigit() or int(content_length) != len(body):
                complete, error = False, 'content_length_mismatch'
        with (self.root / name).open('xb') as output:
            output.write(body)
            output.flush()
            os.fsync(output.fileno())
        self.total += len(body)
        row = {'sequence': self.sequence, 'method': method, 'path': path,
               'request_body_sha256': sha(request_body) if request_body is not None else None,
               'status': status,
               'headers': {k.lower(): v for k, v in headers.items()
                           if k.lower() in ('content-type', 'content-length', 'content-encoding')},
               'body_file': name, 'body_bytes': len(body), 'body_sha256': sha(body),
               'complete': complete, 'error': error}
        self.index.write(json.dumps(row, ensure_ascii=False) + '\n')
        self.index.flush()
        os.fsync(self.index.fileno())
        return row

    def body(self, row):
        require(row['body_file'] == f"{row['sequence']:08d}.body", 'response filename binding mismatch')
        path = self.root / row['body_file']
        require(path.stat().st_size <= self.max_body, 'response size binding mismatch')
        raw = path.read_bytes()
        require(len(raw) == row['body_bytes'] and sha(raw) == row['body_sha256'],
                'response body binding mismatch')
        return raw

    def parse(self, row):
        raw = self.body(row)
        require(row['complete'], 'incomplete HTTP response')
        return json.loads(raw)

    def bound_json(self, row, method, path, request_body, status, job_id=None):
        require((row['method'], row['path'], row['request_body_sha256'], row['status']) ==
                (method, path, sha(request_body) if request_body is not None else None, status),
                'HTTP request/status binding mismatch')
        value = self.parse(row)
        if job_id is not None:
            require(isinstance(value, dict) and value.get('id') == job_id, 'job identity binding mismatch')
        return value

    def verify_index(self):
        self.index.flush()
        rows = [json.loads(line) for line in (self.root / 'index.jsonl').read_text(encoding='utf-8').splitlines()]
        require(len(rows) == self.sequence, 'HTTP index count binding mismatch')
        total = 0
        for number, row in enumerate(rows, 1):
            require(row['sequence'] == number, 'HTTP sequence binding mismatch')
            total += len(self.body(row))
        require(total == self.total, 'HTTP total binding mismatch')
        return {'path': str(self.root / 'index.jsonl'), 'sha256': digest(self.root / 'index.jsonl'),
                'responses': len(rows), 'retained_body_bytes': total,
                'max_body_bytes': self.max_body, 'max_total_bytes': self.max_total,
                'max_responses': self.max_responses}

    def close(self):
        self.index.close()


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


class HttpClient:
    def __init__(self, base, token, capture):
        parsed = urllib.parse.urlsplit(base)
        require(parsed.scheme == 'http' and parsed.hostname == '127.0.0.1' and
                parsed.port and parsed.path == '' and not parsed.query and not parsed.fragment
                and parsed.username is None, 'HTTP must use explicit loopback port')
        self.base, self.token, self.capture = base, token, capture
        self.opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect())

    def request(self, method, path, data=None, *, auth=True, expected=200, job_id=None):
        require(path.startswith('/') and not path.startswith('//') and '?' not in path
                and '#' not in path and '\r' not in path and '\n' not in path,
                'invalid HTTP path')
        self.capture.capacity()
        body = None if data is None else json.dumps(data, separators=(',', ':'), ensure_ascii=False).encode('utf-8')
        headers = {'Content-Type': 'application/json', 'Accept-Encoding': 'identity'}
        if auth:
            headers['Authorization'] = 'Bearer ' + self.token
        request = urllib.request.Request(self.base + path, data=body, headers=headers, method=method)
        deadline = time.perf_counter() + 10
        try:
            try:
                response = self.opener.open(request, timeout=10)
            except urllib.error.HTTPError as exc:
                response = exc
        except (OSError, urllib.error.URLError, http.client.HTTPException) as exc:
            self.capture.retain(method, path, body, None, {}, io.BytesIO(), transport_error=type(exc).__name__)
            raise
        with response:
            row = self.capture.retain(method, path, body, response.code, response.headers, response, deadline=deadline)
        if expected is None:
            return row, self.capture.parse(row)
        return row, self.capture.bound_json(row, method, path, body, expected, job_id)


def generate_fixture(target):
    """Authored inert 160-module fixture; no ignored previous output dependency."""
    target.mkdir()
    (target / 'package.json').write_text('{"type":"module","private":true}', encoding='utf-8')
    for number in range(160):
        following = (number + 1) % 160
        text = f"import {{ value{following} }} from './module{following:03d}.js';\n"
        text += f'export const value{number} = {number};\n'
        text += '\n'.join(f'export function transform{number}_{i}(input) {{ return String(input).trim().slice(0, {i + 1}); }}' for i in range(12))
        (target / f'module{number:03d}.js').write_text(text + '\n', encoding='utf-8')


def validate_typed(job, state):
    require(job['status'] == ('succeeded' if state == 'complete' else 'cancelled'), 'unexpected job state')
    result = job.get('result') or {}
    require(result.get('kind') == 'static_inspection' and result.get('investigation_state') ==
            ('inspected' if state == 'complete' else 'cancelled') and result.get('runtime_verified') is False,
            'missing typed inspection result')
    forbidden = ('verdict', 'patch', 'branch', 'worktree', 'workspace', 'workspace_path', 'build')
    require(not any(key in result for key in forbidden), 'builder fields in inspection result')
    receipt = result['receipt']
    require(receipt['state'] == state and receipt['runtime_verified'] is False, 'inspection receipt state mismatch')
    if state == 'cancelled':
        require(receipt['report'] is None and receipt['evidence_id'] is None, 'cancelled result claims completed evidence')
    return receipt


def verify_receipt(cli, root, records, out, label, job, state):
    expected = validate_typed(job, state)
    command = [str(cli), 'ree', 'verify', job['id'], '--repo', str(records)]
    stdout, stderr = out / (label + '.stdout'), out / (label + '.stderr')
    result = capture_run(command, stdout, stderr, cwd=root, timeout=120)
    require(result.returncode == 0, 'CLI verify failed; retained stdout/stderr')
    receipt = json.loads(result.stdout)
    require(receipt == expected and receipt['investigation_id'] == job['id'], 'CLI/API receipt binding mismatch')
    evidence = Path(receipt['evidence_dir']).resolve()
    require(evidence.parent.samefile(records / '.ghost/runs'), 'evidence root mismatch')
    names = set()
    for item in receipt['artifacts']:
        name = item['name']
        require(name not in names and Path(name).name == name and name not in ('.', '..'), 'artifact name mismatch')
        names.add(name)
        path = evidence / name
        require(path.stat().st_size == item['bytes'] and digest(path) == item['sha256'], 'artifact hash mismatch')
    return {'command': command, 'cli_receipt_file': str(stdout), 'cli_receipt_file_sha256': digest(stdout),
            'stderr_sha256': digest(stderr), 'receipt': receipt}


class CancellationUnexercised(RuntimeError):
    pass


def main(argv=None):
    if sys.flags.optimize:
        raise RuntimeError('optimized Python execution is unsupported')
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('build-receipt', 'node', 'rea', 'output'):
        parser.add_argument('--' + name, required=True, type=Path)
    parser.add_argument('--deadline-ms', type=int, default=300000)
    args = parser.parse_args(argv)
    require(1 <= args.deadline_ms <= 300000, 'deadline must be in 1..300000 ms')
    root = Path(__file__).resolve().parents[1]
    suffix = '.exe' if os.name == 'nt' else ''
    cli = root / ('target/debug/ghost-cli' + suffix)
    server = root / ('target/debug/ghost-server' + suffix)
    binding = require_build_provenance(root, cli, args.build_receipt)
    build = json.loads(args.build_receipt.read_bytes())
    require_server_binary(root, server, args.build_receipt, build)
    out = qualification_output(root, args.output)
    node, rea = args.node.resolve(strict=True), args.rea.resolve(strict=True)
    require(node.is_file() and rea.is_file(), 'runtime and dispatcher must be files')
    try:
        import psutil
    except ImportError as exc:
        raise RuntimeError('psutil required for owned analysis observation; no provider started') from exc
    identity = {'script': str(Path(__file__).resolve()), 'script_sha256': digest(Path(__file__)),
                'python': sys.executable, 'python_version': sys.version,
                'argv': sys.argv if argv is None else [str(Path(__file__)), *argv],
                'build_receipt': binding, 'server_sha256': digest(server), 'cli_sha256': digest(cli),
                'node': str(node), 'node_sha256': digest(node), 'dispatcher': str(rea), 'dispatcher_sha256': digest(rea)}
    out.mkdir(exist_ok=False)
    write_json(out / 'identity.json', identity)
    targets = out / 'targets'
    targets.mkdir()
    shutil.copytree(root / 'examples/ree/search-app', targets / 'app')
    generate_fixture(targets / 'large')
    before = tree(targets)
    records = out / 'factory'
    records.mkdir()
    config = {'node': str(node), 'dispatcher': str(rea), 'allowed_root': str(targets), 'record_root': str(records),
              'expected_version': '6.4.0', 'deadline_ms': args.deadline_ms, 'stdout_bytes': 67108864,
              'stderr_bytes': 1048576, 'heap_mb': 1024, 'max_files': 4096, 'max_input_bytes': 67108864}
    config_path = out / 'server-ree.json'
    write_json(config_path, config)
    with socket.socket() as sock:
        sock.bind(('127.0.0.1', 0))
        port = sock.getsockname()[1]
    token = secrets.token_hex(32)
    env = os.environ.copy()
    env.update({'HOST': '127.0.0.1', 'PORT': str(port), 'GHOST_ALLOW_TRUSTED_LOCAL': '1',
                'GHOST_REE_CONFIG': str(config_path), 'GHOST_API_TOKEN': token,
                'JOB_STORE_ROOT': str(out / 'jobs'), 'WORKSPACE_ROOT': str(out / 'workspaces'),
                'GHOST_RUNS_DIR': str(out / 'builder-runs'), 'GHOST_MAX_CONCURRENT': '1', 'GHOST_MAX_QUEUED': '4'})
    capture = ResponseCapture(out / 'http')
    client = HttpClient(f'http://127.0.0.1:{port}', token, capture)
    process = None
    terminal = ('succeeded', 'failed', 'cancelled')
    commands = []

    def stop():
        nonlocal process
        if process is not None and process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=30)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=30)

    def start(label):
        nonlocal process
        with (out / (label + '.stdout')).open('xb') as stdout, (out / (label + '.stderr')).open('xb') as stderr:
            process = subprocess.Popen([str(server)], cwd=out, env=env, stdout=stdout, stderr=stderr)
        owner = psutil.Process(process.pid)
        command = {'label': label, 'command': [str(server)], 'cwd': str(out), 'pid': process.pid,
                   'create_time': owner.create_time(), 'host': '127.0.0.1', 'port': port}
        commands.append(command)
        write_json(out / (label + '.command.json'), command)
        end = time.perf_counter() + 60
        while time.perf_counter() < end:
            require(process.poll() is None, 'server exited; see retained diagnostics')
            try:
                row, _ = client.request('GET', '/health')
                return owner
            except (OSError, urllib.error.URLError):
                time.sleep(.15)
        raise RuntimeError('server readiness deadline')

    def get_job(job_id):
        return client.request('GET', '/api/v1/jobs/' + job_id, job_id=job_id)

    def poll(job_id, seconds, predicate):
        end = time.perf_counter() + seconds
        while time.perf_counter() < end:
            row, job = get_job(job_id)
            if predicate(job):
                return row, job
            time.sleep(.1)
        raise RuntimeError('job deadline: ' + job_id)

    def unexercised(job, reason):
        write_json(out / 'cancellation-unexercised.json', {'status': 'incomplete',
                   'operation': 'cancellation-unexercised', 'reason': reason, 'job': job})
        raise CancellationUnexercised(reason)

    try:
        owner = start('server1')
        body = {'type': 'inspect_static', 'input': {'target': 'app', 'trusted_local': True}}
        client.request('POST', '/api/v1/jobs', body, auth=False, expected=401)
        client.request('POST', '/api/v1/jobs', {'type': 'inspect_static', 'input': {
            'target': 'app', 'trusted_local': True, 'dispatcher': 'client-controlled'}}, expected=400)
        _, listing = client.request('GET', '/api/v1/jobs')
        require(listing == {'jobs': []}, 'admission failures created jobs')
        _, created = client.request('POST', '/api/v1/jobs', body, expected=201)
        completed_row, completed = poll(created['id'], 4 * args.deadline_ms / 1000 + 60,
                                        lambda job: job['status'] in terminal)
        completed_verify = verify_receipt(cli, root, records, out, 'completed-before', completed, 'complete')
        require(completed_verify['receipt']['report']['module_count'] == 2, 'authored fixture module count mismatch')
        write_json(out / 'completed-job.json', completed)
        _, created_cancel = client.request('POST', '/api/v1/jobs', {
            'type': 'inspect_static', 'input': {'target': 'large', 'trusted_local': True}}, expected=201)
        cancel_id = created_cancel['id']
        observed = None
        end = time.perf_counter() + 4 * args.deadline_ms / 1000 + 60
        while time.perf_counter() < end:
            _, current = get_job(cancel_id)
            if current['status'] == 'succeeded':
                unexercised(current, 'provider completed before active-analysis cancellation')
            require(current['status'] not in ('failed', 'cancelled'), 'inspection failed before cancellation')
            require(process.poll() is None and owner.create_time() == commands[0]['create_time'], 'owned server identity changed')
            for child in owner.children(recursive=True):
                try:
                    args_seen = child.cmdline()
                    if (Path(child.exe()).samefile(node) and str(rea) in args_seen
                            and 'analyze-javascript-application' in args_seen
                            and not any(flag in args_seen for flag in ('--help', '--version', '-h'))):
                        # A fresh identity/ancestry read avoids accepting a vanished/reused PID.
                        born = child.create_time()
                        if child.is_running() and child.create_time() == born and any(
                                ancestor.pid == owner.pid and ancestor.create_time() == owner.create_time()
                                for ancestor in child.parents()):
                            observed = {'pid': child.pid, 'create_time': born, 'executable': child.exe(),
                                        'command': args_seen, 'job_id': cancel_id, 'server_pid': owner.pid,
                                        'server_create_time': owner.create_time()}
                            break
                except (psutil.NoSuchProcess, psutil.AccessDenied, OSError):
                    continue
            if observed:
                break
            time.sleep(.05)
        if observed is None:
            unexercised(current, 'no owned live application-analysis process observed within deadline')
        write_json(out / 'observed-analysis-process.json', observed)
        cancel_row, _ = client.request('POST', '/api/v1/jobs/' + cancel_id + '/cancel', {}, expected=None)
        if cancel_row['status'] == 409:
            _, raced = get_job(cancel_id)
            if raced['status'] == 'succeeded':
                unexercised(raced, 'provider completed during cancellation coordination')
        require(cancel_row['status'] == 200, 'active-analysis cancellation rejected')
        cancelled_row, cancelled = poll(cancel_id, 120, lambda job:
            job['status'] == 'cancelled' and (job.get('result') or {}).get('receipt', {}).get('state') == 'cancelled')
        cancelled_verify = verify_receipt(cli, root, records, out, 'cancelled-before', cancelled, 'cancelled')
        # Persist the final typed result before stopping the server, not only CAS status.
        write_json(out / 'cancelled-job.json', cancelled)
        write_json(out / 'before-restart.json', {'completed': completed, 'cancelled': cancelled,
                   'completed_http_response': completed_row, 'cancelled_http_response': cancelled_row})
        stop()
        start('server2')
        checks = []
        for job, state, previous, pre_row in ((completed, 'complete', completed_verify, completed_row),
                                             (cancelled, 'cancelled', cancelled_verify, cancelled_row)):
            post_row, actual = get_job(job['id'])
            require(actual == job, 'whole durable job JSON changed after restart')
            verified = verify_receipt(cli, root, records, out, state + '-after', actual, state)
            require(verified['receipt'] == previous['receipt'] and
                    verified['cli_receipt_file_sha256'] == previous['cli_receipt_file_sha256'],
                    'CLI receipt changed after restart')
            checks.append({'job_id': job['id'], 'state': state, 'whole_json_equal': True,
                           'http_before': pre_row, 'http_after': post_row,
                           'cli_before': previous, 'cli_after': verified})
        require(tree(targets) == before, 'qualification targets changed')
        require(not (out / 'workspaces').exists() and not (out / 'builder-runs').exists(), 'inspection created builder workspace/runs')
        require_build_provenance(root, cli, args.build_receipt)
        require_server_binary(root, server, args.build_receipt, build)
        require(digest(server) == identity['server_sha256'] and digest(cli) == identity['cli_sha256']
                and digest(node) == identity['node_sha256'] and digest(rea) == identity['dispatcher_sha256']
                and digest(Path(__file__)) == identity['script_sha256'], 'qualification identity changed')
        result = {'status': 'passed', 'live_provider': True, 'identity': identity,
                  'commands': commands, 'observed_analysis': observed, 'restart_checks': checks,
                  'target_inventory': before, 'http_capture': capture.verify_index(),
                  'scope': 'Authenticated trusted-local static HTTP, observed owned Node application analysis before cancellation, '
                           'final typed completed/cancelled results and exact whole-JSON restart read-back with CLI/artifact hashes. '
                           'Raw HTTP body hashes are distinct from CLI receipt file hashes. '
                           'Not hostile-code isolation, all-descendant cleanup proof, resumed analysis or power-loss durability.'}
        write_json(out / 'qualification.json', result)
        print(json.dumps({'status': 'passed', 'qualification': str(out / 'qualification.json')}))
        return result
    except Exception as exc:
        write_json(out / 'failure.json', {'status': 'incomplete' if isinstance(exc, CancellationUnexercised) else 'failed',
                   'error_type': type(exc).__name__, 'live_provider_qualification_passed': False,
                   'identity': identity, 'commands': commands, 'http_capture': capture.verify_index()})
        raise
    finally:
        try:
            stop()
        finally:
            capture.close()


if __name__ == '__main__':
    main()
