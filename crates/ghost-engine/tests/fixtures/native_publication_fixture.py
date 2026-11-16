"""Synthetic local protocol fixture, NOT a controller or live GitHub proof."""
import hashlib
import json
from pathlib import Path
import sys

assert sys.dont_write_bytecode and sys.flags.isolated
options = dict(zip(sys.argv[1::2], sys.argv[2::2]))
raw = Path(options['--request']).read_bytes()
assert hashlib.sha256(raw).hexdigest() == options['--request-sha256']
request = json.loads(raw)
attempt = Path(request['attempt_dir'])
for name in ('native_state', 'native_final_stdout', 'native_final_stderr'):
    pin = request[name]
    data = Path(pin['path']).read_bytes()
    assert hashlib.sha256(data).hexdigest() == pin['sha256'] and len(data) == pin['byte_len']
assert json.loads(Path(request['native_state']['path']).read_bytes())['accepted'] is True
if options['--operation'] == 'verify':
    pin = json.loads(options['--qualification-pin'])
    data = Path(pin['path']).read_bytes()
    assert str(Path(pin['path'])) == str(attempt / 'qualification.json')
    assert hashlib.sha256(data).hexdigest() == pin['sha256'] and len(data) == pin['byte_len']
    print(json.dumps(dict(schema_version=1, passed=True, operation='verify',
                         source=request['source'], qualification=pin)))
else:
    with (attempt / 'published.once').open('x') as file:
        file.write('synthetic dispatch only')
    if MODE == 'refuse':
        raise SystemExit('synthetic helper refusal')
    with (attempt / 'qualification.json').open('x') as file:
        file.write('{"kind":"synthetic_fixture"}')
    evidence = dict(source=request['source'], target=request['target'], ref_name=request['ref_name'],
                    published=dict(commit='a' * 40, tree=request['source']['tree']),
                    api_actor_id=292583889, git_actor_id=292583889)
    evidence.update({name: True for name in ('source_only', 'source_unchanged', 'controls_unchanged',
                    'identity_preserved', 'defaults_preserved', 'owned_cleanup', 'remote_verified')})
    if MODE == 'wrong-target':
        evidence['target'] = 'zoey-bots/not-the-approved-target'
    packet = dict(schema_version=1, passed=True, unknown_effect=False, evidence=evidence)
    data = json.dumps(packet).encode()
    with Path(request['readback_path']).open('xb') as file:
        file.write(data)
    result = dict(packet, readback=dict(path=request['readback_path'],
                  sha256=hashlib.sha256(data).hexdigest(), byte_len=len(data)))
    print(json.dumps(result))
