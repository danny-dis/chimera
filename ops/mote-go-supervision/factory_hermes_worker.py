"""Actual Factory worker using the already-configured Codex OAuth account."""
from pathlib import Path
import argparse
import hashlib
import json
import os
import sys
import time
import uuid
os.environ.update(HERMES_HOME='C:/Users/pc/AppData/Local/hermes/profiles/charlie',
    HERMES_SAFE_MODE='1', HERMES_IGNORE_USER_CONFIG='1')
sys.path.insert(0,'C:/Users/pc/AppData/Local/hermes/hermes-agent')
import run_agent  # Bootstrap may relaunch; do this before consuming Factory stdin.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from factory_mote_worker import prepare_workspace, emit
from workflow_worker import select_owned
from worker_budget import admit_worker
from hermes_coder import run_coder


def review(output, workspace, owned):
    pins={owned:hashlib.sha256((workspace/owned).read_bytes()).hexdigest()}
    (output/'review-request.json').write_text(json.dumps({'workspace':str(workspace),
        'files':pins,'scope':'Exact generated source before trusted-local tests'},indent=2))
    emit('message',text='SOURCE_REVIEW_REQUIRED '+str(output/'review-request.json'))
    deadline=time.monotonic()+360
    while time.monotonic()<deadline:
        path=output/'review-approval.json'
        if path.exists():
            approval=json.loads(path.read_text())
            return (approval.get('approved') is True and approval.get('files')==pins and
                hashlib.sha256((workspace/owned).read_bytes()).hexdigest()==pins[owned])
        time.sleep(1)
    return False


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--scopes',type=Path,required=True)
    parser.add_argument('--evidence-root',type=Path,required=True)
    args=parser.parse_args()
    request=json.load(sys.stdin)
    workspace=Path(request['workspace']).resolve()
    owned=select_owned(request['prompt'],json.loads(args.scopes.read_text()))
    tokens=admit_worker(args.evidence_root)
    probe=json.loads((args.scopes.parent/'configured-probe.json').read_text())
    assert type(probe['tokens']) is int and tokens+probe['tokens']<500000
    assert (workspace/'.git').exists()
    prepare_workspace(workspace,[owned])
    output=args.evidence_root/('codex-'+uuid.uuid4().hex[:12])
    output.mkdir(parents=True)
    (output/'request.json').write_text(json.dumps({'workspace':str(workspace),
        'owns':[owned],'prompt':request['prompt']},indent=2))
    emit('started',worker_id=output.name,model='gpt-6.1-sol')
    result=run_coder(workspace,owned,request['prompt'],output/'native',seconds=240)
    emit('usage',input_tokens=result.get('prompt_tokens',0),output_tokens=result.get('completion_tokens',0))
    code=0 if result.get('passed') is True and (workspace/owned).is_file() else 1
    if not code:
        code=0 if review(output,workspace,owned) else 1
    if code: emit('error',message='Configured worker rejected; inspect retained evidence',recoverable=False)
    emit('finished',exit_code=code)
    return code


if __name__=='__main__': raise SystemExit(main())
