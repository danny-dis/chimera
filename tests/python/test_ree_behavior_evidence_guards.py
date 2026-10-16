"""Synthetic retained-observation rejection tests; no execution/authentication claim."""
import copy
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
import test_ree_behavior_proposals as fixtures
from test_ree_behavior_proposals import encoded, hashed


class EvidenceRejectionTests(unittest.TestCase):
    setUp = fixtures.BehaviorProposalTests.setUp
    load = fixtures.BehaviorProposalTests.load
    retain = fixtures.BehaviorProposalTests.retain

    def test_wrong_or_malformed_pin_rejected(self):
        module = self.load()
        self.retain()
        for pin in ['0' * 64, '', True, 'A' * 64, '../receipt.json']:
            with self.subTest(pin=pin), self.assertRaises(RuntimeError):
                module.derive_proposals(self.evidence, pin)

    def test_failed_or_unapproved_authority_substitutions_rejected(self):
        module = self.load()
        original = copy.deepcopy(self.receipt)
        for key, value in [('state', 'failed'), ('state', 'started'), ('error', 'timeout'),
                ('schema', 'ghost-ree-obligations-v1'), ('integrity_verified', False),
                ('trusted_local_execution', 1), ('builder_executed', True),
                ('operator_approved', True), ('general_equivalence', True), ('operator_approved', 0)]:
            self.receipt = dict(original, **{key: value})
            with self.subTest(key=key, value=value), self.assertRaises(RuntimeError):
                module.derive_proposals(self.evidence, self.retain())

    def test_raw_capture_modification_rejected_even_when_receipt_pin_matches(self):
        module = self.load()
        pin = self.retain()
        (self.evidence / '0-0.stdout').write_bytes(b'{"ok":false}')
        with self.assertRaisesRegex(RuntimeError, 'digest'):
            module.derive_proposals(self.evidence, pin)

    def test_input_order_count_and_json_types_are_bound_to_manifest(self):
        module = self.load()
        original = copy.deepcopy(self.receipt['probes'])
        for changed in [[], original + original, [dict(original[0], id='other')],
                        [dict(original[0], input={'intervals': [[2, 5], [4, True]]})],
                        [dict(original[0], runs=original[0]['runs'][:1])]]:
            self.receipt['probes'] = changed
            with self.subTest(changed=changed), self.assertRaises(RuntimeError):
                module.derive_proposals(self.evidence, self.retain())

    def test_manifest_with_expected_values_private_visibility_or_duplicate_ids_rejected(self):
        module = self.load()
        for manifest in [dict(self.manifest, visibility='protected-holdout'),
                dict(self.manifest, expected={'covered': 5}),
                dict(self.manifest, probes=[dict(self.manifest['probes'][0], expected={})]),
                dict(self.manifest, probes=self.manifest['probes'] * 2)]:
            blob = encoded(manifest)
            (self.evidence / 'probe-manifest.json').write_bytes(blob)
            self.receipt['probes_sha256'] = hashed(blob)
            with self.subTest(manifest=manifest), self.assertRaises(RuntimeError):
                module.derive_proposals(self.evidence, self.retain())

    def test_nondeterministic_observations_stay_unknown(self):
        module = self.load()
        changed = b'{"ok":true,"covered":6}\n'
        (self.evidence / '0-1.stdout').write_bytes(changed)
        self.receipt['probes'][0]['runs'][1]['stdout_sha256'] = hashed(changed)
        self.receipt['probes'][0]['stable'] = False
        report = module.derive_proposals(self.evidence, self.retain())
        self.assertEqual(report['proposals'], [])
        self.assertIn('repeated-results-differ', [row['reason'] for row in report['unknowns']])
        self.receipt['probes'][0]['stable'] = True
        with self.assertRaisesRegex(RuntimeError, 'repeatability'):
            module.derive_proposals(self.evidence, self.retain())

    def test_nonzero_exit_and_binary_output_are_observations_not_success(self):
        module = self.load()
        for repeat, run in enumerate(self.receipt['probes'][0]['runs']):
            run['exit_code'] = 7
            run['stdout_sha256'] = hashed(b'\xff\x00')
            (self.evidence / f'0-{repeat}.stdout').write_bytes(b'\xff\x00')
        proposal = module.derive_proposals(self.evidence, self.retain())['proposals'][0]
        self.assertEqual(proposal['observed_exit_code'], 7)
        self.assertEqual(proposal['stdout_format'], 'not-strict-json')
        self.assertNotIn('observed_json', proposal)

    def test_exit_code_boolean_is_not_integer(self):
        module = self.load()
        self.receipt['probes'][0]['runs'][0]['exit_code'] = False
        with self.assertRaisesRegex(RuntimeError, 'exit code'):
            module.derive_proposals(self.evidence, self.retain())

    def test_untrusted_raw_filename_rejected_before_reader_opens_it(self):
        module = self.load()
        self.receipt['probes'][0]['runs'][0]['stdout_file'] = '../SECRET'
        pin = self.retain()
        original_open = Path.open
        opened = []
        def recording_open(path, *args, **kwargs):
            opened.append(path.name)
            self.assertNotEqual(path.name, 'SECRET')
            return original_open(path, *args, **kwargs)
        with patch.object(Path, 'open', recording_open), self.assertRaisesRegex(RuntimeError, 'capture path'):
            module.derive_proposals(self.evidence, pin)
        self.assertEqual(opened, ['receipt.json', 'probe-manifest.json'])

    def test_duplicate_nonfinite_and_overflow_json_rejected(self):
        module = self.load()
        for raw in [b'{"a":1,"a":2}', b'{"a":NaN}', b'{"a":Infinity}', b'{"a":1e999}',
                    b'{"input":{"x":0,"x":true}}']:
            with self.subTest(raw=raw), self.assertRaises(RuntimeError):
                module.strict_json(raw)

    def test_stream_quota_is_enforced_on_reader(self):
        module = self.load()
        self.receipt['limits']['stdout_bytes'] = 1
        with self.assertRaisesRegex(RuntimeError, 'quota'):
            module.derive_proposals(self.evidence, self.retain())

    def test_json_null_is_a_valid_observed_value(self):
        module = self.load()
        for repeat, run in enumerate(self.receipt['probes'][0]['runs']):
            run['stdout_sha256'] = hashed(b'null\n')
            (self.evidence / f'0-{repeat}.stdout').write_bytes(b'null\n')
        proposal = module.derive_proposals(self.evidence, self.retain())['proposals'][0]
        self.assertIn('observed_json', proposal)
        self.assertIsNone(proposal['observed_json'])
