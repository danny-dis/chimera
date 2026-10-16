"""Trusted-local deterministic fixture worker; no model inference or seeded defect.

Protocol: CustomRuntime stdin has prompt/workspace/permissions, stdout emits final.
Trace arguments are passed explicitly through repeated CLI --worker-arg values.
"""
import hashlib
import json
import os
from pathlib import Path
import sys
import time
import uuid

ROOT = Path(__file__).resolve().parents[2]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / 'scripts'))
from verify_workflow_app import git

NAMES = {'storage': 'storage.py', 'api': 'server.py', 'ui': 'index.html'}


def publish(path, value):
    temporary = path.with_suffix('.tmp')
    with temporary.open('x', encoding='utf-8') as stream:
        json.dump(value, stream, indent=2)
        stream.flush()
        os.fsync(stream.fileno())
    temporary.rename(path)


def main():
    if len(sys.argv) != 3:
        raise ValueError('usage: parallel_worker.py ABSOLUTE_TRACE_DIRECTORY RUN_TOKEN')
    trace = Path(sys.argv[1]).resolve(strict=True)
    token = sys.argv[2]
    raw = sys.stdin.read()
    request = json.loads(raw)
    root = Path(Path(request['workspace']).as_posix().removeprefix('//?/')).resolve(strict=True)
    if root != Path.cwd().resolve() or trace.is_relative_to(root):
        raise ValueError('workspace mismatch or trace inside candidate')
    prompt = request['prompt']
    selected = [node for node in NAMES if f'[{node}]' in prompt]
    if len(selected) != 1:
        raise ValueError('expected exactly one fixture node')
    node = selected[0]
    repair = 'Previous attempt failed tests' in prompt
    invocation = trace / f'{node}-{uuid.uuid4().hex}'
    invocation.mkdir(exist_ok=False)
    start = {
        'node': node, 'token': token, 'pid': os.getpid(), 'repair': repair,
        'workspace': str(root), 'base_commit': git(root, 'rev-parse', 'HEAD'),
        'tracked_files': git(root, 'ls-tree', '-r', '--name-only', 'HEAD').splitlines(),
        'git_status': git(root, 'status', '--porcelain'),
        'files_at_dispatch': {name: (root / name).exists() for name in NAMES.values()},
        'request_sha256': hashlib.sha256(raw.encode()).hexdigest(),
        'storage_sha256': hashlib.sha256((root / 'storage.py').read_bytes()).hexdigest()
        if (root / 'storage.py').is_file() else None,
        'clock': 'perf_counter_ns', 'start_ns': time.perf_counter_ns(),
    }
    publish(invocation / 'start.json', start)
    peer = None
    if node in ('api', 'ui') and not repair:
        other = 'ui' if node == 'api' else 'api'
        deadline = time.monotonic() + 25
        while peer is None:
            for path in sorted(trace.glob(f'{other}-*/start.json')):
                value = json.loads(path.read_text(encoding='utf-8'))
                if value['token'] == token and not value['repair']:
                    peer = {'path': str(path), 'pid': value['pid']}
                    break
            if time.monotonic() >= deadline:
                raise TimeoutError(f'no concurrent first-attempt {other} worker within 25s')
            if peer is None:
                time.sleep(0.025)
    source = (Path(__file__).parent / 'templates' / NAMES[node]).read_bytes()
    (root / NAMES[node]).write_bytes(source)
    publish(invocation / 'finish.json', {
        'node': node, 'token': token, 'pid': os.getpid(),
        'peer': peer, 'clock': 'perf_counter_ns', 'end_ns': time.perf_counter_ns(),
        'written_path': NAMES[node], 'written_sha256': hashlib.sha256(source).hexdigest(),
    })
    print(json.dumps({'type': 'final', 'message': 'Deterministic template written; independent Factory checks decide acceptance'}), flush=True)


if __name__ == '__main__':
    main()
