"""Pure selected-policy checks; no browser/process or generated-app acceptance."""
import hashlib
import importlib
import json
import unittest

CASES = ('invalid-item-name', 'invalid-item-quantity', 'invalid-reservation-quantity', 'conflict')

def policy():
    return {'schema_version': 1, 'policy_id': 'inventory-error-presentation-v1',
            'match': 'exact-observed-status-text', 'cases': {
                key: ['Insufficient available stock.' if key == 'conflict' else 'Invalid input']
                for key in CASES}}

class PresentationTests(unittest.TestCase):
    def load(self, value=None, raw=None, pin=None):
        module = importlib.import_module('inventory_grader.error_presentation')
        raw = json.dumps(policy() if value is None else value).encode() if raw is None else raw
        return module.ErrorPresentation(raw, hashlib.sha256(raw).hexdigest() if pin is None else pin)

    def test_selected_messages_match_all_required_cases(self):
        selected = self.load()
        for phase in CASES:
            text = 'Insufficient available stock.' if phase == 'conflict' else 'Invalid input'
            self.assertEqual(selected.check(phase, text), {
                'phase': phase, 'observed_text': text, 'policy_sha256': selected.sha256,
                'policy_id': 'inventory-error-presentation-v1', 'matched': True})

    def test_benign_stale_empty_marker_only_and_outside_map_are_app_failures(self):
        from inventory_grader.api import OracleFailure
        selected = self.load()
        for phase in CASES:
            for text in ('Ready', 'Previous operation complete', '', 'data-error=true',
                         'Quantity is invalid', 'Invalid input ', 'Invalid input!'):
                with self.subTest(phase=phase, text=text), self.assertRaises(OracleFailure) as error:
                    selected.check(phase, text)
                self.assertEqual(error.exception.status, 'application_failure')

    def test_repetition_does_not_require_new_diagnostics_or_network(self):
        selected = self.load()
        for _ in range(2):
            for phase in CASES[:-1]:
                self.assertTrue(selected.check(phase, 'Invalid input')['matched'])

    def test_malformed_shapes_keys_and_types_are_configuration_failures(self):
        from inventory_grader.api import OracleFailure
        bad = [[], True, 'object', 1, {'schema_version': 1}]
        for key, value in [('schema_version', True), ('schema_version', 1.0),
                           ('policy_id', 'other'), ('match', 'substring'), ('extra', True),
                           ('cases', []), ('cases', {})]:
            item = policy(); item[key] = value; bad.append(item)
        for value in ([], [''], ['  '], ['x', 'x'], [True], [1], ['x' * 201]):
            item = policy(); item['cases']['invalid-item-name'] = value; bad.append(item)
        item = policy(); item['cases']['extra'] = ['Invalid input']; bad.append(item)
        for value in bad:
            with self.subTest(value=value), self.assertRaises(OracleFailure) as error:
                self.load(value=value)
            self.assertEqual(error.exception.status, 'infrastructure_failure')

    def test_raw_duplicate_nonfinite_and_trailing_data_are_rejected(self):
        from inventory_grader.api import OracleFailure
        base = json.dumps(policy()).encode()
        for raw in (b'null', b'{', b'\xff', base + b'{}',
                    base.replace(b'"schema_version": 1', b'"schema_version": 1,"schema_version": 1'),
                    base.replace(b'"Invalid input"', b'NaN', 1)):
            with self.subTest(raw=raw), self.assertRaises(OracleFailure) as error:
                self.load(raw=raw)
            self.assertEqual(error.exception.status, 'infrastructure_failure')

    def test_pin_format_and_mismatch_are_not_approval(self):
        from inventory_grader.api import OracleFailure
        for pin in ('', '0' * 64, 'G' * 64, 'sha256:' + '0' * 64, True, None):
            raw = json.dumps(policy()).encode()
            with self.subTest(pin=pin), self.assertRaises(OracleFailure) as error:
                importlib.import_module('inventory_grader.error_presentation').ErrorPresentation(raw, pin)
            self.assertEqual(error.exception.status, 'infrastructure_failure')

    def test_unknown_case_and_nontext_observation_do_not_grant_defect_credit(self):
        from inventory_grader.api import OracleFailure
        for phase, text in [('unknown', 'Invalid input'), ('conflict', None), (True, 'Invalid input')]:
            with self.subTest(phase=phase), self.assertRaises(OracleFailure) as error:
                self.load().check(phase, text)
            self.assertEqual(error.exception.status, 'infrastructure_failure')

if __name__ == '__main__':
    unittest.main(verbosity=2)
