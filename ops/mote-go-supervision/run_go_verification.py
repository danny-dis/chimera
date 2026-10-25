"""Owned, frozen, text-only Factory verification; never starts new Go coding."""
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import sys
import threading
import time


def main():
    root=Path(__file__).resolve().parent;case=Path(sys.argv[1]).resolve();control=case/'control'
    assert case.parent==root and case.name.startswith('factory-go-verification')
    assert not (root/'active-generation.json').exists() and not (case/'supervisor.json').exists()
    for name,digest in json.loads((control/'frozen-inputs.json').read_text()).items():
        path=(control/name).resolve();assert path.is_relative_to(control) and hashlib.sha256(path.read_bytes()).hexdigest()==digest
    usage_files=list(root.glob('product*/worker-logs/*/native/receipt.json'))+[root/'codex-diagnostic/evidence/receipt.json']+list(root.glob('real-go-proof*/run/receipt.json'))+list(root.glob('factory-go-verification*/worker-logs/*/native/receipt.json'))
    counts=[json.loads(p.read_text())['tokens'] for p in usage_files]
    assert all(type(n) is int and n>=0 for n in counts) and sum(counts)<500000
    helper=Path('C:/Users/pc/Documents/projects/ghost-factory/.agent-work/mvc-20261021-0917-retry/control/bootstrap/windows_owned_process.py')
    assert hashlib.sha256(helper.read_bytes()).hexdigest()=='c39d3da02ab9202e216f64f5bf2ec3bc032062575c7d46d932771161b28119a8'
    sp=importlib.util.spec_from_file_location('go_verification_owner',helper);mod=importlib.util.module_from_spec(sp);sp.loader.exec_module(mod)
    argv=json.loads((control/'dispatch-command.json').read_text());record={'state':'running','kind':'text-only Go runtime acceptance','observed_tokens_before':sum(counts),'started_at_unix':time.time()}
    destination=case/'supervisor.json';destination.write_text(json.dumps(record,indent=2))
    child=None;threads=[];errors=[]
    def drain(stream,path):
        try:
            with path.open('xb') as out:
                total=0
                while True:
                    data=stream.read(65536)
                    if not data:break
                    total+=len(data)
                    if total>16777216:raise RuntimeError('Output quota')
                    out.write(data);out.flush()
        except Exception as e:errors.append(type(e).__name__)
    try:
        child=mod.OwnedProcess(argv,cwd=str(case),env=dict(os.environ));record['pid']=child.pid
        for stream,name in [(child.stdout,'factory.stdout.log'),(child.stderr,'factory.stderr.log')]:
            t=threading.Thread(target=drain,args=(stream,case/name),daemon=True);t.start();threads.append(t)
        record['exit_code']=child.wait(240)
    except Exception as e:record['error_type']=type(e).__name__
    finally:
        if child is not None:
            record['stop_ack']=child.terminate_tree(timeout_seconds=15) if child.poll() is None else True
            for t in threads:t.join(3)
            record['close_ack']=child.close(timeout_seconds=15)
        for t in threads:t.join(3)
        record.update(state='completed' if record.get('exit_code') is not None else 'unknown',read_errors=errors,readers_finished=not any(t.is_alive() for t in threads),finished_at_unix=time.time())
        destination.write_text(json.dumps(record,indent=2))
    print(json.dumps(record,indent=2));return record.get('exit_code',1)


if __name__=='__main__':raise SystemExit(main())
