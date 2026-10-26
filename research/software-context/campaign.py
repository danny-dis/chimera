"""Native lifecycle and independent registered-script reconciliation."""
import json
from pathlib import Path
import sys

from evidence import save_json
from prepare import REGISTERED


def read_data(path):
    raw = Path(path).read_bytes()
    if len(raw) > 8 * 1024 * 1024:
        raise ValueError('evidence JSON size limit')
    return json.loads(raw)


def reconcile(evidence, store, study, inputs, report):
    benchmark = read_data(inputs / 'benchmark.json')
    baseline = read_data(inputs / 'baseline.json')
    candidates = read_data(inputs / 'search-space.json')['candidates']
    observations = report['candidates']
    evidence.check(study + ':candidate_schedule', len(observations) == len(candidates) and
                   [item['config'] for item in observations] == candidates)
    selected = report['selected_candidate_index']
    evidence.check(study + ':selected_index', selected is None or
                   type(selected) is int and 0 <= selected < len(candidates))
    chosen = baseline if selected is None else candidates[selected]
    expected = [('baseline', baseline, report['baseline'])]
    expected += [(f'candidate-{index:03}', config, observation['scores'])
                 for index, (config, observation) in enumerate(zip(candidates, observations))]
    expected += [('reproduction', chosen, report['reproduction']['scores'])]
    expected_ids = {identity for identity, _, _ in expected}
    trials = report['trials']
    evidence.check(study + ':trial_receipts', len(trials) == len(expected) and
                   {trial['trial_id'] for trial in trials} == expected_ids and
                   all(trial['successful'] is True and trial['unknown_effect'] is False
                       and trial['artifacts'] for trial in trials))
    sanitized = dict(benchmark, queries=[{k: v for k, v in q.items() if k != 'obligations'}
                                        for q in benchmark['queries']])
    for identity, config, scores in expected:
        native = store / 'runs' / study / identity
        frozen = native / 'bundle'
        evidence.check(study + ':' + identity + ':frozen_inputs',
                       read_data(native / 'config.json') == config and
                       read_data(native / 'ranker-input.json') == sanitized and
                       (frozen / 'benchmark.json').read_bytes() == (inputs / 'benchmark.json').read_bytes() and
                       all((frozen / name).read_bytes() == (REGISTERED / name).read_bytes()
                           for name in ('ranker.py', 'evaluator.py', 'protocol.py')) and
                       not (frozen / 'provenance.json').exists())
        independent = evidence.root / 'independent' / study / identity
        independent.mkdir(parents=True)
        save_json(independent / 'input.json', sanitized)
        save_json(independent / 'config.json', config)
        evidence.run([sys.executable, '-I', '-B', frozen / 'ranker.py', '--input', independent / 'input.json',
                      '--config', independent / 'config.json', '--output', independent / 'selections.json'],
                     timeout=30, expect_json=False)
        evidence.run([sys.executable, '-I', '-B', frozen / 'evaluator.py', '--benchmark',
                      frozen / 'benchmark.json', '--selections', independent / 'selections.json',
                      '--output', independent / 'scores.json'], timeout=30, expect_json=False)
        evidence.check(study + ':' + identity + ':independent_measures',
                       read_data(independent / 'scores.json') == scores == read_data(native / 'scores.json') and
                       read_data(independent / 'selections.json') == read_data(native / 'selections.json'))
    target = report['baseline'] if selected is None else observations[selected]['scores']
    evidence.check(study + ':reproduction_equal', report['reproduction']['scores'] == target)


def campaign(evidence, inputs, study):
    store = evidence.root / (study + '-store')
    command = [evidence.binary]
    created = evidence.run(command + ['init', '--store', store, '--study-id', study,
                          '--benchmark-root', inputs, '--python', sys.executable])
    evidence.check(study + ':created_without_trials', created['status'] == 'created' and created['attempts'] == 0)
    before = evidence.run(command + ['status', '--store', store, '--study-id', study])
    evidence.check(study + ':initial_status', before['attempts'] == 0 and before['report'] is None)
    report = evidence.run(command + ['run', '--store', store, '--study-id', study, '--allow-trusted-local'])
    evidence.check(study + ':completed', report['status'] == 'completed')
    evidence.check(study + ':reproduced', report['reproduction']['executed'] is True and
                   report['reproduction']['matches'] is True)
    evidence.check(study + ':no_adoption_or_heldout', report['finding']['adoption_eligible'] is False
                   and report['confirmation'] is False and report['controller_model_calls'] == 0)
    frozen = (store / (study + '.json')).read_bytes()
    status = evidence.run(command + ['status', '--store', store, '--study-id', study])
    evidence.check(study + ':status_matches_run', status['report'] == report)
    exported = evidence.root / (study + '-export')
    evidence.run(command + ['export', '--store', store, '--study-id', study, '--output', exported])
    evidence.check(study + ':export_matches_run', read_data(exported / 'report.json') == report and
                   (exported / 'report.md').is_file() and not (exported / 'artifacts').exists())
    reconcile(evidence, store, study, inputs, report)
    evidence.check(study + ':inspection_preserves_snapshot', frozen == (store / (study + '.json')).read_bytes())
    return report


def no_gain_packet(inputs, provenance):
    manifest = read_data(inputs / 'benchmark.json')
    baseline = dict(read_data(inputs / 'baseline.json'), min_match_score=1000000)
    candidate = dict(baseline, min_match_score=999999)
    return dict(schema_version=1, sources=manifest['sources'], queries=manifest['queries'],
                baseline=baseline, candidates=[candidate],
                provenance=dict(kind=provenance['provenance']['kind'],
                                description='Separate authored all-abstention no-gain retention control; '
                                            'not an efficacy comparison or independent scientific truth.'))
