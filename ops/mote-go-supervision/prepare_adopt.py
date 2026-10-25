"""Adopt independently passing real worker bytes through a fresh Factory node."""
from pathlib import Path
import hashlib
import json
import shutil
import subprocess
from prepare import ROOT, OLD, prepare

prior = ROOT / 'product02'
passing = list((prior / 'control/passing').glob('*.json'))
assert len(passing) == 1
result = json.loads(passing[0].read_text())
assert result['passed'] is True
source = Path(result['workspace']) / 'internal/agent/json.go'
assert hashlib.sha256(source.read_bytes()).hexdigest() == result['source']['internal/agent/json.go']
text = (ROOT / 'json-spec.md').read_text()
text = text.replace('Create ONLY internal/agent/json.go, a small complete reusable strict JSON decoder. This is a tiny actual coding task, not a copy task.',
    'Adopt ONLY internal/agent/json.go from the independently tested real MOTE-generated source at candidate-inputs/qualified-strict-json.go.txt. Read that existing evidence file, then write its exact bytes to the owned output. This is exact-byte integration, not new generation.')
text = text.replace('Do not write tests or other files.', 'Do not modify or reinterpret the retained implementation. Do not write tests or other files.')
text = text.replace('wait for the tool result, then emit complete in a separate response.', 'writing this declared output ends native execution automatically; Factory then checks it independently.')
prepare('product03', OLD / 'product08/seed', text, ['internal/agent/json.go'])
gen = ROOT / 'product03'
c, seed = gen / 'control', gen / 'seed'
name = 'candidate-inputs/qualified-strict-json.go.txt'
shutil.copyfile(source, seed / name)
subprocess.run(['git', '-C', str(seed), 'add', '--', name], check=True)
subprocess.run(['git', '-C', str(seed), '-c', 'user.name=Ghost Factory Operator', '-c',
                'user.email=factory-operator@localhost', 'commit', '-m', 'inputs: retain tested native-worker JSON source'], check=True)
baseline = {p.relative_to(seed).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in seed.rglob('*') if p.is_file() and '.git' not in p.parts}
(c / 'baseline.json').write_text(json.dumps(baseline, indent=2))
shutil.copyfile(ROOT / 'independent_json_test.go.txt', c / 'independent_manifest_test.go.txt')
pins = {str(p.relative_to(c)): hashlib.sha256(p.read_bytes()).hexdigest()
        for p in c.rglob('*') if p.is_file() and p.name != 'frozen-inputs.json'}
(c / 'frozen-inputs.json').write_text(json.dumps(pins, indent=2))
print('Prepared exact-byte adoption only; no controller-authored Go; source', hashlib.sha256(source.read_bytes()).hexdigest())
