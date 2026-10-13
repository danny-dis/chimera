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
    args = parser.parse_args()
    request = json.load(sys.stdin)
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
    child = subprocess.Popen(command, cwd=workspace, env=env,
                             stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                             stderr=None, text=True, encoding='utf-8', errors='replace')
    text_seen = False
    error_seen = False
    for line in child.stdout:
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if not isinstance(event, dict):
            error_seen = True
            continue
        if event.get('type') == 'error':
            error_seen = True
        if event.get('type') == 'text':
            part = event.get('part')
            if isinstance(part, dict) and isinstance(part.get('text'), str):
                text_seen |= bool(part['text'].strip())
        # Do not relay prompts, tool arguments or model text into public evidence.
        if event.get('type') in ('step_start', 'step_finish'):
            print(json.dumps({'type': 'message', 'text': 'OpenCode ' + event['type']}), flush=True)
    status = child.wait()
    if status != 0 or error_seen or not text_seen:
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
