"""Read-only preflight boundaries; injected counters are fixtures, not host evidence."""
import copy
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'research/autonomy'))
import readiness
from bridge_common import file_pin

SCRIPT = ROOT / 'scripts/ghost_readiness.py'


class ReadinessTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR'))
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.asset = self.root / 'model.gguf'
        self.asset.write_bytes(b'fixture-not-a-model')
        self.request = {
            'schema_version': 1, 'purpose': 'research-model',
            'required_available_memory_bytes': 100, 'required_free_disk_bytes': 200,
            'workspace': str(self.root),
            'assets': [{'role': 'model', 'path': str(self.asset)}],
            'qualification': None,
        }
        self.observed = {'available_memory_bytes': 100, 'free_disk_bytes': 200}

    def assess(self, **changes):
        request = copy.deepcopy(self.request)
        request.update(changes)
        return readiness.assess(request, self.observed)

    def test_exact_boundaries_pass_only_prerequisites(self):
        report = self.assess()
        self.assertTrue(report['passed'])
        self.assertEqual(report['readiness'], 'prerequisites-only')
        for flag in ('qualified', 'recommended', 'model_call_performed'):
            self.assertIs(report[flag], False)
        self.assertEqual(report['blockers'], [])
        self.assertTrue(report['assets'][0]['exists'])
        self.assertEqual(report['observation_source'], 'injected')

    def test_below_boundaries_blocks_independently(self):
        for field, code in [('available_memory_bytes', 'insufficient-available-memory'),
                            ('free_disk_bytes', 'insufficient-free-disk')]:
            observed = dict(self.observed, **{field: self.observed[field] - 1})
            with self.subTest(field=field):
                report = readiness.assess(self.request, observed)
                self.assertFalse(report['passed'])
                self.assertIn(code, report['blockers'])

    def test_unknown_or_invalid_counters_never_pass(self):
        for value in (None, True, -1, '100', 100.0):
            for field, code in [('available_memory_bytes', 'available-memory-unknown'),
                                ('free_disk_bytes', 'free-disk-unknown')]:
                with self.subTest(value=value, field=field):
                    report = readiness.assess(self.request, dict(self.observed, **{field: value}))
                    self.assertFalse(report['passed'])
                    self.assertIn(code, report['blockers'])
        self.assertFalse(readiness.assess(self.request, {})['passed'])

    def test_missing_asset_blocks_without_path_search(self):
        self.asset.unlink()
        report = self.assess()
        self.assertFalse(report['passed'])
        self.assertFalse(report['assets'][0]['exists'])
        self.assertIn('asset-unavailable:0', report['blockers'])

    def test_missing_or_file_workspace_blocks(self):
        for workspace in (self.root / 'missing', self.asset):
            with self.subTest(workspace=workspace):
                report = self.assess(workspace=str(workspace))
                self.assertIn('workspace-not-directory', report['blockers'])
                self.assertFalse(report['passed'])

    def test_directory_is_not_recursively_enumerated_or_hashed(self):
        with patch.object(readiness.os, 'scandir', side_effect=AssertionError('must not enumerate')):
            report = self.assess(assets=[{'role': 'runtime', 'path': str(self.root)}])
        self.assertTrue(report['passed'])
        self.assertEqual(report['assets'][0]['kind'], 'directory')

    def test_thresholds_require_positive_literal_integers(self):
        for field in ('required_available_memory_bytes', 'required_free_disk_bytes'):
            for value in (True, False, 0, -1, 1.5, '100', None):
                with self.subTest(field=field, value=value), self.assertRaises(ValueError):
                    self.assess(**{field: value})

    def test_strict_schema_and_paths(self):
        for changes in ({'schema_version': True}, {'schema_version': 2}, {'purpose': 'inference'},
                        {'workspace': '.'}, {'extra': True}, {'assets': []},
                        {'assets': [{'role': 'gpu', 'path': str(self.asset)}]},
                        {'assets': [{'role': 'model', 'path': 'relative'}]},
                        {'assets': [{'role': 'model', 'path': str(self.asset), 'passed': True}]},
                        {'qualification': {'passed': True}}):
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                self.assess(**changes)
        for field in self.request:
            request = copy.deepcopy(self.request)
            del request[field]
            with self.subTest(missing=field), self.assertRaises(ValueError):
                readiness.assess(request, self.observed)

    def test_duplicate_asset_paths_rejected_even_with_different_roles(self):
        assets = self.request['assets'] + [{'role': 'worker', 'path': str(self.asset)}]
        with self.assertRaisesRegex(ValueError, 'duplicate'):
            self.assess(assets=assets)

    def test_valid_report_pin_is_identity_only_even_if_content_claims_passed(self):
        receipt = self.root / 'qualification.json'
        receipt.write_text('{"passed":true,"qualified":true}', encoding='utf-8')
        pin = file_pin(receipt)
        report = self.assess(qualification=pin)
        self.assertTrue(report['passed'])
        self.assertTrue(report['qualification_report']['identity_verified'])
        self.assertEqual(report['qualification_report']['pin'], pin)
        self.assertEqual(report['qualification_report']['scope'], 'caller-report-identity-only')
        self.assertFalse(report['qualified'])
        self.assertFalse(report['recommended'])

    def test_pin_drift_and_absence_block(self):
        pin = file_pin(self.asset)
        self.asset.write_bytes(b'changed')
        report = self.assess(qualification=pin)
        self.assertIn('qualification-pin-unverified', report['blockers'])
        self.assertFalse(report['qualification_report']['identity_verified'])
        self.asset.unlink()
        self.assertIn('qualification-pin-unverified', self.assess(qualification=pin)['blockers'])

    def test_malformed_pin_not_normalized(self):
        pin = file_pin(self.asset)
        for changes in ({'byte_len': True}, {'sha256': pin['sha256'][7:]},
                        {'sha256': pin['sha256'].upper()}, {'extra': 1}, {'path': 'model.gguf'}):
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                self.assess(qualification=dict(pin, **changes))

    def cli(self, request, output=None):
        args = [sys.executable, '-B', str(SCRIPT), '--request', str(request)]
        if output is not None:
            args.extend(['--output', str(output)])
        return subprocess.run(args, capture_output=True, text=True, timeout=20)

    def test_cli_read_only_without_output_and_exclusive_output_collision(self):
        request = self.root / 'request.json'
        request.write_text(json.dumps(self.request), encoding='utf-8')
        before = sorted(p.name for p in self.root.iterdir())
        result = self.cli(request)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertFalse(json.loads(result.stdout)['qualified'])
        self.assertEqual(sorted(p.name for p in self.root.iterdir()), before)
        output = self.root / 'report.json'
        written = self.cli(request, output)
        self.assertEqual(written.returncode, 0, written.stderr)
        raw = output.read_bytes()
        self.assertEqual(json.loads(raw), json.loads(written.stdout))
        collision = self.cli(request, output)
        self.assertEqual(collision.returncode, 2)
        self.assertEqual(output.read_bytes(), raw)

    def test_cli_duplicate_keys_and_invalid_request_do_not_write(self):
        request = self.root / 'request.json'
        output = self.root / 'report.json'
        for raw in ('{"schema_version":1,"schema_version":1}', '{"passed":true}'):
            request.write_text(raw, encoding='utf-8')
            result = self.cli(request, output)
            self.assertEqual(result.returncode, 2)
            self.assertFalse(output.exists())

    def test_observe_fallback_is_fail_closed_and_has_no_inference(self):
        with patch.object(readiness, '_psutil_memory', return_value=None), \
                patch.object(readiness, '_native_memory', return_value=None):
            observed = readiness.observe()
        self.assertIsNone(observed['available_memory_bytes'])
        self.assertEqual(observed['memory_source'], 'unavailable')
        report = readiness.assess(self.request, observed)
        self.assertFalse(report['passed'])
        self.assertFalse(report['model_call_performed'])

    def test_host_assessment_uses_workspace_disk_not_cwd_disk(self):
        with patch.object(readiness, 'observe', return_value=dict(self.observed)), \
                patch.object(readiness, '_disk', return_value={'free_disk_bytes': 199}) as disk:
            report = readiness.assess(self.request)
        disk.assert_called_once_with(self.root)
        self.assertIn('insufficient-free-disk', report['blockers'])
        self.assertEqual(report['observation_source'], 'host')

    def test_injected_observations_do_not_trigger_host_resource_probes(self):
        with patch.object(readiness, 'observe', side_effect=AssertionError('must not probe')):
            self.assertTrue(self.assess()['passed'])
            self.assertFalse(readiness.assess(self.request, {})['passed'])

    def test_observe_native_fallback_without_psutil(self):
        with patch.object(readiness, '_psutil_memory', return_value=None), \
                patch.object(readiness, '_native_memory', return_value=(500, 1000, 'fixture-native')):
            observed = readiness.observe()
        self.assertEqual(observed['available_memory_bytes'], 500)
        self.assertEqual(observed['total_memory_bytes'], 1000)
        self.assertEqual(observed['memory_source'], 'fixture-native')


if __name__ == '__main__':
    unittest.main()
