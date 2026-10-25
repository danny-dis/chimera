"""Prepare text-only Factory acceptance of the already-built Go runtime."""
from pathlib import Path
import argparse
import hashlib
import json
import shutil
import subprocess
import sys


def main():
    p=argparse.ArgumentParser();p.add_argument('--receipt',type=Path,required=True);p.add_argument('--source',type=Path,required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args()
    root=Path(__file__).resolve().parent;receipt=json.loads(a.receipt.read_text());binary=Path(receipt['binary'])
    assert receipt['passed'] and hashlib.sha256(binary.read_bytes()).hexdigest()==receipt['binary_sha256']
    assert all(hashlib.sha256((a.source/n).read_bytes()).hexdigest()==h for n,h in receipt['source'].items())
    a.output.mkdir(parents=True,exist_ok=False);control=a.output/'control';control.mkdir();seed=a.output/'seed'
    subprocess.run(['git','clone','--local','--no-hardlinks',str(a.source),str(seed)],check=True)
    baseline={p.relative_to(seed).as_posix():hashlib.sha256(p.read_bytes()).hexdigest() for p in seed.rglob('*') if p.is_file() and '.git' not in p.parts}
    text='# Spec: actual Go runtime under Factory\n\n## Goal\nUse the qualified Go worker to read factory-go-input.txt and copy it to factory-go-proof.txt. This is text-only verification, NO Go code generation.\n\n## Context\nThe controller creates an owned synthetic input fixture. Only the real Go runtime may produce the output via real Mercury decisions. Do not modify code or other files.\n\n## Acceptance Criteria\n- [ ] Exact input/output bytes and all prior source hashes remain unchanged.\n'
    (control/'proof.md').write_text(text)
    checker=('from pathlib import Path\nimport hashlib,json\nr=Path.cwd()\nbase='+repr(baseline)+'\nexpected=b\'Factory Go worker proves its own runtime.\\n\'\n'
        "assert (r/'factory-go-input.txt').read_bytes()==expected\nassert (r/'factory-go-proof.txt').read_bytes()==expected\n"
        "assert all(hashlib.sha256((r/n).read_bytes()).hexdigest()==h for n,h in base.items())\n"
        "paths={p.relative_to(r).as_posix() for p in r.rglob('*') if p.is_file() and '.git' not in p.parts}\n"
        "assert paths==set(base)|{'factory-go-input.txt','factory-go-proof.txt'}\nprint('PASS actual Go Factory text acceptance')\n")
    (control/'check.py').write_text(checker)
    command='"'+sys.executable+'" -B "'+str(control/'check.py')+'"'
    (control/'proof.md.checks.json').write_text(json.dumps({'schema_version':1,'policy_id':'real-go-runtime-proof','checks':[{'criterion_id':'criterion-1','criterion_text':'Exact input/output bytes and all prior source hashes remain unchanged.','evaluator_id':'exact-bytes-and-source','command':command}]}))
    (control/'plan.json').write_text(json.dumps({'schema_version':1,'repair':{'max_repairs':0},'nodes':[{'id':'go-runtime','depends_on':[],'spec':'proof.md','test_command':command,'owns':['factory-go-input.txt','factory-go-proof.txt']}],'final_command':command}))
    op=control/'operator';op.mkdir()
    for name in ['factory_go_proof_worker.py','live_go_proof.py','broker.py','credential.py']:shutil.copyfile(root/name,op/name)
    shutil.copyfile(a.receipt,control/'qualified-binary.json')
    cli=json.loads((root/'product12/control/dispatch-command.json').read_text())[0]
    argv=[cli,'workflow','run','--plan',str(control/'plan.json'),'--repo',str(seed),'--state-dir',str(a.output/'factory-state'),'--worker-program',sys.executable,'--worker-arg='+str(op/'factory_go_proof_worker.py'),'--worker-arg=--qualification','--worker-arg='+str(control/'qualified-binary.json'),'--worker-arg=--evidence-root','--worker-arg='+str(a.output/'worker-logs'),'--allow-trusted-local','--max-workers','1','--worker-timeout-secs','180','--timeout-secs','60']
    (control/'dispatch-command.json').write_text(json.dumps(argv,indent=2))
    pins={p.relative_to(control).as_posix():hashlib.sha256(p.read_bytes()).hexdigest() for p in control.rglob('*') if p.is_file()}
    (control/'frozen-inputs.json').write_text(json.dumps(pins,indent=2))
    print('Prepared non-code Factory verification',a.output)


if __name__=='__main__':main()
