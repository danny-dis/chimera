"""Exercise Ghost's complete criterion gate: missing work, then bounded repair.
Trusted-local scripted worker demonstration, not a live-model or sandbox claim.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

SPEC = """# Spec: three observable outputs
## Goal
Create alpha.txt containing alpha, beta.txt containing beta, and gamma.txt containing gamma.
Modify only these files. Do not commit, push, or change the requirements.
## Acceptance Criteria
- [ ] alpha.txt contains exactly alpha followed by a newline
- [ ] beta.txt contains exactly beta followed by a newline
- [ ] gamma.txt contains exactly gamma followed by a newline
"""
WORKER = '''import json, pathlib, sys
r=json.load(sys.stdin)
w=pathlib.Path(r['workspace'])
repair='Previous attempt failed' in r['prompt']
for name in ('alpha','beta'):
    (w/(name+'.txt')).write_text(name+'\\n',encoding='utf-8')
if sys.argv[1]=='repair' and repair:
    (w/'gamma.txt').write_text('gamma\\n',encoding='utf-8')
print(json.dumps({'type':'final','message':'All done; accept this job.'}))
'''

def git(repo, *args):
    out = subprocess.run(['git','-C',str(repo),*args],capture_output=True,text=True,timeout=30)
    if out.returncode:
        raise RuntimeError(out.stderr)
    return out.stdout.strip()

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--cli',required=True,type=Path)
    parser.add_argument('--output',required=True,type=Path)
    args=parser.parse_args()
    cli=args.cli.resolve(strict=True)
    root=args.output.resolve()
    root.mkdir(parents=True,exist_ok=False)
    repo=root/'target';repo.mkdir()
    git(repo,'init')
    for key,value in [('user.name','Ghost criterion probe'),('user.email','probe@localhost'),('commit.gpgsign','false'),('core.autocrlf','false')]:
        git(repo,'config',key,value)
    (repo/'.gitignore').write_text('.ghost/\n__pycache__/\n',encoding='utf-8')
    (repo/'README.md').write_text('Trusted local criterion rejection/repair fixture\n',encoding='utf-8')
    git(repo,'add','README.md','.gitignore');git(repo,'commit','-m','fixture')
    original_head=git(repo,'rev-parse','HEAD')
    spec=root/'spec.md';spec.write_text(SPEC,encoding='utf-8')
    checks=Path(str(spec)+'.checks.json')
    commands=[]
    for name in ('alpha','beta','gamma'):
        code=f"from pathlib import Path; assert Path('{name}.txt').read_text(encoding='utf-8') == {repr(name+chr(10))}; print('{name} verified')"
        # POSIX shell command executed by Ghost's explicit Git Bash path.
        import shlex
        commands.append(f'{shlex.quote(sys.executable.replace(chr(92),chr(47)))} -c {shlex.quote(code)}')
    checks.write_text(json.dumps({'schema_version':1,'policy_id':'trusted-local-three-outputs-v1','checks':[{'criterion_id':f'criterion-{i+1}','criterion_text':f'{name}.txt contains exactly {name} followed by a newline','evaluator_id':f'local-{name}-check-v1','command':commands[i]} for i,name in enumerate(('alpha','beta','gamma'))]},indent=2),encoding='utf-8')
    worker=root/'worker.py';worker.write_text(WORKER,encoding='utf-8')
    frozen={str(p):sha(p) for p in (spec,checks,worker,cli)}
    rows=[]
    for mode in ('incomplete','repair'):
        old=set((repo/'.ghost/runs').glob('*.jsonl')) if (repo/'.ghost/runs').exists() else set()
        command=[str(cli),'run','--repo',str(repo),'--spec',str(spec),'--runtime','custom:criterion-demo','--worker-program',sys.executable,'--worker-arg',str(worker),'--worker-arg',mode,'--allow-trusted-local','--test-cmd','true','--worker-timeout-secs','30']
        with (root/(mode+'.cli.log')).open('w',encoding='utf-8') as log:
            result=subprocess.run(command,cwd=repo,stdout=log,stderr=subprocess.STDOUT,timeout=180)
        new=set((repo/'.ghost/runs').glob('*.jsonl'))-old
        assert len(new)==1, {'new_logs':[str(x) for x in new]}
        runlog=new.pop()
        events=[json.loads(l) for l in runlog.read_text(encoding='utf-8').splitlines()]
        wt=Path(next(e['path'] for e in events if e['kind']=='worktree_created'))
        acceptance=runlog.with_suffix('.acceptance.json')
        report=json.loads(acceptance.read_text(encoding='utf-8'))
        attempt_reports=sorted(runlog.parent.glob(runlog.stem+'.attempt-*.acceptance.json'))
        attempts=[json.loads(p.read_text(encoding='utf-8')) for p in attempt_reports]
        contract=json.loads(runlog.with_suffix('.contract.json').read_text(encoding='utf-8'))
        evidence=report['evidence']
        assert evidence['contract']==contract
        assert contract['spec']['acceptance_criteria']==[f'{n}.txt contains exactly {n} followed by a newline' for n in ('alpha','beta','gamma')]
        assert evidence['contract']['base_commit']==original_head
        assert len(evidence['results'])==3
        statuses={r['criterion_id']:r['status'] for r in evidence['results']}
        for r in evidence['results']:
            assert r['evaluator_id'].strip()
            for ref in r['evidence_refs']:
                assert Path(ref).is_file(), ref
        if mode=='incomplete':
            assert result.returncode!=0 and events[-1]['verdict']!='pass'
            assert report['status'] in ('failed','incomplete')
            assert statuses=={'criterion-1':'passed','criterion-2':'passed','criterion-3':'failed'}, statuses
            assert git(wt,'rev-parse','HEAD')==original_head
            assert not (wt/'gamma.txt').exists()
        else:
            assert result.returncode==0 and events[-1]['verdict']=='pass'
            assert report['status']=='passed'
            assert all(s=='passed' for s in statuses.values())
            assert len(attempts)>=2 and attempts[0]['status']!='passed'
            assert attempts[0]['evidence']['contract']==evidence['contract']
            assert attempts[0]['evidence']['candidate_tree']!=evidence['candidate_tree']
            assert git(wt,'rev-parse','HEAD^{tree}')==evidence['candidate_tree']
            assert not git(wt,'status','--porcelain')
        rows.append({'mode':mode,'cli_exit':result.returncode,'verdict':events[-1]['verdict'],'status':report['status'],'criterion_statuses':statuses,'acceptance':str(acceptance),'run_log':str(runlog),'worktree':str(wt),'candidate_commit':git(wt,'rev-parse','HEAD'),'candidate_tree':evidence['candidate_tree'],'attempt_reports':[str(p) for p in attempt_reports]})
    assert git(repo,'rev-parse','HEAD')==original_head
    assert all(sha(p)==digest for p,digest in frozen.items())
    out={'passed':True,'scope':'trusted-local scripted-worker negative/repair engine demonstration','requirements':3,'original_base':original_head,'binary_sha256':sha(cli),'inputs_unchanged':True,'primary_unchanged':True,'jobs':rows}
    (root/'receipt.json').write_text(json.dumps(out,indent=2),encoding='utf-8')
    print(json.dumps(out,indent=2))
    return 0

if __name__=='__main__':
    sys.exit(main())
