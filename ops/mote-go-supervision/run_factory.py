"""Single-generation durable Factory supervision with retained job ownership."""
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import sys
import threading
import time
import psutil

MISSION = Path(__file__).resolve().parent
HELPER = Path('C:/Users/pc/Documents/projects/ghost-factory/.agent-work/mvc-20261021-0917-retry/control/bootstrap/windows_owned_process.py')


def main():
    from admission import admit
    generation = Path(sys.argv[1]).resolve()
    admission = admit(MISSION, generation)
    print('DISPATCH_ADMISSION', json.dumps(admission), flush=True)
    lock = MISSION / 'active-generation.json'
    with lock.open('x') as file:
        json.dump({'generation': str(generation), 'supervisor_pid': os.getpid(),
                   'supervisor_created': psutil.Process().create_time()}, file, indent=2)
    assert hashlib.sha256(HELPER.read_bytes()).hexdigest() == 'c39d3da02ab9202e216f64f5bf2ec3bc032062575c7d46d932771161b28119a8'
    spec = importlib.util.spec_from_file_location('factory_job_owner', HELPER)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    command = json.loads((generation / 'control/dispatch-command.json').read_text())
    child, threads, errors = None, [], []
    result = {'state': 'running', 'started_at_unix': time.time(), 'generation': str(generation)}
    result_path = generation / 'supervisor.json'
    result_path.write_text(json.dumps(result, indent=2))

    def drain(stream, path):
        try:
            with path.open('xb') as file:
                total = 0
                while True:
                    data = stream.read(65536)
                    if not data:
                        break
                    total += len(data)
                    if total > 16 * 1024 * 1024:
                        raise RuntimeError('Factory output quota')
                    file.write(data)
                    file.flush()
        except BaseException as error:
            errors.append(type(error).__name__)

    try:
        child = module.OwnedProcess(command, cwd=str(generation), env=dict(os.environ))
        result.update(pid=child.pid, process_created=psutil.Process(child.pid).create_time())
        result_path.write_text(json.dumps(result, indent=2))
        print('FACTORY_DISPATCHED', child.pid, generation, flush=True)
        for stream, name in [(child.stdout, 'factory.stdout.log'), (child.stderr, 'factory.stderr.log')]:
            thread = threading.Thread(target=drain, args=(stream, generation / name), daemon=True)
            thread.start()
            threads.append(thread)
        deadline = time.monotonic() + 3300
        announced = set()
        while child.poll() is None:
            if time.monotonic() > deadline:
                raise TimeoutError('Generation supervisor deadline')
            for path in (generation / 'worker-logs').glob('*/review-request.json'):
                if str(path) not in announced:
                    print('SOURCE_REVIEW_REQUIRED', path, flush=True)
                    announced.add(str(path))
            time.sleep(1)
        result['exit_code'] = child.wait(5)
    except BaseException as error:
        result['error'] = repr(error)
    finally:
        if child is not None:
            result['stop_ack'] = child.terminate_tree(timeout_seconds=20) if child.poll() is None else True
            for thread in threads:
                thread.join(timeout=3)
            result['close_ack'] = child.close(timeout_seconds=20)
            result['root_exit'] = child.poll()
        result['read_errors'] = errors
        result['readers_finished'] = not any(thread.is_alive() for thread in threads)
        result['state'] = 'completed' if result.get('exit_code') is not None else 'unknown'
        result['finished_at_unix'] = time.time()
        result_path.write_text(json.dumps(result, indent=2))
        if result['state'] == 'completed' and result.get('close_ack') is True:
            lock.unlink()
        print('FACTORY_TERMINAL', json.dumps(result), flush=True)
    return result.get('exit_code', 1)


if __name__ == '__main__':
    raise SystemExit(main())
