"""Deterministic protocol fixture, NOT an AI coding worker or readiness proof."""
import json
from pathlib import Path
import sys


def main():
    request = json.load(sys.stdin)
    root = Path(request['workspace']).resolve(strict=True)
    if root != Path.cwd().resolve():
        raise ValueError('workspace mismatch')
    prompt = request['prompt']
    names = {'storage': 'storage.py', 'api': 'server.py', 'ui': 'index.html'}
    selected = [key for key in names if f'[{key}]' in prompt]
    if len(selected) != 1:
        raise ValueError('expected exactly one fixture node')
    node = selected[0]
    source = (Path(__file__).parent / 'templates' / names[node]).read_text(encoding='utf-8')
    # Seed a real API defect on the first attempt; the unchanged independent checker
    # must reject it and the canonical runner must request a bounded repair.
    if node == 'api' and 'Previous attempt failed tests' not in prompt:
        source = source.replace("self.reply(201, store.create(body['title']))", "self.reply(200, store.create(body['title']))")
    (root / names[node]).write_text(source, encoding='utf-8')
    print(json.dumps({'type': 'final', 'message': 'Fixture bytes written; factory decides acceptance'}), flush=True)


if __name__ == '__main__':
    main()