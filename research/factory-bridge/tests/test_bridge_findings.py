"""Synthetic evidence conformance; not scientific or native execution evidence."""
import hashlib
import importlib.util
import json
from pathlib import Path
import sys
import tempfile
import unittest

BASE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(BASE))
from _bridge_native_fixture import fixture, persist


class FindingTests(unittest.TestCase):
    def test_defer_is_preserved_and_raw_report_is_verified(self):
        self.assertIsNotNone(importlib.util.find_spec('bridge_findings'),
                             'verified finding ingestion is not implemented')
        from bridge_findings import verify_bridge_finding
        store, status, manifest = fixture(self)
        result = verify_bridge_finding(status, store)
        self.assertEqual(result['finding']['decision'], 'defer')
        self.assertFalse(result['finding']['adoption_eligible'])
        self.assertFalse(result['production_adoption_allowed'])
        self.assertEqual(result['report_ref'], status['snapshot']['events'][-1]['campaign']['event']['report'])
        self.assertTrue({ref['digest'] for ref in manifest['files'].values()}
                        <= {ref['digest'] for ref in result['artifacts']})


class FindingBoundaryTests(unittest.TestCase):
    def make_fixture(self, report_status='completed'):
        store, status, _ = fixture(self, report_status)
        return store, status

    def persist_report(self, store, status):
        return persist(store, status)

    def test_unknown_report_status_is_not_accepted_as_a_finding(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture('pretend_success')
        with self.assertRaisesRegex(ValueError, 'report status'):
            verify_bridge_finding(status, store)


class FindingIntegrityTests(unittest.TestCase):
    make_fixture = FindingBoundaryTests.make_fixture
    persist_report = FindingBoundaryTests.persist_report
    def test_malformed_history_is_a_controlled_refusal(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture()
        status['snapshot']['events'].insert(0, {'campaign': []})
        with self.assertRaises(ValueError):
            verify_bridge_finding(status, store)

    def test_failed_report_is_retained_without_becoming_success(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture('failed')
        result = verify_bridge_finding(status, store)
        self.assertEqual(result['report_status'], 'failed')
        self.assertFalse(result['production_adoption_allowed'])

    def test_unresolved_native_effect_blocks_collection(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture()
        status['unresolved_attempts'] = ['unknown-process']
        with self.assertRaisesRegex(ValueError, 'unresolved'):
            verify_bridge_finding(status, store)

    def test_nonterminal_native_lifecycle_blocks_collection(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture()
        status['status'] = 'running'
        with self.assertRaisesRegex(ValueError, 'not terminal'):
            verify_bridge_finding(status, store)

    def test_same_length_raw_report_mutation_blocks_collection(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture()
        ref = status['snapshot']['events'][-1]['campaign']['event']['report']
        path = store / 'artifacts' / (ref['digest'][7:] + '.json')
        raw = path.read_bytes()
        path.write_bytes(b' ' + raw[1:])
        with self.assertRaisesRegex(ValueError, 'integrity'):
            verify_bridge_finding(status, store)

    def test_missing_raw_report_blocks_collection(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture()
        ref = status['snapshot']['events'][-1]['campaign']['event']['report']
        (store / 'artifacts' / (ref['digest'][7:] + '.json')).unlink()
        with self.assertRaises(ValueError):
            verify_bridge_finding(status, store)

    def test_report_projection_substitution_is_rejected(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture()
        status['report']['claim_scope'] = 'fabricated stronger claim'
        with self.assertRaisesRegex(ValueError, 'differs'):
            verify_bridge_finding(status, store)

    def test_duplicate_native_conclusion_is_rejected(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture()
        status['snapshot']['events'].append(status['snapshot']['events'][-1])
        with self.assertRaisesRegex(ValueError, 'exactly one'):
            verify_bridge_finding(status, store)

    def test_promoted_fixture_adoption_is_rejected(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture()
        status['report']['finding']['adoption_eligible'] = True
        self.persist_report(store, status)
        with self.assertRaisesRegex(ValueError, 'promoted'):
            verify_bridge_finding(status, store)

    def test_unqualified_scientific_evidence_kind_is_rejected(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture()
        status['report']['evidence_kind'] = 'scientific_confirmation'
        self.persist_report(store, status)
        with self.assertRaisesRegex(ValueError, 'evidence kind'):
            verify_bridge_finding(status, store)

    def test_snapshot_study_substitution_is_rejected(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture()
        status['snapshot']['plan']['study_id'] = 'different-study'
        with self.assertRaisesRegex(ValueError, 'identity'):
            verify_bridge_finding(status, store)

    def test_bool_reference_length_is_not_integer_length(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture()
        status['snapshot']['events'][-1]['campaign']['event']['report']['byte_len'] = True
        with self.assertRaisesRegex(ValueError, 'length'):
            verify_bridge_finding(status, store)

    def test_uppercase_or_repaired_digest_is_not_accepted(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture()
        ref = status['snapshot']['events'][-1]['campaign']['event']['report']
        ref['digest'] = ref['digest'].upper()
        with self.assertRaisesRegex(ValueError, 'literal artifact digest'):
            verify_bridge_finding(status, store)

    def test_selected_configuration_must_match_retained_raw_bytes(self):
        from bridge_findings import verify_bridge_finding
        store, status = self.make_fixture()
        report = status['report']
        report['selected_candidate_index'] = 0
        report['candidates'][0]['config'] = {**report['candidates'][0]['config'], 'path_weight': 3}
        self.persist_report(store, status)
        with self.assertRaises(ValueError):
            verify_bridge_finding(status, store)


if __name__ == '__main__':
    unittest.main()
