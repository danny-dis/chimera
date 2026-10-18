"""Audit the deterministic protocol fixture, never claim model inference."""
import importlib.util
from pathlib import Path
import unittest

PATH = Path(__file__).resolve().parents[3] / 'scripts/verify_research_adaptive.py'

class FeedbackFixture(unittest.TestCase):
    def load(self):
        spec = importlib.util.spec_from_file_location('adaptive_fixture', PATH)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        self.assertTrue(hasattr(module, 'fixture_response'), 'fixture has no auditable feedback-conditioned proposer')
        return module.fixture_response

    def test_second_proposal_changes_when_measured_result_changes(self):
        propose = self.load()
        base = dict(sequence=1, observations=[dict(scores=dict(macro_obligation_recall=0.5, negative_false_positive_count=0))])
        changed = dict(sequence=1, observations=[dict(scores=dict(macro_obligation_recall=1.0, negative_false_positive_count=2))])
        self.assertNotEqual(propose(base)['config'], propose(changed)['config'])

    def test_missing_or_invalid_measurement_cannot_be_fabricated(self):
        propose = self.load()
        for feedback in [dict(sequence=1, observations=[]), dict(sequence=1, observations=[dict(scores=None)]), dict(sequence=1, observations=[dict(scores={})])]:
            with self.subTest(feedback=feedback), self.assertRaises(ValueError):
                propose(feedback)

    def test_fixture_stops_after_two_configurations(self):
        propose = self.load()
        self.assertEqual(propose(dict(sequence=2, observations=[]))['kind'], 'stop')

if __name__ == '__main__':
    unittest.main()
