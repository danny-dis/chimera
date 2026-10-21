"""Exercise adaptive CLI + real ranker/evaluator; HTTP server is NOT a model."""
import argparse
import hashlib
import http.server
import json
from pathlib import Path
import subprocess
import sys
import threading
import math
import shutil


def fixture_response(feedback):
    """Deterministic protocol fixture whose second config uses real feedback."""
    sequence = feedback['sequence']
    if sequence >= 2:
        return dict(kind='stop', reason='Fixture complete, not inference')
    config = dict(case_sensitive=False, path_weight=3, body_weight=2,
                  min_match_score=1, chunk_bytes=128, overlap_bytes=16)
    if sequence == 1:
        observations = feedback.get('observations', [])
        if len(observations) != 1 or not isinstance(observations[0].get('scores'), dict):
            raise ValueError('measured first-trial feedback required')
        scores = observations[0]['scores']
        recall = scores.get('macro_obligation_recall')
        negatives = scores.get('negative_false_positive_count')
        if (type(recall) not in (int, float) or not math.isfinite(recall)
                or not 0 <= recall <= 1 or type(negatives) is not int or negatives < 0):
            raise ValueError('valid measured feedback required')
        config['path_weight'] = 4 if recall < 1 else 2
        config['min_match_score'] = 3 if negatives else 2
    return dict(kind='candidate', hypothesis='Protocol fixture hypothesis',
                predicted_effect='Measured development-only change',
                falsification='No recall increase or cohort regression', config=config)


def paired_controls(root, benchmark):
    """Independent synthetic controls, not a scientific unseen holdout."""
    sentinel = 'PRIVATE_CONFIRMATION_SENTINEL_873'
    for role in ('exploration', 'selection', 'confirmation'):
        directory = root / role
        directory.mkdir(parents=True)
        for name in ('ranker.py', 'evaluator.py', 'protocol.py'):
            shutil.copyfile(benchmark / name, directory / name)
        text = f'{role} keystone: retain this entire independent obligation.\n'
        if role == 'confirmation':
            text += sentinel + '\n'
        positive = dict(id=f'{role}-source', path=f'{role}.txt', text=text,
                        digest='sha256:' + hashlib.sha256(text.encode()).hexdigest())
        data = dict(schema_version=1, context_byte_budget=512, sources=[positive], queries=[
            dict(id=f'{role}-positive', family=f'{role}-positive-family', cohort='positive', query='keystone', obligations=[dict(source_id=positive['id'], start_byte=0, end_byte=len(text.encode()))]),
            dict(id=f'{role}-negative', family=f'{role}-negative-family', cohort='negative', query='unmatchedvoid', obligations=[])])
        (directory / 'benchmark.json').write_text(json.dumps(data), encoding='utf-8')
        baseline = dict(case_sensitive=False, path_weight=0, body_weight=1,
                        min_match_score=1000000, chunk_bytes=512, overlap_bytes=0)
        (directory / 'baseline.json').write_text(json.dumps(baseline), encoding='utf-8')
    return sentinel


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--paired', action='store_true')
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    requests = []
    failures = []
    responses = []
    benchmark = Path(__file__).resolve().parents[1] / 'research/context-selection'
    sentinel = paired_controls(args.output / 'controls', benchmark) if args.paired else None
    class Handler(http.server.BaseHTTPRequestHandler):
        def do_POST(self):
            request_raw = self.rfile.read(int(self.headers['Content-Length']))
            body = json.loads(request_raw)
            feedback = json.loads(body['messages'][1]['content'])
            requests.append(feedback)
            (args.output / f'http-request-{len(requests):03}.json').write_bytes(request_raw)
            if len(requests) == 2:
                if len(feedback['observations']) != 1 or not isinstance(feedback['observations'][0]['scores'], dict):
                    failures.append('second proposal did not receive measured first-trial feedback')
            content = fixture_response(feedback)
            raw = json.dumps(dict(model='fixture-not-inference', choices=[dict(finish_reason='stop', message=dict(content=json.dumps(content)))])).encode()
            responses.append(raw)
            (args.output / f'http-response-{len(requests):03}.json').write_bytes(raw)
            self.send_response(200)
            self.end_headers()
            self.wfile.write(raw)
        def log_message(self, *args):
            pass
    checks = []
    completed = False
    binary = args.binary.resolve()
    identity = hashlib.sha256(binary.read_bytes()).hexdigest()
    def save():
        receipt = dict(passed=completed and all(c['passed'] for c in checks), checks=checks,
                       evidence_kind='protocol_conformance_not_model_inference',
                       binary=str(binary), binary_sha256=identity, paired=args.paired)
        (args.output / 'receipt.json').write_text(json.dumps(receipt, indent=2), encoding='utf-8')
        return receipt
    def check(name, condition):
        checks.append(dict(name=name, passed=bool(condition)))
        save()
        if not condition:
            raise AssertionError(name)
    def call(label, *argv):
        command = [str(binary), *map(str, argv)]
        result = subprocess.run(command, capture_output=True, timeout=90)
        (args.output / f'{label}.stdout').write_bytes(result.stdout)
        (args.output / f'{label}.stderr').write_bytes(result.stderr)
        check(f'{label}-exit', result.returncode == 0)
        return json.loads(result.stdout)
    with http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler) as server:
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            policy = dict(schema_version=1, endpoint=f'http://127.0.0.1:{server.server_port}/v1/chat/completions',
                          model='fixture-not-inference', max_proposals=4, max_proposal_time_ms=30000)
            config = args.output / 'proposer.json'
            config.write_text(json.dumps(policy))
            store = args.output / 'store'
            additional = []
            if args.paired:
                benchmark = args.output / 'controls/selection'
                additional = ['--exploration-root', args.output / 'controls/exploration', '--confirmation-root', args.output / 'controls/confirmation']
            initialized = call('init', 'init', '--store', store, '--study-id', 'adaptive-fixture', '--benchmark-root', benchmark, '--python', sys.executable, '--proposer-config', config, *additional)
            expected_adapter = 'sha256:' + hashlib.sha256((Path(__file__).resolve().parents[1] / 'research/proposer/local_model.py').read_bytes()).hexdigest()
            check('proposer-adapter-pinned-before-run', initialized['snapshot']['events'][0]['campaign']['event'].get('adapter_digest') == expected_adapter)
            report = call('run', 'run', '--store', store, '--study-id', 'adaptive-fixture', '--allow-trusted-local')
            check('feedback-dependent-second-proposal', not failures and len(requests) == 3)
            expected_configs = [fixture_response(feedback)['config'] for feedback in requests[:2]]
            check('measured-feedback-determined-dispatched-configs', [x['config'] for x in report['candidates']] == expected_configs)
            check('new-configs-actually-evaluated', len(report['candidates']) == 2 and all(x['scores'] is not None for x in report['candidates']))
            check('reconstruction-matches', report['reproduction']['matches'])
            check('fixture-not-scientific-claim', report['evidence_kind'] == 'fixture_conformance' and not report['finding']['adoption_eligible'])
            check('bounded-real-proposal-attempts', report['adaptive']['proposal_attempts'] == 3)
            check('no-confirmation-feedback', all('confirmation' not in json.dumps(x).lower() for x in requests))
            if args.paired:
                check('paired-confirmation-actually-executed', report['confirmation'] and report['reproduction']['matches'])
                check('private-confirmation-source-not-disclosed', all(sentinel not in json.dumps(x) for x in requests))
                hidden = []
                for role in ('exploration', 'confirmation'):
                    directory = args.output / 'controls' / role
                    data = json.loads((directory / 'benchmark.json').read_text(encoding='utf-8'))
                    hidden.extend([str(directory.resolve()), directory.as_posix()])
                    for source in data['sources']:
                        hidden.extend(source[k] for k in ('id', 'path', 'text', 'digest'))
                    for query in data['queries']:
                        hidden.extend(query[k] for k in ('id', 'family'))
                check('all-private-split-identities-and-content-excluded', all(token not in json.dumps(request) for token in hidden for request in requests))
                check('paired-control-never-authorizes-adoption', not report['finding']['adoption_eligible'])
            check('feedback-summary-equals-recorded-baseline', all(request['baseline_scores'] == report['baseline']['summary'] for request in requests))
            check('feedback-summary-equals-recorded-development-results', all(request['observations'] == [dict(trial_id=x['trial_id'], config=x['config'], scores=x['scores']['summary'], improves_baseline=x['selection_improves']) for x in report['candidates'][:index]] for index, request in enumerate(requests)))
            status = call('status', 'status', '--store', store, '--study-id', 'adaptive-fixture')
            check('report-saved-exactly', status['report'] == report)
            check('schedule-frozen', isinstance(status['frozen_schedule'], dict))
            events = [e['campaign']['event'] for e in status['snapshot']['events'] if isinstance(e, dict) and 'campaign' in e]
            observed = [e for e in events if e['kind'] == 'proposal_observed']
            check('exact-model-response-bound-in-durable-events', [e['raw_response'].encode() for e in observed] == responses)
            check('stop-retained-in-final-report', report['adaptive']['proposal_search_stopped'])
            if args.paired:
                final_roles = [e['purpose'] for e in events if e['kind'] == 'reserve_scheduled' and e['purpose'].startswith(('confirmation', 'reproduction'))]
                check('frozen-final-phase-order', final_roles == ['confirmation_baseline', 'confirmation_finalist', 'reproduction'])
                for trial in report['trials']:
                    if trial['purpose'] == 'proposal':
                        continue
                    dataset = 'confirmation.json' if trial['purpose'] in final_roles else 'benchmark.json'
                    actual = {p.name for p in (store / 'runs/adaptive-fixture' / trial['trial_id'] / 'bundle').iterdir()}
                    check('phase-bundle-' + trial['trial_id'], actual == {'ranker.py', 'evaluator.py', 'protocol.py', dataset})
            call('export', 'export', '--store', store, '--study-id', 'adaptive-fixture', '--output', args.output / 'export')
            check('export-matches', json.loads((args.output / 'export/report.json').read_text()) == report)
            check('no-calls-after-freeze', len(requests) == 3)
            check('binary-unchanged', hashlib.sha256(binary.read_bytes()).hexdigest() == identity)
            completed = True
            receipt = save()
            print(json.dumps(receipt))
        finally:
            server.shutdown()
            thread.join()


if __name__ == '__main__':
    main()
