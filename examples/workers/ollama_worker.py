"""Explicit local Ollama file worker; Factory independently checks all output."""
import argparse
import json
from pathlib import Path, PurePosixPath
import re
import sys

from ollama_local import LIMIT, LocalOllama, decode_json


def approved_path(workspace, name):
    if not isinstance(name, str) or not name or len(name) > 240:
        raise ValueError('Invalid file path')
    parts = PurePosixPath(name).parts
    if (not parts or '/'.join(parts) != name or name.startswith('/')
            or any(part in ('.', '..') or part.startswith('.')
                   or not re.fullmatch(r'[A-Za-z0-9_-][A-Za-z0-9_.-]*', part)
                   or part.endswith('.')
                   or part.split('.')[0].upper() in {
                       'CON', 'PRN', 'AUX', 'NUL',
                       *(f'COM{i}' for i in range(1, 10)),
                       *(f'LPT{i}' for i in range(1, 10))} for part in parts)):
        raise ValueError('Unsafe file path')
    target = workspace
    for part in parts:
        target = target / part
        if target.is_symlink() or (target.exists() and target.resolve() != target):
            raise ValueError('Linked file paths are forbidden')
    if target.exists() and (not target.is_file() or target.stat().st_nlink != 1):
        raise ValueError('Target must be an unlinked regular file')
    return target


def prepare_files(workspace, names):
    if not names or len(names) > 16 or len(set(n.lower() for n in names)) != len(names):
        raise ValueError('Supply 1..16 unique approved files')
    context = {}
    total = 0
    for name in names:
        target = approved_path(workspace, name)
        if target.exists():
            with target.open('rb') as stream:
                data = stream.read(LIMIT + 1)
            total += len(data)
            if total > LIMIT // 2:
                raise ValueError('File context exceeds limit')
            context[name] = data.decode('utf-8')
        else:
            context[name] = None
    return context


def apply_files(workspace, content, allowed):
    document = decode_json(content)
    if not isinstance(document, dict) or set(document) != {'files'}:
        raise ValueError('Expected only a files object')
    files = document['files']
    if not isinstance(files, dict) or not files or not set(files).issubset(allowed):
        raise ValueError('Model returned unapproved or empty files')
    validated = []
    for name, text in files.items():
        if not isinstance(text, str):
            raise ValueError('File contents must be strings')
        validated.append((approved_path(workspace, name), text.encode('utf-8')))
    if sum(len(data) for _, data in validated) > LIMIT // 2:
        raise ValueError('Output files exceed limit')
    for target, data in validated:
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)


def run_worker(args, request):
    workspace = Path(request['workspace']).resolve(strict=True)
    if workspace != Path.cwd().resolve():
        raise ValueError('Workspace must match the Factory cwd')
    prompt = request.get('prompt')
    if not isinstance(prompt, str) or not prompt.strip() or len(prompt.encode('utf-8')) > LIMIT // 4:
        raise ValueError('A bounded nonblank prompt is required')
    permissions = request.get('permissions', {})
    if not {'write', 'edit'}.intersection(permissions.get('allowed_tools', [])):
        raise ValueError('Worker request must authorize file writes')
    if request.get('model') not in (None, args.model):
        raise ValueError('Factory and operator model identities disagree')
    context = prepare_files(workspace, args.files)
    client = LocalOllama(args.endpoint, args.timeout_secs)
    identity = client.identity(args.model, args.expected_digest)
    response = client.request('/api/chat', {
        'model': args.model, 'stream': False, 'format': 'json',
        'options': {'temperature': 0, 'num_predict': 8192},
        'messages': [
            {'role': 'system', 'content': 'Return only a JSON object {"files":{"approved/path":"complete UTF-8 file contents"}}. Never execute commands. Only return approved paths. Factory independently verifies the files.'},
            {'role': 'user', 'content': json.dumps({'task': prompt, 'approved_files': context})}]})
    if (response.get('model') != args.model or response.get('done') is not True
            or response.get('done_reason') != 'stop'):
        raise ValueError('Model identity changed or generation did not finish normally')
    message = response.get('message')
    if not isinstance(message, dict) or not isinstance(message.get('content'), str):
        raise ValueError('Missing generated file content')
    client.identity(args.model, identity['digest'])
    apply_files(workspace, message['content'], context)
    print(json.dumps({'type': 'tool_call', 'tool': 'write',
                      'summary': 'Applied approved local-model file output'}), flush=True)
    print(json.dumps({'type': 'final', 'message': 'Local worker finished; independent Factory acceptance is required'}), flush=True)
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--endpoint', required=True)
    parser.add_argument('--model', required=True)
    parser.add_argument('--expected-digest', required=True)
    parser.add_argument('--file', action='append', dest='files', required=True)
    parser.add_argument('--timeout-secs', type=int, default=60)
    args = parser.parse_args()
    raw = sys.stdin.buffer.read(LIMIT + 1)
    if len(raw) > LIMIT:
        raise ValueError('Worker request exceeds limit')
    return run_worker(args, decode_json(raw))


if __name__ == '__main__':
    try:
        raise SystemExit(main())
    except Exception as error:
        print(json.dumps({'type': 'error', 'message': 'Local worker failed: ' + type(error).__name__,
                          'recoverable': False}), flush=True)
        raise SystemExit(1)
