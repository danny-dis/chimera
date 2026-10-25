"""New protocol strategy: exact required-field schema, source supplied inline."""
from pathlib import Path
import hashlib
import json
import shutil
from prepare import ROOT, prepare

s=json.loads((ROOT/'product04/factory-state/state.json').read_text())
assert s['accepted'] is True
source=Path(s['current_repo'])
text=(ROOT/'product05/control/owned.md').read_text()
text=text.replace('Read existing manifest.go before changing it.', 'Read the exact existing manifest.go supplied inline below; DO NOT request any read/list tools in this WRITE-ONLY profile.')
text=text.replace('## Acceptance Criteria', '\n- Current exact existing manifest.go (approved generated replica source; not original MOTE source):\n```go\n'+(source/'internal/agent/manifest.go').read_text()+'\n```\n\n## Acceptance Criteria')
prepare('product06',source,text,['internal/agent/manifest.go'],ROOT/'check_slice.py')
c=ROOT/'product06/control'
b=json.loads((c/'baseline.json').read_text());b.pop('internal/agent/manifest.go');(c/'baseline.json').write_text(json.dumps(b,indent=2))
for p in (ROOT/'product05/control').glob('independent_*.go.txt'):
    shutil.copyfile(p,c/p.name)
argv=json.loads((c/'dispatch-command.json').read_text());argv[argv.index('--worker-arg=instant')]='--worker-arg=low'
(c/'dispatch-command.json').write_text(json.dumps(argv,indent=2))
pins={str(p.relative_to(c)):hashlib.sha256(p.read_bytes()).hexdigest() for p in c.rglob('*') if p.is_file() and p.name!='frozen-inputs.json'}
(c/'frozen-inputs.json').write_text(json.dumps(pins,indent=2))
print('Prepared new required-field write-only profile; prior failed product05 is preserved; no model-output repair')
