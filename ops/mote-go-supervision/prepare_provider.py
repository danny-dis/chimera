"""Freeze provider node after the exact manifest correction is accepted."""
from pathlib import Path
import hashlib
import json
import shutil
from prepare import ROOT, prepare

s = json.loads((ROOT / 'product06/factory-state/state.json').read_text())
assert s['accepted'] is True
prepare('product07', Path(s['current_repo']), (ROOT / 'provider-spec.md').read_text(),
        ['internal/agent/provider.go'], ROOT / 'check_slice.py')
c = ROOT / 'product07/control'
for src, dest in [('manifest_qa.go.txt','independent_manifest_test.go.txt'),
                  ('independent_json_test.go.txt','independent_json_test.go.txt'),
                  ('manifest_contract_extra.go.txt','independent_extra_test.go.txt'),
                  ('provider_qa.go.txt','independent_provider_test.go.txt')]:
    shutil.copyfile(ROOT / src, c / dest)
argv = json.loads((c / 'dispatch-command.json').read_text())
argv[argv.index('--worker-arg=instant')] = '--worker-arg=low'
(c / 'dispatch-command.json').write_text(json.dumps(argv, indent=2))
pins = {str(p.relative_to(c)): hashlib.sha256(p.read_bytes()).hexdigest()
        for p in c.rglob('*') if p.is_file() and p.name != 'frozen-inputs.json'}
(c / 'frozen-inputs.json').write_text(json.dumps(pins, indent=2))
print('Provider coding node prepared, cumulative independent checks frozen')
