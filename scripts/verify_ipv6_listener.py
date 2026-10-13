"""Real server listener regression: bare/bracketed IPv6 and IPv4 loopback."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time


def check_host(server: Path, host: str) -> dict:
    connect_host = host.strip('[]')
    family = socket.AF_INET6 if ':' in connect_host else socket.AF_INET
    with socket.socket(family, socket.SOCK_STREAM) as reserve:
        reserve.bind((connect_host, 0))
        port = reserve.getsockname()[1]
    with tempfile.TemporaryDirectory(prefix='ghost-listener-') as temporary:
        root = Path(temporary)
        env = os.environ.copy()
        env.update(HOST=host, PORT=str(port), JOB_STORE_ROOT=str(root / 'jobs'),
                   WORKSPACE_ROOT=str(root / 'workspaces'), GHOST_RUNS_DIR=str(root / 'runs'),
                   GHOST_ALLOW_TRUSTED_LOCAL='0')
        env.pop('GHOST_API_TOKEN', None)
        with (root / 'server.log').open('w', encoding='utf-8') as log:
            child = subprocess.Popen([str(server)], cwd=root, env=env,
                                     stdin=subprocess.DEVNULL, stdout=log, stderr=log)
            try:
                deadline = time.monotonic() + 30
                while time.monotonic() < deadline:
                    if child.poll() is not None:
                        return {'host': host, 'pass': False, 'reason': 'server exited before serving health',
                                'exit': child.returncode, 'log': (root / 'server.log').read_text(errors='replace')}
                    try:
                        with socket.create_connection((connect_host, port), timeout=0.5) as connection:
                            connection.sendall(b'GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n')
                            response = bytearray()
                            while True:
                                chunk = connection.recv(4096)
                                if not chunk:
                                    break
                                response.extend(chunk)
                                if len(response) > 65536:
                                    raise ValueError('health response exceeded fixture limit')
                        header, body = bytes(response).split(b'\r\n\r\n', 1)
                        passed = b'200 OK' in header and json.loads(body)['status'] == 'ok'
                        return {'host': host, 'pass': passed, 'reason': 'real HTTP health response'}
                    except (OSError, ValueError, KeyError):
                        time.sleep(0.1)
                return {'host': host, 'pass': False, 'reason': 'health readiness deadline expired'}
            finally:
                if child.poll() is None:
                    child.kill()
                child.wait(timeout=10)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--server', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    checks = [check_host(args.server.resolve(), host) for host in ['::1', '[::1]', '127.0.0.1']]
    report = {'checks': checks, 'passed': sum(row['pass'] is True for row in checks), 'total': len(checks)}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, indent=2), encoding='utf-8')
    print(json.dumps(report, indent=2))
    return 0 if report['passed'] == report['total'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
