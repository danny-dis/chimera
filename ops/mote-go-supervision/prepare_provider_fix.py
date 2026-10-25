"""Precise provider correction with its complete real failed source in Context."""
from pathlib import Path
import hashlib
import json
import shutil
from prepare import ROOT, prepare

accepted=json.loads((ROOT/'product06/factory-state/state.json').read_text())
assert accepted['accepted'] is True
failed_state=json.loads((ROOT/'product07/factory-state/state.json').read_text())
assert failed_state['accepted'] is False and failed_state['nodes']['implementation']['status']=='failed'
failed=next((ROOT/'product07').glob('ghost-run-*/internal/agent/provider.go'))
text=(ROOT/'provider-spec.md').read_text()
extra=('\n- Precise prior failures to fix: the FULL provider.go below lacks Message and CompletionProvider declarations. BOTH MUST be defined IN provider.go; neither exists in another baseline file. Add the exact public API declared above. Existing helper signatures are parseValue(*json.Decoder) error, validAuthEnv(string) bool, validateEndpoint(string) error. Reuse parseValue; REMOVE duplicated scanJSONValue traversal. checkTopLevelJSON should call parseValue once then require EOF. Set maxResponseBytes to EXACT4<<20; read at most maxResponseBytes+1 and reject len>maxResponseBytes (not4MiB+2). Preserve generic diagnostic privacy and errors.Is context cancellation. No wrapping raw error text into Error() strings. Preserve already correct constructor/request/auth/client isolation behavior.\n')
text=text.replace('## Acceptance Criteria',extra+'\n- CURRENT REAL GENERATED PROVIDER SOURCE TO CORRECT (not original source):\n```go\n'+failed.read_text()+'\n```\n\n## Acceptance Criteria')
prepare('product08',Path(accepted['current_repo']),text,['internal/agent/provider.go'],ROOT/'check_slice.py')
c=ROOT/'product08/control'
# Prior source is evidence in the frozen Context only; Factory worker authors the corrected Go.
for p in (ROOT/'product07/control').glob('independent_*.go.txt'):
    shutil.copyfile(p,c/p.name)
argv=json.loads((c/'dispatch-command.json').read_text());argv[argv.index('--worker-arg=instant')]='--worker-arg=low'
(c/'dispatch-command.json').write_text(json.dumps(argv,indent=2))
pins={str(p.relative_to(c)):hashlib.sha256(p.read_bytes()).hexdigest() for p in c.rglob('*') if p.is_file() and p.name!='frozen-inputs.json'}
(c/'frozen-inputs.json').write_text(json.dumps(pins,indent=2))
print('Prepared exact provider correction: compiler errors, bounded-read and nonduplicated parser contracts retained')
