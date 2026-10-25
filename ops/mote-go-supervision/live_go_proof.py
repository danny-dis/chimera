"""Real Mercury execution through a source-bound qualified Go worker binary."""
from pathlib import Path
import argparse
import hashlib
import importlib.util
import json
import os
import sys
import threading
import time
sys.path.insert(0,str(Path(__file__).resolve().parent))
from broker import MercuryBroker


def execute(binary,workspace,prompt,output):
    output.mkdir(parents=True,exist_ok=False)
    helper=Path('C:/Users/pc/Documents/projects/ghost-factory/.agent-work/mvc-20261021-0917-retry/control/bootstrap/windows_owned_process.py')
    assert hashlib.sha256(helper.read_bytes()).hexdigest()=='c39d3da02ab9202e216f64f5bf2ec3bc032062575c7d46d932771161b28119a8'
    sp=importlib.util.spec_from_file_location('real_go_owned',helper);mod=importlib.util.module_from_spec(sp);sp.loader.exec_module(mod)
    record={'harness':'qualified Go mote-worker','model':'mercury-3','passed':False,'started_at_unix':time.time(),
        'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest()}
    with MercuryBroker(max_requests=8,max_tokens=50000,completion_tokens=4096,action_schema=True,
        capture_root=output/'provider',reasoning_effort='low') as broker:
        manifest={'name':'real-go-qualification','workspace':str(workspace),
            'capabilities':['read_file','write_file','list_dir'],'max_iterations':8,'max_per_tool':4,
            'max_runtime_seconds':120,'command_timeout_seconds':5,'max_output_bytes':65536,
            'models':[{'provider':'openai-compatible','model':'mercury-3',
                'endpoint':broker.base_url+'/v1/chat/completions','auth_env':'MOTE_BROKER_TOKEN','timeout_seconds':95}]}
        m=output/'manifest.json';m.write_text(json.dumps(manifest,indent=2))
        env={k.upper():v for k,v in os.environ.items() if k.upper() in {'SYSTEMROOT','WINDIR','SYSTEMDRIVE','COMSPEC','PATH','PATHEXT','PROGRAMFILES','PROGRAMFILES(X86)','PROGRAMDATA'}}
        env.update(HOME=str(output),USERPROFILE=str(output),TEMP=str(output),TMP=str(output),TMPDIR=str(output),MOTE_BROKER_TOKEN=broker.token)
        child=None;chunks=[bytearray(),bytearray()];errors=[];threads=[]
        def drain(stream,buf):
            try:
                while True:
                    data=stream.read(65536)
                    if not data:break
                    if len(buf)+len(data)>4194304:raise RuntimeError('Output quota')
                    buf.extend(data.replace(broker.token.encode(),b'[REDACTED]'))
            except Exception as e:errors.append(type(e).__name__)
        try:
            child=mod.OwnedProcess([str(binary),'--jsonl',str(m),prompt],cwd=str(workspace),env=env)
            threads=[threading.Thread(target=drain,args=(st,chunks[i]),daemon=True) for i,st in enumerate([child.stdout,child.stderr])]
            for t in threads:t.start()
            record['exit_code']=child.wait(140)
        except Exception as e:record['error_type']=type(e).__name__
        finally:
            if child is not None:
                record['stop_ack']=child.terminate_tree(timeout_seconds=15) if child.poll() is None else True
                for t in threads:t.join(3)
                record['close_ack']=child.close(timeout_seconds=15)
            for t in threads:t.join(3)
            record.update(tokens=broker.tokens,requests=broker.requests,provider_calls=broker.records,read_errors=errors,readers_finished=not any(t.is_alive() for t in threads))
        (output/'events.ndjson').write_bytes(chunks[0]);(output/'stderr.log').write_bytes(chunks[1])
        try:
            events=[json.loads(line) for line in chunks[0].splitlines() if line.strip()]
            types=[e.get('type') for e in events];record['event_types']=types
            record['passed']=(record.get('exit_code')==0 and record.get('close_ack') and record.get('stop_ack') and not errors and record['readers_finished'] and 'RunCompleted' in types and 'Error' not in types and broker.requests>0)
        except Exception as e:record['event_parse_error']=type(e).__name__
    record['finished_at_unix']=time.time();(output/'receipt.json').write_text(json.dumps(record,indent=2))
    return record


if __name__=='__main__':
    parser=argparse.ArgumentParser();parser.add_argument('--receipt',type=Path,required=True);parser.add_argument('--source',type=Path,required=True);parser.add_argument('--output',type=Path,required=True);args=parser.parse_args()
    qualification=json.loads(args.receipt.read_text());binary=Path(qualification['binary'])
    assert qualification['passed'] and hashlib.sha256(binary.read_bytes()).hexdigest()==qualification['binary_sha256']
    assert all(hashlib.sha256((args.source/name).read_bytes()).hexdigest()==digest for name,digest in qualification['source'].items())
    workspace=args.output/'workspace';workspace.mkdir(parents=True,exist_ok=False)
    content='Live Go worker qualification: α / 你好\n'.encode();(workspace/'input.txt').write_bytes(content)
    result=execute(binary,workspace,'Read input.txt and write output.txt with EXACTLY the same content including UTF8 and trailing newline. Use actual tool observations, then complete. Do not use other files.',args.output/'run')
    result['exact_output']=(workspace/'output.txt').is_file() and (workspace/'output.txt').read_bytes()==content
    result['qualified']=result['passed'] and result['exact_output']
    (args.output/'qualification.json').write_text(json.dumps(result,indent=2));print(json.dumps({k:v for k,v in result.items() if k!='provider_calls'},indent=2));raise SystemExit(0 if result['qualified'] else 1)
