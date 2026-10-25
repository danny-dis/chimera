"""Prepare the next real native coding node from a fully accepted checkpoint."""
from pathlib import Path
import hashlib
import json
import shutil
from prepare import ROOT, prepare

s = json.loads((ROOT / 'product03/factory-state/state.json').read_text())
assert s['accepted'] is True
source = Path(s['current_repo'])
text = (ROOT / 'manifest-spec.md').read_text()
prepare('product04', source, text, ['internal/agent/manifest.go'])
c = ROOT / 'product04/control'
shutil.copyfile(ROOT / 'manifest_qa.go.txt', c / 'independent_manifest_test.go.txt')
shutil.copyfile(ROOT / 'independent_json_test.go.txt', c / 'independent_json_test.go.txt')
checker = (c / 'check_product.py').read_text()
checker = checker.replace("CONTROL / 'gate_support.py', CONTROL / 'independent_manifest_test.go.txt']}",
    "CONTROL / 'gate_support.py', CONTROL / 'independent_manifest_test.go.txt', CONTROL / 'independent_json_test.go.txt']}")
anchor = "        old_root = gate.ROOT\n"
assert checker.count(anchor) == 1
checker = checker.replace(anchor,
    "        (copy / 'internal/agent/independent_json_test.go').write_bytes(\n            (CONTROL / 'independent_json_test.go.txt').read_bytes())\n" + anchor)
(c / 'check_product.py').write_text(checker)
argv = json.loads((c / 'dispatch-command.json').read_text())
argv[argv.index('--worker-arg=instant')] = '--worker-arg=low'
(c / 'dispatch-command.json').write_text(json.dumps(argv, indent=2))
pins = {str(p.relative_to(c)): hashlib.sha256(p.read_bytes()).hexdigest()
        for p in c.rglob('*') if p.is_file() and p.name != 'frozen-inputs.json'}
(c / 'frozen-inputs.json').write_text(json.dumps(pins, indent=2))
print('Prepared manifest implementation with independently authored manifest + accepted JSON regressions')
