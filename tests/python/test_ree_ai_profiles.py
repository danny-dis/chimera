"""Offline guards for fixture selection and one-attempt authored repair."""
import importlib
import json
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))


class AuthoredProfileGuards(unittest.TestCase):
    def load(self):
        self.assertTrue((ROOT / 'scripts/ree_ai_profiles.py').is_file(), 'fixture profiles missing')
        return importlib.import_module('ree_ai_profiles')

    def test_only_named_authored_profiles_and_interval_seeded_repair_are_allowed(self):
        module = self.load()
        inventory = module.select_profile(ROOT, 'inventory', False)
        intervals = module.select_profile(ROOT, 'intervals', True)
        self.assertEqual(inventory['obligation_id'], 'inventory-ledger-v1')
        self.assertEqual(inventory['cases'], 30)
        self.assertEqual(intervals['obligation_id'], 'interval-union-v1')
        self.assertEqual(intervals['cases'], 36)
        self.assertEqual(intervals['fixture'], ROOT / 'examples/ree/ai-intervals')
        self.assertTrue(intervals['repair'])
        for name, repair in [('..', False), ('/tmp/private', True), ('inventory', True)]:
            with self.subTest(name=name), self.assertRaises(RuntimeError):
                module.select_profile(ROOT, name, repair)

    def test_public_feedback_requires_an_independent_public_oracle_and_failed_seed(self):
        module = self.load()
        public = {'input': {'intervals': [[1, 4]]}, 'expected': {'ok': True, 'covered': 3}}
        seed = {'ok': True, 'covered': 0}
        text = module.public_repair_feedback(public, public['expected'], seed)
        self.assertIn(json.dumps(public['input'], sort_keys=True, separators=(',', ':')), text)
        self.assertIn('one', text.lower())
        for original, wrong in [(seed, seed), (public['expected'], public['expected']),
                                ({'ok': 1, 'covered': 3}, seed)]:
            with self.subTest(original=original, wrong=wrong), self.assertRaises(RuntimeError):
                module.public_repair_feedback(public, original, wrong)
        for bad in [{}, dict(public, private_holdouts=['DO NOT SEND']), {'input': {}, 'expected': 'x' * 9000}]:
            with self.subTest(bad=str(bad)[:60]), self.assertRaises(RuntimeError):
                module.public_repair_feedback(bad, {}, seed)

    def test_repair_acceptance_requires_bound_failed_seed_and_successful_changed_candidate(self):
        module = self.load()
        good = {'state': 'passed', 'integrity_verified': True, 'general_equivalence': False,
                'scenarios': [{'original_matches': True, 'candidate_matches': True}]}
        failed = {'state': 'failed', 'integrity_verified': True, 'general_equivalence': False,
                  'scenarios': [{'original_matches': True, 'candidate_matches': False}]}
        self.assertEqual(module.repair_transition(failed, good, '1'*64, '2'*64, 1)['attempt_limit'], 1)
        for before, after, a, b, attempts in [(good, good, '1'*64, '2'*64, 1),
                (failed, failed, '1'*64, '2'*64, 1), (failed, good, '1'*64, '1'*64, 1),
                (failed, good, '1'*64, '2'*64, 2), (failed, good, '1'*64, '2'*64, True),
                (dict(failed, scenarios=[]), good, '1'*64, '2'*64, 1)]:
            with self.subTest(attempts=attempts, a=a, b=b), self.assertRaises(RuntimeError):
                module.repair_transition(before, after, a, b, attempts)


class ProfileScenarioBinding(unittest.TestCase):
    def test_explicit_profile_keeps_exact_count_and_obligation(self):
        from ree_ai_qualification import validate_scenario_inventory
        data = {'schema': 'ghost-ree-scenarios-v1', 'scenarios': [
            {'id': 'case-' + str(i), 'obligation_id': 'interval-union-v1', 'input': {}, 'expected': {}}
            for i in range(36)]}
        validate_scenario_inventory(data, obligation_id='interval-union-v1', count=36)
        for changed in [dict(data, scenarios=data['scenarios'][:-1]),
                        dict(data, scenarios=[dict(s, obligation_id='inventory-ledger-v1') for s in data['scenarios']])]:
            with self.assertRaises(RuntimeError):
                validate_scenario_inventory(changed, obligation_id='interval-union-v1', count=36)


if __name__ == '__main__':
    unittest.main()
