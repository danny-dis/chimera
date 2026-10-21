"""Independent exact-byte and identity binding for authored AI qualification."""
import hashlib
import json
from pathlib import Path
from ree_ai_worker import strict_json, validate_events
from verify_ree import digest

OBLIGATION_ID = 'inventory-ledger-v1'


def check(condition, message):
    if not condition:
        raise RuntimeError(message)


def read_bounded(path, limit):
    with Path(path).open('rb') as stream:
        raw = stream.read(limit + 1)
    check(len(raw) <= limit, 'retained artifact exceeds byte quota')
    return raw


def validate_scenario_inventory(data, *, obligation_id=OBLIGATION_ID, count=30):
    check(isinstance(data, dict) and data.get('schema') == 'ghost-ree-scenarios-v1', 'wrong scenario schema')
    rows = data.get('scenarios')
    check(isinstance(rows, list) and len(rows) == count, 'authored case inventory changed')
    check(all(isinstance(row, dict) and isinstance(row.get('id'), str) and bool(row['id'])
              and all(key in row for key in ['input', 'expected']) for row in rows), 'invalid authored scenario')
    check(len({row['id'] for row in rows}) == len(rows), 'duplicate scenario identity')
    check(all(row.get('obligation_id') == obligation_id for row in rows), 'scenario obligation binding mismatch')


def bind_scenarios(receipt, scenarios):
    rows = receipt.get('scenarios')
    check(isinstance(rows, list) and len(rows) == len(scenarios), 'comparison scenario count mismatch')
    for row, expected in zip(rows, scenarios):
        check(all(key in row and json.dumps(row[key], sort_keys=True, allow_nan=False) ==
                  json.dumps(expected[key], sort_keys=True, allow_nan=False)
                  for key in ['id', 'obligation_id', 'input', 'expected']),
              'comparison ordered scenario binding mismatch')


def bind_comparison(receipt, path, identity, scenarios):
    raw = read_bounded(path, 4 * 1024 * 1024)
    check(json.dumps(strict_json(raw), sort_keys=True, allow_nan=False) ==
          json.dumps(receipt, sort_keys=True, allow_nan=False),
          'persisted comparison differs from CLI stdout')
    returned = receipt.get('run_identity', {})
    check(set(returned) == set(identity), 'comparison identity fields mismatch')
    for name, expected in identity.items():
        try:
            same = isinstance(returned[name], str) and Path(returned[name]).samefile(Path(expected))
        except OSError:
            same = False
        check(same, 'comparison run identity mismatch: ' + name)
    bind_scenarios(receipt, scenarios)
    return {'path': str(Path(path).resolve()), 'sha256': hashlib.sha256(raw).hexdigest()}


def qualify_ai_receipt(logs, workspace, model, program_sha256, approved_statement):
    """Read independently; bind last model write to candidate bytes, not prose."""
    logs, workspace = Path(logs), Path(workspace).resolve(strict=True)
    blobs = {name: read_bounded(logs / name, 4 * 1024 * 1024)
             for name in ['worker.json', 'opencode.stdout', 'opencode.stderr', 'request.json']}
    hashes = {name: hashlib.sha256(raw).hexdigest() for name, raw in blobs.items()}
    report, request = strict_json(blobs['worker.json']), strict_json(blobs['request.json'])
    check(report['status'] == 'completed_not_accepted' and report['model'] == model
          and Path(report['workspace']).resolve() == workspace and Path(request['workspace']).resolve() == workspace,
          'model/workspace receipt binding mismatch')
    check(report['program_sha256'] == program_sha256 and report['request_sha256'] == hashes['request.json'],
          'model executable/request binding mismatch')
    check(report['prompt_sha256'] == hashlib.sha256(request['prompt'].encode()).hexdigest()
          and approved_statement in request['prompt'], 'approved contract/prompt binding mismatch')
    check(report['capture']['state'] == 'complete' and type(report['capture']['returncode']) is int
          and report['capture']['returncode'] == 0, 'model capture did not complete')
    for name in ['opencode.stdout', 'opencode.stderr']:
        check(report[name + '_sha256'] == hashes[name], 'exact model stream digest mismatch')
    events = validate_events(blobs['opencode.stdout'])
    check(events == report['events'], 'model event summary differs from exact stream')
    final_write = None
    for event in map(strict_json, blobs['opencode.stdout'].splitlines()):
        if event['type'] != 'tool_use':
            continue
        part = event['part']
        check(part.get('type') == 'tool', 'wrong tool part schema')
        tool, arguments = part['tool'], part['state'].get('input')
        check(isinstance(arguments, dict), 'missing model tool input')
        check(tool in {'read', 'write'}, 'only independently bound read/write tools qualified in this lane')
        value = arguments.get('filePath')
        check(isinstance(value, str) and bool(value), 'missing literal model tool path')
        path = Path(value)
        path = (path if path.is_absolute() else workspace / path).resolve()
        check(path == workspace or path.is_relative_to(workspace), 'model tool escaped candidate workspace')
        if tool == 'write':
            check(path == workspace / 'main.cjs' and isinstance(arguments.get('content'), str),
                  'model write outside the approved entry')
            final_write = arguments['content'].encode('utf-8')
    check(final_write is not None and read_bounded(workspace / 'main.cjs', 1024 * 1024) == final_write,
          'candidate does not match the exact final model write')
    return {'report': report, 'artifacts': hashes, 'candidate_sha256': hashlib.sha256(final_write).hexdigest()}
