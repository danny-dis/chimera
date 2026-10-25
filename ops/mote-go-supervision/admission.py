"""Admission guard for this supervised mission, before any process or lock."""
from pathlib import Path
import hashlib
import json


def admit(root, generation, *, max_generations=12, max_tokens=500000):
    root, generation = Path(root).resolve(), Path(generation).resolve()
    if generation.parent != root or not generation.name.startswith('product'):
        raise ValueError('Generation outside approved mission')
    if (root / 'active-generation.json').exists():
        raise ValueError('Unresolved active generation')
    if any((generation / path).exists() for path in (
        'supervisor.json', 'factory-state/state.json', 'factory.stdout.log', 'factory.stderr.log')):
        raise ValueError('Generation has prior dispatch effects; never replay')
    previous = list(root.glob('product*/supervisor.json'))
    if len(previous) >= max_generations:
        raise ValueError('Generation cap exhausted')
    for path in previous:
        value = json.loads(path.read_text())
        if value.get('state') != 'completed' or value.get('close_ack') is not True:
            raise ValueError('Prior generation has unresolved process ownership')
    tokens = sum(json.loads(path.read_text()).get('tokens', 0)
                 for path in root.glob('product*/worker-logs/*/native/receipt.json'))
    if type(tokens) is not int or tokens >= max_tokens:
        raise ValueError('Mission token admission cap exhausted')
    control = generation / 'control'
    frozen = json.loads((control / 'frozen-inputs.json').read_text())
    for name, digest in frozen.items():
        target = (control / name).resolve()
        if not target.is_relative_to(control) or hashlib.sha256(target.read_bytes()).hexdigest() != digest:
            raise ValueError('Frozen dispatch input changed')
    return {'generations_before': len(previous), 'tokens_before': tokens}
