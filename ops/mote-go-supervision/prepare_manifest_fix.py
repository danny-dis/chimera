"""Prepare exact manifest corrections with retained independent contract negatives."""
from pathlib import Path
import hashlib
import json
import shutil
from prepare import ROOT, prepare

s = json.loads((ROOT / 'product04/factory-state/state.json').read_text())
assert s['accepted'] is True
text = (ROOT / 'manifest-spec.md').read_text()
text = text.replace('Add ONLY internal/agent/manifest.go', 'Correct ONLY the EXISTING internal/agent/manifest.go')
text = text.replace('New manifest.go does not exist; write directly.', 'Read existing manifest.go before changing it. Preserve all public APIs and helper names, particularly validAuthEnv and validateEndpoint.')
text = text.replace('No tests authored by worker in this slice.', 'Fix the exact independently found defects: Name and Model containing ONLY whitespace currently pass; both must use TrimSpace nonblank validation. HTTPS hosts localhost.example.invalid and service.localhost must be accepted as valid HTTPS hosts; apply loopback restrictions ONLY to HTTP, not HTTPS. Remove unrequested hostname restrictions. Do not rewrite unrelated correct validation. No tests authored by worker in this slice.')
prepare('product05', Path(s['current_repo']), text, ['internal/agent/manifest.go'], ROOT / 'check_slice.py')
c = ROOT / 'product05/control'
b = json.loads((c / 'baseline.json').read_text())
b.pop('internal/agent/manifest.go')
(c / 'baseline.json').write_text(json.dumps(b, indent=2))
for src, dest in [('manifest_qa.go.txt','independent_manifest_test.go.txt'),
                  ('independent_json_test.go.txt','independent_json_test.go.txt'),
                  ('manifest_contract_extra.go.txt','independent_extra_test.go.txt')]:
    shutil.copyfile(ROOT / src, c / dest)
argv = json.loads((c / 'dispatch-command.json').read_text())
argv[argv.index('--worker-arg=instant')] = '--worker-arg=low'
(c / 'dispatch-command.json').write_text(json.dumps(argv, indent=2))
pins = {str(p.relative_to(c)): hashlib.sha256(p.read_bytes()).hexdigest()
        for p in c.rglob('*') if p.is_file() and p.name != 'frozen-inputs.json'}
(c / 'frozen-inputs.json').write_text(json.dumps(pins, indent=2))
print('Prepared owned manifest correction; unchanged prior suites plus independent contract negatives')
