"""Fresh finite correction with explicit diagnostics, unchanged independent tests."""
from pathlib import Path
import hashlib
import json
import shutil
from prepare import ROOT, OLD, prepare

text = (ROOT / 'json-spec.md').read_text()
anchor = '- This slice ONLY implements reusable JSON admission'
extra = ('- Retained prior generated code FAILED: bytes and io imports were missing; duplicate detection consumed array values twice; errors included raw key/input values. Implement a simpler correct recursive VALUE parser, not a loop over an entire stream. It takes ONE token; for an object use decoder.More(), read each key, check a local set, recursively parse exactly its value, then consume its closing token. For an array use More() and recursively parse each value, then consume its closing token. Primitive tokens finish one value. The caller parses exactly ONE root value then requires EOF. This avoids skipping keys/elements and handles empty/nested arrays/objects. Import every package used; include bytes, io and unicode/utf8 as needed. Never concatenate parser errors or input keys into diagnostics. All errors must be short constant messages.\n')
text = text.replace(anchor, extra + anchor)
prepare('product02', OLD / 'product08/seed', text, ['internal/agent/json.go'])
c = ROOT / 'product02/control'
shutil.copyfile(ROOT / 'independent_json_test.go.txt', c / 'independent_manifest_test.go.txt')
argv = json.loads((c / 'dispatch-command.json').read_text())
argv[argv.index('--worker-arg=instant')] = '--worker-arg=low'
(c / 'dispatch-command.json').write_text(json.dumps(argv, indent=2))
pins = {str(p.relative_to(c)): hashlib.sha256(p.read_bytes()).hexdigest()
        for p in c.rglob('*') if p.is_file() and p.name != 'frozen-inputs.json'}
(c / 'frozen-inputs.json').write_text(json.dumps(pins, indent=2))
print('Fresh corrected task prepared; low reasoning; original tests unchanged')
