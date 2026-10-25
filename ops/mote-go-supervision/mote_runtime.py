"""Native MOTE execution through an authenticated fixed-target loopback broker."""
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import threading
import time
from broker import MercuryBroker

EXE = Path('C:/Users/pc/Documents/projects/ghost-factory/.agent-work/mote-reconstruction-20261018-0042/reference/mote.exe')
EXE_SHA = 'fcbaf70916a2ab065366b14cd6b6b7d39afc50a59626a41adc8b157d5a3bc92f'
HELPER = Path('C:/Users/pc/Documents/projects/ghost-factory/.agent-work/mvc-20261021-0917-retry/control/bootstrap/windows_owned_process.py')
HELPER_SHA = 'c39d3da02ab9202e216f64f5bf2ec3bc032062575c7d46d932771161b28119a8'


def run_mote(workspace, prompt, output, *, iterations=36, seconds=600,
             reasoning_effort='low', output_file=None):
    workspace, output = Path(workspace).resolve(), Path(output).resolve()
    output.mkdir(parents=True)
    assert hashlib.sha256(EXE.read_bytes()).hexdigest() == EXE_SHA
    assert hashlib.sha256(HELPER.read_bytes()).hexdigest() == HELPER_SHA
    spec = importlib.util.spec_from_file_location('qualified_mote_owned', HELPER)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    record = {'harness': 'MOTE 0.13.1', 'model': 'mercury-3',
              'workspace': str(workspace), 'executable_sha256': EXE_SHA,
              'started_at_unix': time.time(), 'passed': False}
    errors, threads = [], []
    child = None
    with MercuryBroker(max_requests=iterations, max_tokens=1000000, completion_tokens=32768,
                       action_schema=True, capture_root=output / 'provider',
                       reasoning_effort=reasoning_effort, write_target=output_file) as broker:
        manifest = {'name': 'factory-mercury-worker', 'workspace': str(workspace),
            'capabilities': ['read_file', 'write_file', 'list_dir'],
            'max_iterations': iterations, 'max_per_tool': iterations,
            'max_runtime_seconds': seconds, 'command_timeout_seconds': 5,
            'max_output_bytes': 1048576,
            'models': [{'provider': 'openai-compatible', 'model': 'mercury-3',
                        'endpoint': broker.base_url + '/v1/chat/completions',
                        'auth_env': 'MOTE_BROKER_TOKEN', 'timeout_seconds': 95}]}
        if output_file is not None:
            relative = Path(output_file)
            if not isinstance(output_file, str) or relative.is_absolute() or '..' in relative.parts:
                raise ValueError('Invalid terminal output path')
            manifest['output_file'] = output_file
        manifest_path = output / 'manifest.json'
        manifest_path.write_text(json.dumps(manifest, indent=2), encoding='utf-8')
        env = {k.upper(): v for k, v in os.environ.items() if k.upper() in {
            'SYSTEMROOT', 'WINDIR', 'SYSTEMDRIVE', 'COMSPEC', 'PATH', 'PATHEXT',
            'PROGRAMFILES', 'PROGRAMFILES(X86)', 'PROGRAMDATA'}}
        env.setdefault('SYSTEMROOT', 'C:/Windows')
        env.update(HOME=str(output), USERPROFILE=str(output), TEMP=str(output),
                   TMP=str(output), TMPDIR=str(output), MOTE_BROKER_TOKEN=broker.token)

        def drain(stream, destination):
            try:
                with destination.open('xb') as file:
                    size = 0
                    while True:
                        data = stream.read(65536)
                        if not data:
                            break
                        size += len(data)
                        if size > 8 * 1024 * 1024:
                            raise RuntimeError('MOTE event quota exceeded')
                        file.write(data.replace(broker.token.encode(), b'[REDACTED]'))
                        file.flush()
            except BaseException as error:
                errors.append(type(error).__name__)

        try:
            child = module.OwnedProcess([str(EXE), '--jsonl', str(manifest_path), prompt],
                                        cwd=str(workspace), env=env)
            record['pid'] = child.pid
            for stream, name in [(child.stdout, 'events.ndjson'), (child.stderr, 'stderr.log')]:
                thread = threading.Thread(target=drain, args=(stream, output / name), daemon=True)
                thread.start()
                threads.append(thread)
            record['exit_code'] = child.wait(seconds + 15)
        except BaseException as error:
            record['error_type'] = type(error).__name__
            record['error'] = str(error).replace(broker.token, '[REDACTED]')[:1000]
        finally:
            if child is not None:
                record['stop_ack'] = child.terminate_tree(timeout_seconds=15) if child.poll() is None else True
                for thread in threads:
                    thread.join(timeout=3)
                record['close_ack'] = child.close(timeout_seconds=15)
                for thread in threads:
                    thread.join(timeout=3)
                record['root_exit'] = child.poll()
            record['read_errors'] = errors
            record['readers_finished'] = not any(thread.is_alive() for thread in threads)
            record['requests'] = broker.requests
            record['tokens'] = broker.tokens
            record['provider_calls'] = broker.records
    path = output / 'events.ndjson'
    try:
        events = [json.loads(line) for line in path.read_bytes().splitlines() if line.strip()]
        record['event_types'] = [event.get('type') for event in events]
        record['events'] = events
        record['passed'] = (record.get('exit_code') == 0 and record.get('close_ack') is True
            and record.get('stop_ack') is True and record['readers_finished']
            and not errors and not any(e.get('type') == 'Error' for e in events)
            and broker.requests > 0)
    except Exception as error:
        record['event_parse_error'] = type(error).__name__
    record['finished_at_unix'] = time.time()
    (output / 'receipt.json').write_text(json.dumps(record, indent=2), encoding='utf-8')
    return record


if __name__ == '__main__':
    root = Path(__file__).resolve().parent / 'mote-live-preflight-v3'
    workspace = root / 'workspace'
    workspace.mkdir(parents=True)
    source = b'Factory MOTE Mercury live check\n'
    (workspace / 'input.txt').write_bytes(source)
    result = run_mote(workspace, 'Read input.txt then write output.txt with exactly the same content, '
                      'including its newline. Then complete. Do not use other files.',
                      root / 'worker', iterations=6, seconds=100)
    target = workspace / 'output.txt'
    result['exact_output'] = target.is_file() and target.read_bytes() == source
    result['qualified'] = result['passed'] and result['exact_output']
    (root / 'qualification.json').write_text(json.dumps(result, indent=2), encoding='utf-8')
    print(json.dumps(result, indent=2))
    raise SystemExit(0 if result['qualified'] else 1)
