"""Opt-in OpenCode -> Ghost custom worker, for trusted authored prompts only.

No model prose is an acceptance verdict. This is NOT a hostile-code sandbox.
The caller must keep originals, evaluator and secrets outside the workspace.
"""
import json
import math
import os
import sys
import time
import threading
import subprocess
import argparse
import hashlib
import re
import psutil
from pathlib import Path

MAX_REQUEST_BYTES = 256 * 1024


def strict_json(raw):
    def pairs(items):
        result = {}
        for key, value in items:
            if key in result:
                raise ValueError("duplicate JSON key")
            result[key] = value
        return result

    def finite(value):
        result = float(value)
        if not math.isfinite(result):
            raise ValueError("nonfinite JSON number")
        return result

    def constant(value):
        raise ValueError("non-JSON constant: " + value)

    try:
        return json.loads(raw, object_pairs_hook=pairs, parse_constant=constant, parse_float=finite)
    except (UnicodeError, RecursionError, json.JSONDecodeError) as exc:
        raise ValueError("invalid strict JSON") from exc


def existing_absolute_dir(value):
    if not isinstance(value, str) or not Path(value).is_absolute():
        raise ValueError("directory must be absolute")
    try:
        result = Path(value).resolve(strict=True)
    except OSError as exc:
        raise ValueError("directory must exist") from exc
    if not result.is_dir():
        raise ValueError("not a directory")
    return result


def read_request(stream):
    raw = stream.read(MAX_REQUEST_BYTES + 1)
    if len(raw) > MAX_REQUEST_BYTES:
        raise ValueError("request byte limit exceeded")
    request = strict_json(raw)
    if not isinstance(request, dict):
        raise ValueError("WorkerRequest must be an object")
    workspace = existing_absolute_dir(request.get("workspace"))
    prompt = request.get("prompt")
    if not isinstance(prompt, str) or not prompt.strip() or "\x00" in prompt:
        raise ValueError("nonempty approved prompt required")
    request["workspace"] = str(workspace)
    return request


def validate_events(raw):
    """Admit complete local OpenCode JSONL, never an acceptance verdict."""
    if not raw or not raw.endswith(b'\n') or len(raw) > 4 * 1024 * 1024:
        raise ValueError('empty, incomplete or over-budget model events')
    session = None
    active = None
    text_seen = edit_seen = stopped = False
    cost = 0.0
    inputs = outputs = 0
    events = [strict_json(line) for line in raw.splitlines()]
    for event in events:
        if not isinstance(event, dict) or stopped:
            raise ValueError('unsupported event or late event after stop')
        kind, part = event.get('type'), event.get('part')
        if kind not in {'step_start', 'step_finish', 'text', 'tool_use', 'reasoning'} or not isinstance(part, dict):
            raise ValueError('error or unsupported model event')
        sid = event.get('sessionID')
        if not isinstance(sid, str) or not sid or sid != part.get('sessionID'):
            raise ValueError('event session binding missing')
        session = session or sid
        if sid != session or any(not isinstance(part.get(key), str) or not part[key] for key in ['messageID', 'id']):
            raise ValueError('mixed session or missing message binding')
        if kind == 'step_start':
            if active is not None or part.get('type') != 'step-start':
                raise ValueError('unmatched step start')
            active = part['messageID']
        elif active is None or active != part['messageID']:
            raise ValueError('unmatched event message')
        if kind == 'text':
            if part.get('type') != 'text' or not isinstance(part.get('text'), str) or not part['text'].strip() or not part.get('time', {}).get('end'):
                raise ValueError('unfinished model text')
            text_seen = True
        elif kind == 'tool_use':
            tool, state = part.get('tool'), part.get('state', {})
            if (part.get('type') != 'tool' or tool not in {'read', 'write', 'edit', 'apply_patch', 'patch', 'glob', 'grep'}
                    or not isinstance(state, dict) or state.get('status') != 'completed'
                    or not isinstance(state.get('input'), dict) or not state['input']
                    or not isinstance(state.get('output'), str)):
                raise ValueError('forbidden or failed model tool')
            if tool in {'read', 'write', 'edit'}:
                if not isinstance(state['input'].get('filePath'), str) or not state['input']['filePath']:
                    raise ValueError('literal file tool path required')
            if tool == 'write' and not isinstance(state['input'].get('content'), str):
                raise ValueError('complete write content required')
            edit_seen |= tool in {'write', 'edit', 'apply_patch', 'patch'}
        elif kind == 'step_finish':
            tokens = part.get('tokens', {})
            number = part.get('cost')
            if (part.get('type') != 'step-finish' or part.get('reason') not in {'stop', 'tool-calls'}
                    or type(number) not in (int, float) or not math.isfinite(number) or number < 0
                    or any(type(tokens.get(k)) is not int or tokens[k] < 0 for k in ['input', 'output'])):
                raise ValueError('invalid finish reason/cost/tokens')
            cost += number
            inputs += tokens['input']
            outputs += tokens['output']
            active = None
            stopped = part['reason'] == 'stop'
    if active is not None or not (stopped and text_seen and edit_seen):
        raise ValueError('missing completed text/edit/terminal step')
    return {'session_id': session, 'cost_usd': cost, 'input_tokens': inputs,
            'output_tokens': outputs, 'event_count': len(events)}


def capture_child(command, workspace, output, environment, *, timeout, limit=4 * 1024 * 1024):
    """Bound streams and sample tree RSS. Cleanup is best effort, not isolation."""
    started = time.monotonic()
    overflow = threading.Event()
    errors = []
    child = subprocess.Popen(command, cwd=workspace, env=environment, stdin=subprocess.DEVNULL,
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    def drain(source, path):
        try:
            used = 0
            with path.open('xb') as stream:
                while True:
                    chunk = source.read(4096)
                    if not chunk:
                        break
                    stream.write(chunk[:max(0, limit - used)])
                    used += len(chunk)
                    if used > limit:
                        overflow.set()
                        break
        except Exception as error:
            errors.append(str(error))
            overflow.set()
        finally:
            source.close()
    threads = [threading.Thread(target=drain, args=(source, output / name), daemon=True)
               for source, name in [(child.stdout, 'opencode.stdout'), (child.stderr, 'opencode.stderr')]]
    for thread in threads:
        thread.start()
    peak = 0
    state = 'complete'
    while child.poll() is None:
        try:
            root = psutil.Process(child.pid)
            processes = [root, *root.children(recursive=True)]
            peak = max(peak, sum(p.memory_info().rss for p in processes if p.is_running()))
        except (psutil.Error, OSError):
            pass
        if overflow.is_set() or time.monotonic() - started > timeout:
            state = 'overflow' if overflow.is_set() else 'timeout'
            try:
                for process in reversed(psutil.Process(child.pid).children(recursive=True)):
                    try:
                        process.kill()
                    except psutil.Error:
                        pass
            except psutil.Error:
                pass
            child.kill()
            break
        time.sleep(.1)
    child.wait(timeout=10)
    for thread in threads:
        thread.join(timeout=10)
    if any(t.is_alive() for t in threads) or errors:
        state = 'capture_failed'
    elif overflow.is_set():
        state = 'overflow'
    elif state == 'complete' and child.returncode != 0:
        state = 'nonzero'
    return {'state': state, 'returncode': child.returncode, 'seconds': round(time.monotonic() - started, 3),
            'sampled_peak_tree_rss_bytes': peak, 'rss_sample_interval_seconds': .1,
            'rss_limitations': 'Sampled sum RSS may double-count shared pages and miss between-sample peaks.',
            'capture_errors': errors, 'cleanup': 'best-effort-owned-processes-not-independently-verified'}


def worker_environment(output, workspace, config):
    """Keep Windows and XDG runtime caches out of the candidate, not a sandbox."""
    output = Path(output).resolve(strict=True)
    workspace = Path(workspace).resolve(strict=True)
    if output.is_relative_to(workspace) or workspace.is_relative_to(output):
        raise ValueError('runtime homes must be disjoint from the candidate')
    env = {key: os.environ[key] for key in ('SystemRoot', 'WINDIR', 'PATH', 'ComSpec') if key in os.environ}
    for key, folder in [('HOME', 'home'), ('USERPROFILE', 'home'), ('APPDATA', 'roaming'),
                        ('LOCALAPPDATA', 'local'), ('TEMP', 'tmp'), ('TMP', 'tmp'),
                        ('XDG_CONFIG_HOME', 'config'), ('XDG_DATA_HOME', 'data'),
                        ('XDG_CACHE_HOME', 'cache'), ('XDG_STATE_HOME', 'state')]:
        path = output / folder
        path.mkdir(exist_ok=True)
        env[key] = str(path)
    env.update(OPENCODE_CONFIG_CONTENT=json.dumps(config), OPENCODE_DISABLE_PROJECT_CONFIG='true',
               OPENCODE_DISABLE_CLAUDE_CODE='true', OPENCODE_DISABLE_EXTERNAL_SKILLS='true',
               OPENCODE_DISABLE_AUTOUPDATE='true', OPENCODE_DISABLE_DEFAULT_PLUGINS='true',
               PSModuleAnalysisCachePath=str(output / 'cache/PowerShellModuleAnalysisCache'),
               PWD=workspace.as_posix(), TERMINAL_CWD=str(workspace))
    return env


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--opencode', type=Path, required=True)
    parser.add_argument('--model', required=True)
    parser.add_argument('--receipt-dir', type=Path, required=True)
    parser.add_argument('--timeout-secs', type=int, default=600)
    parser.add_argument('--allow-authored-external-model', action='store_true')
    args = parser.parse_args()
    if not args.allow_authored_external_model or sys.flags.optimize:
        raise ValueError('explicit authored external model approval and nonoptimized Python required')
    if not re.fullmatch(r'opencode/[a-z0-9][a-z0-9.-]*-free', args.model) or not 1 <= args.timeout_secs <= 900:
        raise ValueError('explicit free model and bounded timeout required')
    request = read_request(sys.stdin.buffer)
    workspace = Path(request['workspace'])
    if workspace != Path.cwd().resolve():
        raise ValueError('workspace must match Factory cwd')
    receipts = existing_absolute_dir(str(args.receipt_dir))
    if receipts.is_relative_to(workspace) or workspace.is_relative_to(receipts):
        raise ValueError('model receipts must be outside the workspace')
    program = args.opencode
    if not program.is_absolute() or not program.is_file() or program.suffix.lower() in {'.cmd', '.bat'}:
        raise ValueError('explicit native OpenCode executable required')
    output = receipts / 'attempt'
    output.mkdir()  # exclusive; retries cannot overwrite a prior receipt
    request_bytes = json.dumps(request, ensure_ascii=False).encode('utf-8')
    (output / 'request.json').write_bytes(request_bytes)
    report = {'status': 'failed', 'model': args.model, 'workspace': str(workspace),
              'program_sha256': hashlib.sha256(program.read_bytes()).hexdigest(),
              'request_sha256': hashlib.sha256(request_bytes).hexdigest(),
              'prompt_sha256': hashlib.sha256(request['prompt'].encode()).hexdigest(),
              'limitations': 'Agent permissions are not a sandbox or signed model attestation.'}
    try:
        permissions = {'*': 'deny', 'read': 'allow', 'edit': 'allow', 'glob': 'allow', 'grep': 'allow',
                       'external_directory': 'deny', 'bash': 'deny', 'task': 'deny', 'webfetch': 'deny', 'websearch': 'deny'}
        config = {'snapshot': False, 'share': 'disabled', 'autoupdate': False, 'enabled_providers': ['opencode'],
                  'permission': permissions, 'agent': {'ree-build': {'mode': 'primary', 'permission': permissions}},
                  'default_agent': 'ree-build', 'mcp': {}, 'instructions': []}
        env = worker_environment(output, workspace, config)
        command = [str(program), 'run', request['prompt'], '--pure', '--format', 'json', '--model', args.model,
                   '--agent', 'ree-build', '--dir', str(workspace)]
        report['config'] = config
        report['environment_keys'] = sorted(env)
        report['capture'] = capture_child(command, workspace, output, env, timeout=args.timeout_secs)
        streams = {name: (output / name).read_bytes() for name in ['opencode.stdout', 'opencode.stderr']}
        for name, raw in streams.items():
            report[name + '_sha256'] = hashlib.sha256(raw).hexdigest()
        if report['capture']['state'] != 'complete':
            raise ValueError('model invocation failed; exact diagnostics retained')
        report['events'] = validate_events(streams['opencode.stdout'])
        report['status'] = 'completed_not_accepted'
    except Exception as error:
        report['error'] = type(error).__name__ + ': ' + str(error)
        raise
    finally:
        (output / 'worker.json').write_text(json.dumps(report, indent=2), encoding='utf-8')
    print(json.dumps({'type': 'final', 'message': 'AI builder finished; independent Factory comparison required.'}), flush=True)


if __name__ == '__main__':
    try:
        main()
    except Exception as error:
        print('REE AI worker failed: ' + str(error), file=sys.stderr)
        sys.exit(1)
