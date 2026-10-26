"""Authored task-tracker protocol fixture, not AI generation.

Write explicitly LF-encoded template bytes so raw app bytes agree with the Git
blob contract before acceptance, rather than weakening export admission later.
"""
import json
from pathlib import Path
import sys


def main():
    request = json.load(sys.stdin)
    root = Path(request['workspace']).resolve(strict=True)
    if root != Path.cwd().resolve():
        raise ValueError('workspace mismatch')
    names = {'storage': 'storage.py', 'api': 'server.py', 'ui': 'index.html'}
    selected = [key for key in names if '[' + key + ']' in request['prompt']]
    if len(selected) != 1:
        raise ValueError('one authored component required')
    node = selected[0]
    template = Path(__file__).resolve().parents[1] / 'task-tracker/templates' / names[node]
    source = template.read_text(encoding='utf-8')
    if node == 'api' and 'Previous attempt failed tests' not in request['prompt']:
        source = source.replace("self.reply(201, store.create(body['title']))", "self.reply(200, store.create(body['title']))")
    (root / names[node]).write_bytes(source.encode('utf-8'))
    print(json.dumps({'type': 'final', 'message': 'Authored fixture written; independent checks decide acceptance'}), flush=True)


if __name__ == '__main__':
    main()
