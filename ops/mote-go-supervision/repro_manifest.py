"""Exercise the independently found manifest defects without touching candidate."""
from pathlib import Path
import importlib.util
import json
import os
import shutil
from prepare import ROOT

c = ROOT / 'product05/control'
spec = importlib.util.spec_from_file_location('repro_gate', c / 'gate_support.py')
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)
seed = ROOT / 'product05/seed'
gate.ROOT = seed
before = gate.inventory()
output = ROOT / 'manifest-contract-red'
output.mkdir()
module = output / 'module'
for name in ['go.mod','internal/agent/json.go','internal/agent/manifest.go']:
    target = module / name
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(seed / name, target)
for name in ['independent_manifest_test.go.txt','independent_extra_test.go.txt']:
    shutil.copyfile(c / name, module / 'internal/agent' / name[:-4])
gate.ROOT = module
env = {k.upper():v for k,v in os.environ.items() if k.upper() in {'SYSTEMROOT','WINDIR','COMSPEC','PATH','PATHEXT','PROCESSOR_ARCHITECTURE','NUMBER_OF_PROCESSORS'}}
env.update(TEMP=str(output), TMP=str(output), TMPDIR=str(output), GOCACHE='C:/Users/pc/AppData/Local/go-build',
    GOMODCACHE='C:/Users/pc/go/pkg/mod', GOPATH='C:/Users/pc/go', GOMAXPROCS='1', GOFLAGS='-p=1',
    GOTOOLCHAIN='local', GOPROXY='off', GOSUMDB='off', GOTELEMETRY='off')
code, stdout, stderr = gate.call([gate.GO,'test','-json','./internal/agent','-run','^TestIndependentManifest(BlankNamesRejected|HTTPSHosts)$'],output/'red',env,timeout=240)
rows=[json.loads(x) for x in stdout.splitlines() if x.strip()]
failed=[x['Test'] for x in rows if x.get('Action')=='fail' and x.get('Test')]
assert code!=0 and any('BlankNamesRejected' in x for x in failed) and any('HTTPSHosts' in x for x in failed)
gate.ROOT=seed
assert gate.inventory()==before
(output/'receipt.json').write_text(json.dumps({'red_reproduced':True,'exit_code':code,'failed_tests':failed,'source':before},indent=2))
print('REPRODUCED manifest contract defects',len(failed),'named test/subtest failures',flush=True)
