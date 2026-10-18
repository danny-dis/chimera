"""The protocol fixture must use measurements; it is never a model."""
import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location('harness_fixture',
    Path(__file__).resolve().parents[3] / 'scripts/verify_research_harness.py')
FIXTURE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(FIXTURE)


class HarnessFixture(unittest.TestCase):
    def test_composition_depends_on_observed_complementary_probes(self):
        propose = getattr(FIXTURE, 'proposal', None)
        self.assertTrue(callable(propose), 'feedback-conditioned composition fixture missing')
        feedback = {'harness': {'stage': 'compose', 'round': 1, 'measured_probes': [
            {'round': 1, 'stage': 'general', 'scores': {'macro_obligation_recall': 0.5}},
            {'round': 1, 'stage': 'domain', 'scores': {'macro_obligation_recall': 0.5}}]}}
        config = propose(feedback, 'improvement')['config']
        self.assertEqual((config['path_weight'], config['body_weight']), (1, 1))
        feedback['harness']['measured_probes'][0]['scores'] = None
        self.assertEqual(propose(feedback, 'improvement')['kind'], 'stop')


if __name__ == '__main__':
    unittest.main()
