"""Factory verification worker that invokes the qualified Go executable itself."""
from pathlib import Path
import argparse
import hashlib
import json
import sys
import uuid
sys.path.insert(0,str(Path(__file__).resolve().parent))
from live_go_proof import execute


def emit(kind,**data):
    print(json.dumps({'type':kind,**data}),flush=True)


def main():
    parser=argparse.ArgumentParser();parser.add_argument('--qualification',type=Path,required=True);parser.add_argument('--evidence-root',type=Path,required=True);args=parser.parse_args()
    request=json.load(sys.stdin);workspace=Path(request['workspace']).resolve()
    qualification=json.loads(args.qualification.read_text());binary=Path(qualification['binary'])
    assert qualification['passed'] and hashlib.sha256(binary.read_bytes()).hexdigest()==qualification['binary_sha256']
    assert all(hashlib.sha256((workspace/name).read_bytes()).hexdigest()==digest for name,digest in qualification['source'].items())
    output=args.evidence_root/('go-'+uuid.uuid4().hex[:12]);output.mkdir(parents=True)
    (workspace/'factory-go-input.txt').write_bytes(b'Factory Go worker proves its own runtime.\n')
    emit('started',worker_id=output.name,model='mercury-3')
    prompt=(request['prompt']+'\nUse read_file to read factory-go-input.txt. Write factory-go-proof.txt with EXACTLY the same bytes, including newline. Then complete. Never change any other files. No code changes or compilation: this is a file-action acceptance proof.')
    result=execute(binary,workspace,prompt,output/'native')
    emit('usage',input_tokens=sum(x.get('usage',{}).get('prompt_tokens',0) for x in result['provider_calls']),output_tokens=sum(x.get('usage',{}).get('completion_tokens',0) for x in result['provider_calls']))
    for kind in result.get('event_types',[]):
        if kind=='ActionExecuted':emit('tool_call',tool='Go file action',summary='Actual qualified Go binary; raw events retained')
    code=0 if result['passed'] else 1
    if code:emit('error',message='Go runtime verification failed; evidence retained',recoverable=False)
    emit('finished',exit_code=code)
    return code


if __name__=='__main__':raise SystemExit(main())
