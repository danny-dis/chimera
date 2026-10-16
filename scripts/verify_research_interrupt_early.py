"""Real Ctrl+Break before the first execution poll, in private Windows consoles."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import time


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--binary', type=Path, required=True)
    p.add_argument('--benchmark-root', type=Path, required=True)
    p.add_argument('--output', type=Path, required=True)
    p.add_argument('--broker', choices=['run', 'reproduce'])
    args = p.parse_args()
    if os.name != 'nt':
        raise RuntimeError('Windows only')
    binary, benchmark, output = args.binary.resolve(strict=True), args.benchmark_root.resolve(strict=True), args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    if not args.broker:
        cases = []
        identity = hashlib.sha256(binary.read_bytes()).hexdigest()
        for case in ['run', 'reproduce']:
            command = [sys.executable, str(Path(__file__).resolve()), '--binary', str(binary), '--benchmark-root', str(benchmark), '--output', str(output / case), '--broker', case]
            with (output/(case+'.stdout')).open('xb') as out, (output/(case+'.stderr')).open('xb') as err:
                completed = subprocess.run(command, stdout=out, stderr=err, creationflags=subprocess.CREATE_NEW_CONSOLE, timeout=600)
            receipt = json.loads((output/case/'receipt.json').read_text()) if (output/case/'receipt.json').exists() else None
            cases.append({'case':case, 'exit_code':completed.returncode, 'receipt':receipt})
            value = {'passed': all(c['exit_code']==0 and c['receipt'] and c['receipt']['passed'] for c in cases), 'complete':len(cases)==2, 'cases':cases, 'binary_sha256':identity}
            (output/'receipt.json').write_text(json.dumps(value,indent=2),encoding='utf-8')
        assert all(c['exit_code']==0 for c in cases), 'early interruption gate failed; see broker logs'
        assert hashlib.sha256(binary.read_bytes()).hexdigest()==identity
        print(json.dumps({'passed':len(cases),'receipt':str(output/'receipt.json')}))
        return
    store = output/'store'
    inputs = output/'inputs'
    inputs.mkdir()
    for name in ['ranker.py','evaluator.py','protocol.py','benchmark.json','baseline.json','search-space.json']:
        shutil.copyfile(benchmark/name,inputs/name)
    grid = json.loads((inputs/'search-space.json').read_text())
    grid['candidates'] = grid['candidates'][:1]
    (inputs/'search-space.json').write_text(json.dumps(grid),encoding='utf-8')
    commands, checks = [], []
    def save():
        (output/'receipt.json').write_text(json.dumps({'passed':bool(checks) and all(c['passed'] for c in checks),'case':args.broker,'checks':checks,'commands':commands},indent=2),encoding='utf-8')
    def check(name, valid):
        checks.append({'name':name,'passed':bool(valid)})
        save()
        assert valid, name
    def cli(command, study, *extra):
        result = subprocess.run([str(binary),command,'--store',str(store),'--study-id',study,*map(str,extra)],capture_output=True,timeout=240)
        n=len(commands)
        (output/f'command-{n}.stdout').write_bytes(result.stdout)
        (output/f'command-{n}.stderr').write_bytes(result.stderr)
        commands.append({'command':command,'study':study,'exit_code':result.returncode})
        save()
        assert result.returncode==0, result.stderr.decode(errors='replace')
        return json.loads(result.stdout)
    study = 'active' if args.broker=='run' else 'parent'
    cli('init',study,'--benchmark-root',inputs,'--python',sys.executable)
    if args.broker=='reproduce':
        cli('run','parent','--allow-trusted-local')
    original=(store/(study+'.json')).read_bytes()
    argv=[str(binary),args.broker,'--store',str(store),'--study-id',study,'--allow-trusted-local']
    if args.broker=='reproduce': argv += ['--replication-id','new-replica']
    ready=output/'signal-registration-ready'
    release=output/'signal-registration-ready.release'
    env=dict(os.environ,GHOST_RESEARCH_TEST_PAUSE_AFTER_SIGNAL_REGISTRATION=str(ready))
    with (output/'run.stdout').open('xb') as out, (output/'run.stderr').open('xb') as err:
        child=subprocess.Popen(argv,stdout=out,stderr=err,env=env,creationflags=subprocess.CREATE_NEW_PROCESS_GROUP)
        try:
            end=time.monotonic()+30
            while not ready.exists():
                assert child.poll() is None, 'controller exited before listener registration barrier'
                assert time.monotonic()<end, 'registration barrier deadline'
                time.sleep(0.01)
            os.kill(child.pid,signal.CTRL_BREAK_EVENT)
            # Delivery occurs while execution is still held before its first poll.
            time.sleep(0.25)
            release.write_bytes(b'release')
            code=child.wait(timeout=180)
        finally:
            if child.poll() is None:
                child.kill()
                child.wait(timeout=10)
    commands.append({'command':args.broker+'-interrupted-before-first-poll','exit_code':code})
    check('interruption_exit_is_three',code==3)
    report=json.loads((output/'run.stdout').read_bytes())
    check('execution_never_dispatched',not (store/'runs'/('active' if args.broker=='run' else 'new-replica')).exists())
    if args.broker=='run':
        state=cli('status','active')
        check('created_study_has_authoritative_cancelled_report',state['status']=='cancelled' and state['report']==report and report['status']=='cancelled')
        cli('export','active','--output',output/'export')
        check('early_cancel_export_matches',json.loads((output/'export/report.json').read_text())==report)
    else:
        check('preinitialization_replication_is_honestly_interrupted',report['status']=='interrupted' and report['execution_started'] is False and report['durable_study_created'] is False)
        check('no_replication_study_created',not (store/'new-replica.json').exists())
        check('original_parent_byte_immutable',(store/'parent.json').read_bytes()==original)


if __name__=='__main__':
    main()
