"""Enumerate independent Go fixture entrypoints and bind observed coverage."""
from pathlib import Path
import re


def fixture_contract(fixtures):
    names = []
    for fixture in fixtures:
        names.extend(re.findall(r'^func\s+(Test[A-Za-z0-9_]+)\s*\(', Path(fixture).read_text(encoding='utf-8'), re.M))
    if not names or len(names) != len(set(names)):
        raise ValueError('Missing or duplicate independent test entrypoints')
    names.sort()
    return names, '^(' + '|'.join(names) + ')$'


def verify_coverage(expected, rows):
    observed = {row['Test'] for row in rows if row.get('Action') in ('pass', 'skip')
                and row.get('Test') and '/' not in row['Test']}
    if set(expected) != observed:
        raise ValueError('Independent top-level coverage mismatch: ' + str(sorted(set(expected) ^ observed)))
