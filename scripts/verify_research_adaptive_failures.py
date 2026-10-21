"""Windows live failure probes. Local server responses are protocol fixtures only."""
from pathlib import Path
import argparse
import ctypes
from ctypes import wintypes
import hashlib
import http.server
import json
import subprocess
import sys
import threading


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--binary',type=Path,required=True)
    ap.add_argument('--output',type=Path,required=True)
    ap.add_argument('--scenario', choices=['malformed','duplicate','timeout','cancel','death','integrity','publication'])
    args = ap.parse_args()
    binary = args.binary.resolve()
    args.output.mkdir(parents=True,exist_ok=False)
    checks = []
    def check(name, value):
        checks.append(dict(name=name,passed=bool(value)))
        if not value:
            raise AssertionError(name)
    kernel = ctypes.WinDLL('kernel32',use_last_error=True)
    kernel.OpenProcess.argtypes = [wintypes.DWORD,wintypes.BOOL,wintypes.DWORD]
    kernel.OpenProcess.restype = wintypes.HANDLE
    kernel.WaitForSingleObject.argtypes = [wintypes.HANDLE,wintypes.DWORD]
    kernel.WaitForSingleObject.restype = wintypes.DWORD
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    benchmark = Path(__file__).resolve().parents[1] / 'research/context-selection'
    if not benchmark.is_dir():
        benchmark = Path.cwd() / 'research/context-selection'
    for scenario in ([args.scenario] if args.scenario else ['malformed','duplicate','timeout','cancel','death','integrity','publication']):
        directory = args.output / scenario
        directory.mkdir()
        entered,release = threading.Event(),threading.Event()
        calls = []
        class Handler(http.server.BaseHTTPRequestHandler):
            def do_POST(self):
                body = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
                calls.append(body)
                entered.set()
                if scenario in ['timeout','cancel','death','integrity','publication']:
                    release.wait(30)
                if scenario == 'malformed' and len(calls) == 1:
                    content = '{"kind":"candidate","score":999}'
                elif scenario == 'duplicate' and len(calls) == 1:
                    content = json.dumps(dict(kind='candidate',hypothesis='Duplicate baseline',predicted_effect='None',falsification='Identical config',config=json.loads((benchmark/'baseline.json').read_text())))
                else:
                    content = '{"kind":"stop","reason":"Fixture end, not inference"}'
                raw = json.dumps(dict(choices=[dict(finish_reason='stop',message=dict(content=content))])).encode()
                try:
                    self.send_response(200)
                    self.end_headers()
                    self.wfile.write(raw)
                except (BrokenPipeError,ConnectionResetError,ConnectionAbortedError):
                    pass
            def log_message(self,*args):
                pass
        with http.server.ThreadingHTTPServer(('127.0.0.1',0),Handler) as server:
            thread = threading.Thread(target=server.serve_forever,daemon=True)
            thread.start()
            process = None
            handle = None
            def call(label,*argv,expected=0):
                result = subprocess.run([str(binary),*map(str,argv)],capture_output=True,timeout=90)
                (directory/f'{label}.stdout').write_bytes(result.stdout)
                (directory/f'{label}.stderr').write_bytes(result.stderr)
                check(f'{scenario}-{label}-exit',result.returncode == expected)
                return json.loads(result.stdout) if result.stdout else None
            try:
                policy = dict(schema_version=1,endpoint=f'http://127.0.0.1:{server.server_port}/v1/chat/completions',model='fixture-not-inference',max_proposals=3,max_proposal_time_ms=1500 if scenario=='timeout' else 30000)
                config = directory/'proposer.json'
                config.write_text(json.dumps(policy))
                store = directory/'store'
                initialized = call('init','init','--store',store,'--study-id',scenario,'--benchmark-root',benchmark,'--python',sys.executable,'--proposer-config',config)
                stdout = (directory/'run.stdout').open('wb')
                stderr = (directory/'run.stderr').open('wb')
                process = subprocess.Popen([str(binary),'run','--store',str(store),'--study-id',scenario,'--allow-trusted-local'],stdout=stdout,stderr=stderr)
                check(f'{scenario}-request-entered',entered.wait(60))
                if scenario == 'integrity':
                    (store/'runs'/scenario/'proposal-000/request.json').unlink()
                    release.set()
                if scenario == 'publication':
                    blocked = store/'runs'/scenario/'proposal-000/process.json'
                    blocked.mkdir()
                    (blocked/'fixture-sentinel').write_bytes(b'preserve existing entry')
                    release.set()
                if scenario in ['cancel','death']:
                    birth = json.loads((store/'runs'/scenario/'proposal-000/birth.json').read_text())
                    handle = kernel.OpenProcess(0x00100000,False,birth['process_id'])
                    check(f'{scenario}-worker-handle-open',bool(handle))
                    check(f'{scenario}-worker-proven-alive',kernel.WaitForSingleObject(handle,0) == 258)
                    if scenario == 'cancel':
                        call('cancel','cancel','--store',store,'--study-id',scenario)
                    else:
                        process.kill()
                code = process.wait(timeout=180 if scenario in ['malformed', 'duplicate'] else 30)
                stdout.close()
                stderr.close()
                check(f'{scenario}-run-exit',code == (3 if scenario=='cancel' else 4) if scenario!='death' else code != 0)
                if scenario == 'integrity':
                    receipt_path = store/'runs'/scenario/'proposal-000/process.json'
                    check('integrity-post-capture-receipt-preserved', receipt_path.is_file())
                    recorded = json.loads(receipt_path.read_text())
                    check('integrity-read-failure-explicit', not recorded['integrity'] and any(e['name'] == 'request.json' for e in recorded['evidence_errors']))
                if handle:
                    check(f'{scenario}-worker-exited',kernel.WaitForSingleObject(handle,10000) == 0)
                status = call('status','status','--store',store,'--study-id',scenario)
                if scenario == 'publication':
                    attempts = [e['campaign']['event'] for e in status['snapshot']['events'] if isinstance(e,dict) and 'campaign' in e and e['campaign']['event']['kind']=='observed' and e['campaign']['event']['attempt_id']=='proposal-000']
                    check('publication-failed-observation-still-registered', len(attempts) == 1 and not attempts[0]['successful'] and attempts[0]['unknown_effect'])
                    records = []
                    for index, reference in enumerate(attempts[0]['artifacts']):
                        raw = (store/'artifacts'/(reference['digest'][7:]+'.json')).read_bytes()
                        check('publication-artifact-' + str(index), len(raw) == reference['byte_len'] and 'sha256:' + hashlib.sha256(raw).hexdigest() == reference['digest'])
                        try:
                            parsed = json.loads(raw)
                        except (ValueError,UnicodeDecodeError):
                            continue
                        if isinstance(parsed,dict) and 'termination' in parsed:
                            records.append(parsed)
                    check('publication-terminal-receipt-retained-in-artifacts', len(records) == 1 and records[0]['unknown_effect'] and any(e['name'] == 'process.json' and e['stage'] == 'receipt_publication' for e in records[0]['evidence_errors']))
                    check('publication-existing-entry-not-overwritten', (store/'runs'/scenario/'proposal-000/process.json/fixture-sentinel').read_bytes() == b'preserve existing entry')
                if scenario == 'integrity':
                    attempts = [e['campaign']['event'] for e in status['snapshot']['events'] if isinstance(e,dict) and 'campaign' in e and e['campaign']['event']['kind']=='observed' and e['campaign']['event']['attempt_id']=='proposal-000']
                    raw = (store/'runs'/scenario/'proposal-000/stdout.bin').read_bytes()
                    digest = 'sha256:' + hashlib.sha256(raw).hexdigest()
                    check('integrity-readable-output-evidence-linked', len(attempts) == 1 and any(a['digest'] == digest for a in attempts[0]['artifacts']))
                if scenario == 'cancel':
                    adaptive = status['report']['adaptive']
                    check('cancel-report-retains-proposal-and-admission-counts', adaptive['proposal_attempts'] == 1 and adaptive['admitted_candidates'] == 0)
                    check('cancel-report-retains-frozen-policy-and-adapter', adaptive['policy'] == policy and adaptive['adapter_digest'] == initialized['snapshot']['events'][0]['campaign']['event']['adapter_digest'])
                    check('cancel-report-retains-model-limitations', not adaptive['real_model_qualified'] and adaptive['model_server_work_completion'] == 'unmeasured' and adaptive['model_identity_and_inference_location'] == 'operator_configured_unverified' and status['report']['controller_model_calls'] is None)
                    repeated = call('cancel-status-reopen', 'status', '--store', store, '--study-id', scenario)
                    check('cancel-report-stable-on-reopen', repeated['report'] == status['report'])
                if scenario in ['malformed','duplicate']:
                    check(f'{scenario}-no-fabricated-candidate',status['report']['candidates'] == [])
                    check(f'{scenario}-rejection-consumed-call-budget',len(calls) == 2)
                    check(f'{scenario}-no-unknown-process-effect',status['unresolved_attempts'] == [])
                else:
                    check(f'{scenario}-no-automatic-retry',len(calls) == 1)
                    check(f'{scenario}-unknown-effect-retained','proposal-000' in status['unresolved_attempts'])
                    reserved = [e['campaign']['event'] for e in status['snapshot']['events'] if isinstance(e, dict) and 'campaign' in e and e['campaign']['event']['kind'] == 'reserve_scheduled']
                    check(f'{scenario}-no-candidate-dispatched', [e['purpose'] for e in reserved] == ['baseline', 'proposal'])
                    check(f'{scenario}-visible-fence',status['status'] == ('cancelled' if scenario=='cancel' else 'blocked_unknown_effect'))
                    retry = subprocess.run([str(binary),'run','--store',str(store),'--study-id',scenario,'--allow-trusted-local'],capture_output=True,timeout=15)
                    (directory/'retry.stderr').write_bytes(retry.stderr)
                    check(f'{scenario}-replay-refused',retry.returncode == 2 and len(calls) == 1)
            finally:
                release.set()
                if process and process.poll() is None:
                    process.kill()
                    process.wait(timeout=15)
                if handle:
                    kernel.CloseHandle(handle)
                server.shutdown()
                thread.join()
    receipt = dict(passed=all(c['passed'] for c in checks),checks=checks,binary=str(binary),binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),scope='Windows protocol fixtures; no real model or scientific claim')
    (args.output/'receipt.json').write_text(json.dumps(receipt,indent=2))
    print(json.dumps(receipt))


if __name__ == '__main__':
    main()
