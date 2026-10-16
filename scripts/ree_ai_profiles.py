"""Named authored fixtures and bounded seeded-repair policy, not auto-discovery."""
import json
from pathlib import Path
import re
import hashlib
from ree_ai_worker import strict_json
from ree_ai_qualification import read_bounded
from verify_ree import digest


def prepare_seeded_repair(profile, node, original, seed, run):
    """Execute exactly the public case before constructing authored repair feedback."""
    require(profile.get('repair') is True, 'explicit seeded repair profile required')
    public_path = profile['fixture'] / 'public.json'
    raw = read_bounded(public_path, 2048)
    public = strict_json(raw)
    require(isinstance(public, dict) and set(public) == {'input', 'expected'}, 'invalid public feedback fields')
    results = [run('public-' + name, [node, root / 'main.cjs', canonical(public['input'])], timeout=30)
               for name, root in [('original', original), ('seed', seed)]]
    require(all(result.returncode == 0 and result.stderr == b'' for result in results),
            'public program execution failed')
    feedback = public_repair_feedback(public, *[strict_json(result.stdout) for result in results])
    return feedback, {'public_feedback_only': True, 'public_case_sha256': hashlib.sha256(raw).hexdigest(),
                      'public_output_sha256': [hashlib.sha256(result.stdout).hexdigest() for result in results],
                      'seed_sha256': digest(seed / 'main.cjs')}


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':'), allow_nan=False)


def select_profile(root, name, repair):
    require(type(repair) is bool, 'repair selection must be explicit boolean')
    require(name in {'inventory', 'intervals'}, 'unknown authored fixture profile')
    require(not repair or name == 'intervals', 'seeded repair is qualified only for intervals')
    interval = name == 'intervals'
    return {'name': name, 'fixture': Path(root) / 'examples/ree' / ('ai-intervals' if interval else 'ai-reconstruction'),
            'obligation_id': 'interval-union-v1' if interval else 'inventory-ledger-v1',
            'cases': 36 if interval else 30, 'repair': repair,
            'smoke_input': {'intervals': [], 'query': [0, 1]} if interval else {'initial': [], 'ops': []},
            'wrong_program': ('process.stdout.write(JSON.stringify({ok:true,merged:[],covered:0}));\n' if interval else
                'process.stdout.write(JSON.stringify({ok:true,items:[],totals:{on_hand:0,reserved:0,available:0},applied:0}));\n')}


def public_repair_feedback(public, original_result, seed_result):
    """Forward only this separately authored public case, never hidden diagnostics."""
    require(isinstance(public, dict) and set(public) == {'input', 'expected'}, 'invalid public feedback fields')
    require(len(canonical(public).encode()) <= 2048, 'public feedback exceeds quota')
    require(canonical(original_result) == canonical(public['expected']), 'public oracle mismatch')
    require(canonical(seed_result) != canonical(public['expected']), 'seed must fail the public example')
    return ('One bounded repair attempt is authorized for the deliberately faulty main.cjs seed. '
            'Replace the entire main.cjs using the write tool; no other file changes. '
            'Only this public failure is supplied; protected cases are withheld. '
            'Public input=' + canonical(public['input']) + '; expected=' + canonical(public['expected']) +
            '; observed faulty seed=' + canonical(seed_result) + '.')


def repair_transition(before, after, seed_sha256, candidate_sha256, attempts):
    require(type(attempts) is int and attempts == 1, 'exactly one bounded repair attempt required')
    require(all(isinstance(value, str) and re.fullmatch('[0-9a-f]{64}', value)
                for value in [seed_sha256, candidate_sha256]) and seed_sha256 != candidate_sha256,
            'repair must change the bound seed bytes')
    for receipt, state in [(before, 'failed'), (after, 'passed')]:
        require(receipt.get('state') == state and receipt.get('integrity_verified') is True
                and receipt.get('general_equivalence') is False, 'repair comparison state/integrity mismatch')
        rows = receipt.get('scenarios')
        require(isinstance(rows, list) and bool(rows) and all(row.get('original_matches') is True for row in rows),
                'repair comparison has no valid original oracle')
    require(len(before['scenarios']) == len(after['scenarios']) and
            any(row.get('candidate_matches') is False for row in before['scenarios']) and
            all(row.get('candidate_matches') is True for row in after['scenarios']),
            'repair must reject seed and pass all protected cases')
    return {'mode': 'deliberately-faulty-seed-repair', 'attempts': attempts, 'attempt_limit': 1,
            'seed_sha256': seed_sha256, 'candidate_sha256': candidate_sha256,
            'seed_mismatches': sum(row.get('candidate_matches') is False for row in before['scenarios']),
            'self_generated_failure_recovery': False, 'hidden_feedback_forwarded': False}
