"""Regression reproductions for independent review R1–R4."""
from pathlib import Path
import sys
import unittest
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from _bridge_native_fixture import fixture, persist
from bridge_findings import verify_bridge_finding


class NativeEvidenceRegressions(unittest.TestCase):
    def test_failed_selection_is_inspectable_but_never_a_successful_finalist(self):
        for retained_config in (True, False):
            with self.subTest(retained_config=retained_config):
                store, status, _ = fixture(self, 'failed')
                report = status['report']
                candidate = report['candidates'][0]
                candidate['scores'] = None
                trial = next(value for value in report['trials'] if value['trial_id'] == candidate['trial_id'])
                trial['successful'] = False
                for value in status['snapshot']['events']:
                    if isinstance(value, dict):
                        event = value['campaign']['event']
                        if event['kind'] == 'observed' and event['attempt_id'] == candidate['trial_id']:
                            event['successful'] = False
                            if not retained_config:
                                event['artifacts'] = []
                if not retained_config:
                    (store / 'artifacts' / (trial['candidate_digest'][7:] + '.json')).unlink()
                    trial['artifacts'] = []
                persist(store, status)
                result = verify_bridge_finding(status, store)
                self.assertEqual(result['report_status'], 'failed')
                self.assertIsNone(result['selected_candidate'])
                self.assertFalse(result['production_adoption_allowed'])
                report['selected_candidate_index'] = 0
                persist(store, status)
                with self.assertRaises(ValueError):
                    verify_bridge_finding(status, store)

    def test_same_length_mutation_of_every_bundle_input_is_rejected(self):
        for name in ('benchmark.json', 'evaluator.py', 'protocol.py', 'ranker.py'):
            with self.subTest(name=name):
                store, status, manifest = fixture(self)
                reference = manifest['files'][name]
                path = store / 'artifacts' / (reference['digest'][7:] + '.json')
                raw = path.read_bytes()
                path.write_bytes(b'X' + raw[1:])
                with self.assertRaises(ValueError):
                    verify_bridge_finding(status, store)

    def test_nested_malformed_values_are_controlled_refusals(self):
        cases = ('plan', 'candidate', 'trial_digest', 'reservation_purpose', 'selected_index')
        for case in cases:
            with self.subTest(case=case):
                store, status, _ = fixture(self)
                if case == 'plan':
                    status['snapshot']['plan'] = None
                elif case == 'candidate':
                    status['report']['candidates'][0] = None
                elif case == 'trial_digest':
                    status['report']['trials'][1]['candidate_digest'] = []
                elif case == 'reservation_purpose':
                    status['snapshot']['events'][2]['campaign']['event']['purpose'] = []
                else:
                    status['report']['selected_candidate_index'] = []
                persist(store, status)
                with self.assertRaises(ValueError):
                    verify_bridge_finding(status, store)

    def test_coherent_native_selected_finalist_is_accepted_as_engineering_evidence(self):
        store, status, _ = fixture(self)
        report = status['report']
        report['selected_candidate_index'] = 0
        trial = next(value for value in report['trials'] if value['trial_id'] == 'candidate-000')
        status['frozen_schedule']['finalist_digest'] = trial['candidate_digest']
        for value in status['snapshot']['events']:
            if not isinstance(value, dict):
                continue
            event = value['campaign']['event']
            if event['kind'] == 'freeze_schedule':
                event['schedule']['finalist_digest'] = trial['candidate_digest']
            if event.get('attempt_id') == 'reproduction':
                if event['kind'] == 'reserve_scheduled':
                    event['candidate_digest'] = trial['candidate_digest']
                elif event['kind'] == 'observed':
                    event['artifacts'] = trial['artifacts']
        reproduction = next(value for value in report['trials'] if value['trial_id'] == 'reproduction')
        reproduction.update(candidate_digest=trial['candidate_digest'], artifacts=trial['artifacts'])
        persist(store, status)
        result = verify_bridge_finding(status, store)
        self.assertEqual(result['selected_candidate']['trial_id'], 'candidate-000')
        self.assertEqual(result['selected_candidate']['reference']['digest'], trial['candidate_digest'])
        self.assertFalse(result['production_adoption_allowed'])

    def test_native_negative_report_variants_remain_inspectable(self):
        for variant in ('cancelled', 'failed', 'bounded'):
            with self.subTest(variant=variant):
                store, status, _ = fixture(self)
                report = {'schema_version': 1, 'study_id': 'demo',
                          'status': 'cancelled' if variant == 'cancelled' else 'failed',
                          'finding': {'decision': 'defer', 'adoption_eligible': False},
                          'unknown_effect': False, 'evidence_preserved': True}
                if variant == 'cancelled':
                    report.update(claim_scope='synthetic only', trials=[], automatic_replay=False)
                    status['status'] = 'cancelled'
                    status['snapshot']['events'] = status['snapshot']['events'][:1] + [
                        {'campaign': {'event': {'kind': 'cancel_requested'}}}]
                    status['frozen_schedule'] = None
                elif variant == 'bounded':
                    report['detail'] = 'bounded report; full attempt evidence remains in authoritative snapshot'
                else:
                    report['error'] = 'synthetic execution failure'
                status['report'] = report
                persist(store, status)
                result = verify_bridge_finding(status, store)
                self.assertEqual(result['report_status'], report['status'])
                self.assertEqual(result['evidence_kind'], 'fixture_conformance')
                self.assertFalse(result['production_adoption_allowed'])
                self.assertNotIn('evidence_kind', status['report'])

    def test_cross_trial_config_substitution_is_rejected(self):
        store, status, _ = fixture(self)
        report = status['report']
        report['selected_candidate_index'] = 0
        report['candidates'][0]['config'] = dict(report['candidates'][1]['config'])
        trials = {value['trial_id']: value for value in report['trials']}
        trials['candidate-000']['candidate_digest'] = trials['candidate-001']['candidate_digest']
        persist(store, status)
        with self.assertRaises(ValueError):
            verify_bridge_finding(status, store)

    def test_missing_transitive_manifest_input_blocks_finding(self):
        store, status, manifest = fixture(self)
        reference = manifest['files']['ranker.py']
        (store / 'artifacts' / (reference['digest'][7:] + '.json')).unlink()
        with self.assertRaises(ValueError):
            verify_bridge_finding(status, store)


if __name__ == '__main__':
    unittest.main()
