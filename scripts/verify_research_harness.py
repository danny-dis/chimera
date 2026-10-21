"""Native Harness2-inspired journey; deterministic HTTP fixture, NOT inference."""
import argparse
import hashlib
import http.server
import json
from pathlib import Path
import shutil
import sys
import threading


def controls(root):
    registered = Path(__file__).resolve().parents[1] / 'research/context-selection'
    root.mkdir()
    for name in ('ranker.py', 'evaluator.py', 'protocol.py'):
        shutil.copyfile(registered / name, root / name)
    texts = [('path-source', 'alpha.txt', 'First complete obligation.\n'),
             ('body-source', 'second.txt', 'beta complete obligation.\n')]
    sources = [dict(id=i, path=p, text=t, digest='sha256:' + hashlib.sha256(t.encode()).hexdigest())
               for i, p, t in texts]
    queries = [dict(id='path-positive', family='path-family', cohort='path', query='alpha',
                    obligations=[dict(source_id=sources[0]['id'], start_byte=0,
                                      end_byte=len(texts[0][2].encode()))]),
               dict(id='body-positive', family='body-family', cohort='body', query='beta',
                    obligations=[dict(source_id=sources[1]['id'], start_byte=0,
                                      end_byte=len(texts[1][2].encode()))]),
               dict(id='negative', family='negative-family', cohort='negative',
                    query='unmatchedvoid', obligations=[])]
    (root / 'benchmark.json').write_text(json.dumps(dict(
        schema_version=1, context_byte_budget=512, sources=sources, queries=queries)))
    baseline = dict(case_sensitive=False, path_weight=0, body_weight=1,
                    min_match_score=1000000, chunk_bytes=512, overlap_bytes=0)
    (root / 'baseline.json').write_text(json.dumps(baseline))


def proposal(feedback, scenario):
    context = feedback['harness']
    role = context['stage']
    if scenario == 'stop':
        return dict(kind='stop', reason='Explicit protocol fixture stop')
    if scenario == 'rejected' and role == 'general':
        return dict(kind='invalid')
    if role == 'compose' and scenario != 'no-gain':
        probes = [p for p in context['measured_probes']
                  if p['round'] == context['round'] and p['stage'] in ('general', 'domain')]
        if (len(probes) != 2 or {p['stage'] for p in probes} != {'general', 'domain'}
                or any(not isinstance(p.get('scores'), dict)
                       or p['scores'].get('macro_obligation_recall') != 0.5 for p in probes)):
            return dict(kind='stop', reason='Insufficient measured complementary probe evidence')
    config = dict(case_sensitive=context['round'] > 1,
                  path_weight=int(role != 'domain'), body_weight=int(role != 'general'),
                  min_match_score=2 if scenario == 'no-gain' and role == 'compose' else 1,
                  chunk_bytes=512, overlap_bytes=0)
    return dict(kind='candidate', config=config, hypothesis='Protocol fixture',
                predicted_effect='Compare measured coverage', falsification='Any cohort regression')


def main():
    from harness_proof import Proof
    parser = argparse.ArgumentParser()
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--scenario', choices=('improvement', 'no-gain', 'rejected', 'stop', 'tamper'), default='improvement')
    parser.add_argument('--rounds', type=int, choices=(1, 2, 3, 4), default=1)
    parser.add_argument('--library', action='store_true')
    parser.add_argument('--paired-no-gain', action='store_true')
    args = parser.parse_args()
    if args.scenario != 'improvement' and (args.rounds != 1 or args.library):
        parser.error('multiple rounds/library apply only to the improvement control')
    args.output.mkdir(parents=True, exist_ok=False)
    proof = Proof(args.output, args.binary)
    benchmark = args.output / 'controls'
    controls(benchmark)
    paired = []
    if args.paired_no_gain:
        from verify_research_harness_exposure import separate
        original = json.loads((benchmark / 'benchmark.json').read_bytes())
        for role in ('exploration', 'confirmation'):
            directory = args.output / role
            directory.mkdir()
            for name in ('ranker.py', 'evaluator.py', 'protocol.py'):
                shutil.copyfile(benchmark / name, directory / name)
            data = separate(original, role)
            if role == 'confirmation':
                for query in data['queries']:
                    query['query'] = 'unseenquerynotinanysource'
            (directory / 'benchmark.json').write_text(json.dumps(data))
            paired.extend(['--' + role + '-root', directory])
    if args.scenario == 'no-gain':
        baseline = dict(case_sensitive=False, path_weight=1, body_weight=1,
                        min_match_score=1, chunk_bytes=512, overlap_bytes=0)
        (benchmark / 'baseline.json').write_text(json.dumps(baseline))
    requests, responses = [], []
    store = args.output / 'store'
    active = {'blob': None}
    class Handler(http.server.BaseHTTPRequestHandler):
        def do_POST(self):
            request_raw = self.rfile.read(int(self.headers['Content-Length']))
            body = json.loads(request_raw)
            feedback = json.loads(body['messages'][1]['content'])
            requests.append(body)
            (args.output / f'http-request-{len(requests):03}.json').write_bytes(request_raw)
            if args.scenario == 'tamper' and len(requests) == 1:
                blob = active['blob']
                original = blob.read_bytes()
                (args.output / 'tampered-original-harness.json').write_bytes(original)
                blob.write_bytes(b'!' + original[1:])
            result = proposal(feedback, args.scenario)
            raw = json.dumps(dict(choices=[dict(finish_reason='stop', message=dict(content=json.dumps(result)))])).encode()
            responses.append(raw)
            (args.output / f'http-response-{len(responses):03}.json').write_bytes(raw)
            self.send_response(200)
            self.end_headers()
            self.wfile.write(raw)
        def log_message(self, *args):
            pass
    with http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler) as server:
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            policy = args.output / 'proposer.json'
            policy.write_text(json.dumps(dict(schema_version=1, endpoint=f'http://127.0.0.1:{server.server_port}/v1/chat/completions', model='fixture-not-inference', max_proposals=3 * args.rounds, max_proposal_time_ms=30000)))
            harness = args.output / 'harness.json'
            harness.write_text(json.dumps(dict(schema_version=1, rounds=args.rounds, experience_studies=[])))
            def init(label, study, codes=(0,)):
                return proof.call(label, 'init', '--store', store, '--study-id', study,
                                  '--benchmark-root', benchmark, '--python', sys.executable,
                                  '--proposer-config', policy, '--harness-policy', harness,
                                  *(paired if study == 'ppc' else []), codes=codes)
            initialized = init('init', 'ppc')
            reference = initialized['snapshot']['events'][0]['campaign']['event']['manifest']
            manifest = json.loads((store / 'artifacts' / (reference['digest'][7:] + '.json')).read_bytes())
            active['blob'] = store / 'artifacts' / (manifest['files']['harness.json']['digest'][7:] + '.json')
            proof.check('initialization-does-not-dispatch', initialized['attempts'] == 0)
            # A changed external policy must not change the already frozen study.
            harness.write_text(json.dumps(dict(schema_version=1, rounds=0, experience_studies=[])))
            expected = (4,) if args.scenario in ('rejected', 'tamper') else (0,)
            report = proof.call('run', 'run', '--store', store, '--study-id', 'ppc', '--allow-trusted-local', codes=expected)
            feedback = [json.loads(r['messages'][1]['content']) for r in requests]
            roles = [f['harness']['stage'] for f in feedback]
            wanted = ['general'] if args.scenario in ('stop', 'tamper') else ['general', 'domain', 'compose'] * args.rounds
            proof.check('fixed-roles-use-durable-slot-sequence', roles == wanted)
            status = proof.call('status', 'status', '--store', store, '--study-id', 'ppc')
            proof.check('terminal-report-saved-exactly', status['report'] == report)
            proof.check('never-authorizes-adoption', report['finding']['adoption_eligible'] is False)
            proof.check('no-private-confirmation-feedback', all('confirmation' not in json.dumps(f).lower() for f in feedback))
            if args.scenario == 'tamper':
                proof.check('metadata-corruption-is-retained-failure', report['status'] == 'failed')
                proof.check('corruption-stops-further-proposals', len(requests) == 1)
            else:
                proof.check('reproduction-actually-matches', report['reproduction']['matches'])
                proof.check('harness-mode-disclosed', report['harness']['component'] == 'registered_context_selection_config')
                proof.check('model-qualification-remains-false', report['harness']['real_model_qualified'] is False)
                for trial in report['trials']:
                    if trial['purpose'] == 'proposal':
                        continue
                    actual = {p.name for p in (store / 'runs/ppc' / trial['trial_id'] / 'bundle').iterdir()}
                    dataset = 'confirmation.json' if args.paired_no_gain and trial['purpose'] in ('confirmation_baseline', 'confirmation_finalist', 'reproduction') else 'benchmark.json'
                    proof.check('isolated-trial-bundle-' + trial['trial_id'], actual == {'ranker.py', 'evaluator.py', 'protocol.py', dataset})
                if args.scenario == 'improvement':
                    proof.check('composed-config-actually-wins', report['selected_candidate_index'] == 2)
                    proof.check('all-scoped-proposals-are-probed', len(report['candidates']) == 3 * args.rounds)
                    proof.check('composer-received-two-real-probes', len(feedback[2]['harness']['measured_probes']) == 2)
                    proof.check('composed-coverage-is-complete', report['candidates'][2]['scores']['summary']['macro_obligation_recall'] == 1)
                    if args.paired_no_gain:
                        proof.check('confirmation-executed-without-improvement', report['confirmation'] is False and report['reproduction']['scores']['summary']['macro_obligation_recall'] == 0)
                        proof.check('development-experience-remains-explicitly-available', report['harness']['experience_available'])
                    if args.rounds > 1:
                        proof.check('next-round-uses-measured-incumbent', feedback[3]['harness']['current_config'] == report['candidates'][2]['config'])
                elif args.scenario in ('no-gain', 'stop'):
                    proof.check('baseline-retained-without-gain', report['selected_candidate_index'] is None and report['harness']['baseline_retained'])
                else:
                    proof.check('rejected-slot-not-retried-or-renumbered', len(report['candidates']) == 1 and report['candidates'][0]['proposal_sequence'] == 1)
                    proof.check('failed-proposal-never-becomes-success-lesson', report['status'] == 'failed' and not report['harness']['experience_available'])
            proof.call('export', 'export', '--store', store, '--study-id', 'ppc', '--output', args.output / 'export')
            proof.check('export-is-native-report', json.loads((args.output / 'export/report.json').read_bytes()) == report)
            if args.library:
                before = len(requests)
                from verify_research_harness_exposure import separate
                later = args.output / 'later-controls'
                later.mkdir()
                for name in ('ranker.py', 'evaluator.py', 'protocol.py', 'baseline.json'):
                    shutil.copyfile(benchmark / name, later / name)
                later_data = separate(json.loads((benchmark / 'benchmark.json').read_bytes()), 'later')
                (later / 'benchmark.json').write_text(json.dumps(later_data))
                benchmark = later
                harness.write_text(json.dumps(dict(schema_version=1, rounds=args.rounds, experience_studies=['ppc'])))
                init('library-init', 'library')
                learned = proof.call('library-run', 'run', '--store', store, '--study-id', 'library', '--allow-trusted-local')
                library_feedback = json.loads(requests[before]['messages'][1]['content'])['harness']
                proof.check('later-study-receives-source-bound-experience', library_feedback['experience'][0]['config'] == report['candidates'][2]['config'])
                proof.check('experience-explains-the-actual-configuration-change', library_feedback['experience'][0]['baseline_config'] == json.loads((benchmark / 'baseline.json').read_bytes()))
                proof.check('new-task-still-starts-from-baseline', library_feedback['current_config'] == json.loads((benchmark / 'baseline.json').read_bytes()))
                proof.check('experience-remains-advice-not-adoption', learned['harness']['automatic_adoption'] is False and len(learned['harness']['imported_experience']) == 1)
                source = proof.call('source-readback', 'status', '--store', store, '--study-id', 'ppc')
                proof.check('learning-does-not-mutate-source-report', source['report'] == report)
            elif args.scenario in ('no-gain', 'rejected', 'stop'):
                harness.write_text(json.dumps(dict(schema_version=1, rounds=1, experience_studies=['ppc'])))
                init('bad-library-init', 'bad-library', codes=(2,))
                proof.check('unsuccessful-experience-never-dispatched', not (store / 'runs/bad-library').exists())
            proof.finish()
        finally:
            server.shutdown()
            thread.join()


if __name__ == '__main__':
    main()
