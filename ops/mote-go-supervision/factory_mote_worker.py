"""Factory custom-worker adapter; MOTE owns model/file actions, Factory acceptance."""
from pathlib import Path
import argparse
import hashlib
import json
import sys
import time
import uuid
from mote_runtime import run_mote


def emit(kind, **fields):
    print(json.dumps({'type': kind, **fields}), flush=True)


def prepare_workspace(workspace, owned):
    workspace = Path(workspace).resolve()
    existing, missing = [], []
    for name in owned:
        relative = Path(name)
        target = (workspace / relative).resolve()
        if relative.is_absolute() or '..' in relative.parts or not target.is_relative_to(workspace):
            raise ValueError('Invalid owned path')
    for name in owned:
        target = workspace / name
        target.parent.mkdir(parents=True, exist_ok=True)
        (existing if target.is_file() else missing).append(name)
    return existing, missing


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--evidence-root', type=Path, required=True)
    parser.add_argument('--owns', action='append', required=True)
    parser.add_argument('--seconds', type=int, default=600)
    parser.add_argument('--require-review', action='store_true')
    parser.add_argument('--reasoning-effort', choices=['instant', 'low', 'medium', 'high'], default='low')
    args = parser.parse_args()
    request = json.load(sys.stdin)
    workspace = Path(request['workspace']).resolve()
    if not workspace.is_dir() or not (workspace / '.git').exists():
        raise RuntimeError('Factory candidate checkout required')
    worker = 'mote-' + uuid.uuid4().hex[:12]
    output = args.evidence_root.resolve() / worker
    existing, missing = prepare_workspace(workspace, args.owns)
    prompt = (request['prompt'] + '\n\nEXPLICIT WORKER CONTRACT:\n'
        'You are the actual MOTE coding worker controlled by Ghost Factory. '
        'Implement the task by writing real complete source files, not a prose answer. '
        'You may change ONLY these exact relative paths: ' + json.dumps(args.owns) + '. '
        'Do not alter other sources, evaluators, Git configuration, credentials or project rules. '
        'The controller independently runs tests after you complete. No shell capability is granted; '
        'use read_file/write_file/list_dir only. Do not read original MOTE/SDK source or external files. '
        'Owned files that already exist and may be read: ' + json.dumps(existing) + '. '
        'NEW owned files, which DO NOT EXIST and must be created directly with write_file: '
        + json.dumps(missing) + '. Parent directories are already prepared. '
        'Never read a new/missing file or list an unknown directory: native MOTE treats '
        'missing-path tool errors as terminal. You may read go.mod if needed; do not '
        'perform broad reconnaissance. Write complete implementations directly, then complete. '
        'Do not claim tests you did not execute. Return exactly ONE compact JSON action object '
        'per response. Never emit multiple action objects, arrays, markdown or commentary. '
        'After writing ONE source file, wait for its actual tool result before choosing the next action. '
        'For a SINGLE owned file, writing that exact output file ends native execution immediately. '
        'Write its complete correct source once; do not plan later overwrites. '
        'For multiple owned files, finish with action complete after all writes are observed.')
    if len(args.owns) == 1:
        prompt += ('\nWRITE-ONLY PROFILE: Your context already supplies required current source/interfaces. '
                   'Return ONE write_file action for the sole owned path. No read_file or list_dir '
                   'is available in this constrained profile. All three action/path/content fields '
                   'are required; preserve complete valid JSON. The designated write ends native execution.')
    output.mkdir(parents=True)
    (output / 'request.json').write_text(json.dumps({'workspace': str(workspace),
        'prompt': prompt, 'owns': args.owns}, indent=2), encoding='utf-8')
    emit('started', worker_id=worker, model='mercury-3')
    started = time.monotonic()
    result = run_mote(workspace, prompt, output / 'native', seconds=args.seconds,
                      reasoning_effort=args.reasoning_effort,
                      iterations=4 if len(args.owns) == 1 else 12,
                      output_file=args.owns[0] if len(args.owns) == 1 else None)
    for event in result.get('events', []):
        if event.get('type') == 'ActionExecuted':
            emit('tool_call', tool=event.get('data', {}).get('capability', 'unknown'),
                 summary='Native MOTE action; raw evidence retained')
    emit('usage', input_tokens=sum(x.get('usage', {}).get('prompt_tokens', 0)
                                  for x in result.get('provider_calls', [])),
         output_tokens=sum(x.get('usage', {}).get('completion_tokens', 0)
                           for x in result.get('provider_calls', [])))
    code = 0 if result.get('passed') is True else 1
    if not code and args.require_review:
        pins = {name: hashlib.sha256((workspace / name).read_bytes()).hexdigest()
                for name in args.owns if (workspace / name).is_file()}
        (output / 'review-request.json').write_text(json.dumps({
            'workspace': str(workspace), 'files': pins, 'worker': worker,
            'scope': 'Review exact generated source before trusted-local tests'}, indent=2))
        emit('message', text='SOURCE_REVIEW_REQUIRED ' + str(output / 'review-request.json'))
        deadline = time.monotonic() + 360
        approved = False
        while time.monotonic() < deadline:
            approval_path = output / 'review-approval.json'
            if approval_path.exists():
                approval = json.loads(approval_path.read_text())
                current = {name: hashlib.sha256((workspace / name).read_bytes()).hexdigest()
                           for name in pins}
                approved = (approval.get('approved') is True and approval.get('files') == pins
                            and current == pins and set(pins) == set(args.owns))
                break
            time.sleep(1)
        code = 0 if approved else 1
    if code:
        emit('error', message='MOTE worker failed; inspect retained receipt', recoverable=False)
    emit('message', text='MOTE finished in %.2fs; Factory must independently verify candidate.'
         % (time.monotonic() - started))
    emit('finished', exit_code=code)
    return code


if __name__ == '__main__':
    raise SystemExit(main())
