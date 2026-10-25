"""Observed-token admission for every internal workflow worker."""
from pathlib import Path
import json


def admit_worker(evidence_root, limit=500000):
    evidence_root = Path(evidence_root).resolve()
    if evidence_root.name != 'worker-logs' or not evidence_root.parent.name.startswith('product'):
        raise ValueError('Unapproved worker evidence root')
    root = evidence_root.parent.parent
    tokens = 0
    for path in root.glob('product*/worker-logs/*/native/receipt.json'):
        value = json.loads(path.read_text()).get('tokens')
        if type(value) is not int or value < 0:
            raise ValueError('Unknown observed token accounting')
        tokens += value
    if tokens >= limit:
        raise ValueError('Observed mission token admission cap exhausted')
    return tokens
