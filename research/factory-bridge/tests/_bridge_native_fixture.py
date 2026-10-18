"""Portable synthetic native-shape evidence. Never scientific or live evidence."""
import json
from pathlib import Path
import tempfile
from bridge_common import canonical, sha256

CONFIG_FIELDS = ('case_sensitive', 'path_weight', 'body_weight', 'min_match_score',
                 'chunk_bytes', 'overlap_bytes')


def config_bytes(config):
    return json.dumps({k: config[k] for k in CONFIG_FIELDS}, separators=(',', ':')).encode()


def put(store, raw):
    reference = {'digest': sha256(raw), 'byte_len': len(raw)}
    (store / 'artifacts' / (reference['digest'][7:] + '.json')).write_bytes(raw)
    return reference


def persist(store, status):
    reference = put(store, canonical(status['report']))
    events = status['snapshot']['events']
    events[:] = [event for event in events if not isinstance(event, dict)
                 or event.get('campaign', {}).get('event', {}).get('kind') != 'conclude']
    events.append({'campaign': {'event': {'kind': 'conclude', 'report': reference}}})
    status['revision'] = len(events)
    return reference


def fixture(owner, report_status='completed'):
    temporary = tempfile.TemporaryDirectory()
    owner.addCleanup(temporary.cleanup)
    store = Path(temporary.name).resolve()
    (store / 'artifacts').mkdir()
    baseline = dict(zip(CONFIG_FIELDS, (False, 2, 1, 0, 128, 16)))
    candidates = [dict(zip(CONFIG_FIELDS, (False, 0, 4, 1, 128, 32))),
                  dict(zip(CONFIG_FIELDS, (False, 0, 4, 1, 192, 64)))]
    files = {name: put(store, ('synthetic evidence input: ' + name).encode())
             for name in ('benchmark.json', 'evaluator.py', 'protocol.py', 'ranker.py')}
    manifest = {'schema_version': 1, 'python': 'metadata-only-not-opened',
                'python_digest': sha256(b'synthetic interpreter identity'),
                'baseline': baseline, 'candidates': candidates, 'files': files, 'parent_study': None}
    manifest_ref = put(store, canonical(manifest))
    plan = {'schema_version': 1, 'study_id': 'demo', 'evidence_kind': 'fixture_conformance',
            'claim_scope': 'synthetic only', 'execution_mode': 'trusted_local_config',
            'baseline_digest': sha256(config_bytes(baseline)),
            'benchmark_digest': files['benchmark.json']['digest'],
            'evaluator_digest': files['evaluator.py']['digest']}
    events = [{'campaign': {'event': {'kind': 'configure_scheduled', 'manifest': manifest_ref,
                                    'confirmation_dataset': None}}}, 'begin']
    trials, observations = [], []
    for ident, config, purpose in [('baseline', baseline, 'baseline'),
                                  ('candidate-000', candidates[0], 'selection'),
                                  ('candidate-001', candidates[1], 'selection'),
                                  ('reproduction', baseline, 'reproduction')]:
        if purpose == 'reproduction':
            events.append({'campaign': {'event': {'kind': 'freeze_schedule', 'schedule': {
                'finalist_digest': plan['baseline_digest'], 'confirmation_session': None}}}})
        reference = put(store, config_bytes(config))
        events.extend([{'campaign': {'event': {'kind': 'reserve_scheduled', 'attempt_id': ident,
                       'candidate_digest': reference['digest'], 'purpose': purpose,
                       'dataset_digest': plan['benchmark_digest'], 'bytes': 1}}},
                       {'campaign': {'event': {'kind': 'launch_intent', 'attempt_id': ident}}},
                       {'campaign': {'event': {'kind': 'observed', 'attempt_id': ident,
                       'successful': True, 'unknown_effect': False, 'artifacts': [reference]}}}])
        trials.append({'trial_id': ident, 'purpose': purpose, 'candidate_digest': reference['digest'],
                       'successful': True, 'unknown_effect': False, 'reserved_bytes': 1,
                       'artifacts': [reference]})
        if purpose == 'selection':
            observations.append({'trial_id': ident, 'config': config, 'selection_improves': False})
    report = {'schema_version': 1, 'study_id': 'demo', 'status': report_status,
              'evidence_kind': 'fixture_conformance', 'claim_scope': 'synthetic only',
              'finding': {'decision': 'defer', 'adoption_eligible': False, 'reasons': ['none']},
              'manifest': manifest_ref, 'trials': trials, 'candidates': observations,
              'selected_candidate_index': None, 'limitations': ['fixture only'],
              'reproduction': {'executed': True, 'matches': True}, 'confirmation': False}
    status = {'study_id': 'demo', 'status': 'completed', 'revision': len(events) + 1,
              'unresolved_attempts': [], 'report': report,
              'snapshot': {'schema_version': 1, 'plan': plan, 'events': events},
              'frozen_schedule': {'finalist_digest': plan['baseline_digest'], 'confirmation_session': None}}
    persist(store, status)
    return store, status, manifest
