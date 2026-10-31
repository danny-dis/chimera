"""OpenCode custom-protocol worker. Host-trusted, not a sandbox.

Run through Ghost's explicit custom worker interface. The factory, not this
adapter or model response, owns verification and acceptance.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--program', default='opencode')
    parser.add_argument('--model', default='opencode/longcat-2.5-preview-free')
    parser.add_argument('--free-only', action='store_true')
    parser.add_argument('--max-agent-steps', type=int)
    parser.add_argument('--frozen-free-profile', type=Path)
    parser.add_argument('--frozen-free-profile-sha256')
    args = parser.parse_args()
    if (bool(args.frozen_free_profile) != bool(args.frozen_free_profile_sha256)
            or args.frozen_free_profile is not None and not args.free_only):
        parser.error('Frozen profile requires --free-only, file and SHA-256 together')
    if args.max_agent_steps is not None and (
            not args.free_only or not 1 <= args.max_agent_steps <= 16):
        parser.error('--max-agent-steps requires --free-only and a value from 1 to 16')
    request = (json.loads(sys.stdin.buffer.read().decode('utf-8', 'strict'))
               if hasattr(sys.stdin, 'buffer') else json.load(sys.stdin))
    workspace = Path(request['workspace']).resolve(strict=True)
    if workspace != Path.cwd().resolve():
        raise ValueError('Workspace must match the factory working directory')
    prompt = request.get('prompt')
    if not isinstance(prompt, str) or not prompt.strip():
        raise ValueError('A nonblank factory prompt is required')
    program = shutil.which(args.program)
    if program is None:
        raise ValueError('Configured OpenCode executable is not on PATH')
    env = os.environ.copy()
    env['OPENCODE_CONFIG_CONTENT'] = json.dumps({'snapshot': False})
    env['PWD'] = workspace.as_posix()
    env['TERMINAL_CWD'] = str(workspace)
    if Path(program).suffix.lower() in {'.cmd', '.bat'}:
        print(json.dumps({'type': 'message', 'text': 'Use --program with the native OpenCode executable; batch launchers are unsupported.'}), flush=True)
        return 1
    command = [program, 'run', '--pure', '--format', 'json', '--model', args.model,
               '--dir', str(workspace),
               prompt + '\nDo not commit, push, change Git settings, access other directories, or alter verification inputs.']
    if args.free_only:
        sys.path.insert(0, str(Path(__file__).resolve().parent))
        try:
            from opencode_free_profile import free_profile
            if args.frozen_free_profile is not None:
                from opencode_frozen_profile import load_profile
        finally:
            del sys.path[0]
        steps = 8 if args.max_agent_steps is None else args.max_agent_steps
        if args.frozen_free_profile is not None:
            profile = load_profile(args.frozen_free_profile, args.frozen_free_profile_sha256,
                                   program, args.model, steps, workspace)
        else:
            profile = free_profile(program, args.model, steps, workspace, env)
        env['OPENCODE_CONFIG_CONTENT'] = json.dumps(profile)
        command[2:2] = ['--agent', 'build']
    child = subprocess.Popen(command, cwd=workspace, env=env,
                             stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                             stderr=None, text=True, encoding='utf-8', errors='replace')
    text_seen = False
    error_seen = False
    stopped = False
    for line in child.stdout:
        if not line.strip():
            continue
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            error_seen = True
            continue
        if not isinstance(event, dict):
            error_seen = True
            continue
        kind = event.get('type')
        part = event.get('part')
        if not isinstance(part, dict):
            part = {}
        if kind == 'error':
            error_seen = True
        if kind == 'step_start':
            text_seen = False
            stopped = False
        if kind == 'text' and isinstance(part.get('text'), str):
            text_seen |= bool(part['text'].strip())
            stopped = False
        if kind == 'step_finish':
            stopped = part.get('reason') == 'stop'
            if not stopped:
                text_seen = False
        # Keep progress without relaying prompts, arguments, output or model text.
        progress = None
        if kind in ('step_start', 'step_finish'):
            progress = 'OpenCode ' + kind
            usage = part.get('tokens')
            if kind == 'step_finish' and isinstance(usage, dict):
                numeric = {key: usage[key] for key in ('input', 'output', 'reasoning')
                           if type(usage.get(key)) is int and usage[key] >= 0}
                progress += ' usage=' + json.dumps(numeric, sort_keys=True)
        if kind == 'tool_use':
            tool = part.get('tool')
            state = part.get('state')
            tool_status = state.get('status') if isinstance(state, dict) else None
            if tool in {'read', 'write', 'edit', 'patch', 'apply_patch', 'bash', 'glob', 'grep', 'list', 'task', 'todowrite', 'todoread'} and tool_status in {'pending', 'running', 'completed', 'error'}:
                progress = 'OpenCode ' + tool + ' ' + tool_status
            if tool_status == 'error':
                progress = 'OpenCode tool reported error; verification still required'
            stopped = False
        if progress is not None:
            print(json.dumps({'type': 'message', 'text': progress}), flush=True)
    status = child.wait()
    if status != 0 or error_seen or not text_seen or not stopped:
        print(json.dumps({'type': 'message', 'text': 'OpenCode worker did not complete successfully'}), flush=True)
        return status if 0 < status < 256 else 1
    print(json.dumps({'type': 'final', 'message': 'Worker completed; factory verification is still required'}), flush=True)
    return 0


if __name__ == '__main__':
    try:
        sys.exit(main())
    except Exception as exc:
        print(json.dumps({'type': 'message', 'text': 'Worker adapter failed: ' + type(exc).__name__}), flush=True)
        sys.exit(1)