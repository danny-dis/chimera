"""Failure-path input integrity and typed grader uncertainty at final approval."""
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT/'tests/python'), str(ROOT/'scripts'), str(ROOT/'research/factory-bridge')]
from bridge_common import canonical, file_pin
import factory_artifact_acceptance as acceptance
import frozen_check_runtime as frozen
import test_factory_artifact_acceptance as base


class FinalBoundaryTests(unittest.TestCase):
    def setUp(self):
        self.fixture = base.FinalAcceptanceTests()
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)

    def test_nonzero_checker_still_revalidates_frozen_inputs(self):
        digest = self.fixture.freeze("from pathlib import Path\nimport sys\nPath(sys.argv[0]).write_text('edited after dispatch')\nraise SystemExit(7)\n")
        report = self.fixture.invoke(digest)
        self.assertFalse(report['passed'])
        self.assertIn('input_integrity', report)
        self.assertFalse(report['input_integrity']['passed'])
        self.assertEqual(report['infrastructure_failure'], 'frozen-input-drift')

    def v2(self, code):
        self.fixture.freeze(code)
        config = json.loads(self.fixture.config.read_bytes())
        config['schema_version'] = 2
        config['checks'][0]['runtime'] = file_pin(self.fixture.checker)
        self.fixture.config.write_bytes(canonical(config))
        return file_pin(self.fixture.config)['sha256']

    def test_structured_unknown_propagates_despite_clean_child_exit(self):
        digest = self.v2('raise SystemExit(1)\n')
        grade = {'passed': False, 'status': 'unknown', 'unknown_effect': True, 'failed_check': 'server-cleanup'}
        with patch.object(acceptance, 'validate_check'), patch.object(acceptance, 'read_grade', return_value=grade):
            report = self.fixture.invoke(digest)
        self.assertFalse(report['passed'])
        self.assertTrue(report['unknown_effect'])
        self.assertEqual(report['checks'][0]['grade'], grade)

    def test_missing_grade_never_credits_application_failure(self):
        digest = self.v2('raise SystemExit(1)\n')
        with patch.object(acceptance, 'validate_check'):
            report = self.fixture.invoke(digest)
        self.assertFalse(report['passed'])
        self.assertTrue(report['unknown_effect'])
        self.assertEqual(report['checks'][0]['grade']['status'], 'unknown')

    def test_post_failure_drift_cannot_mask_prior_unknown(self):
        digest = self.v2("from pathlib import Path\nimport sys\nPath(sys.argv[0]).write_text('edited')\nraise SystemExit(1)\n")
        grade = {'passed': False, 'status': 'unknown', 'unknown_effect': True, 'failed_check': 'server-cleanup'}
        with patch.object(acceptance, 'validate_check'), patch.object(acceptance, 'read_grade', return_value=grade):
            report = self.fixture.invoke(digest)
        self.assertFalse(report['passed'])
        self.assertTrue(report['unknown_effect'])
        self.assertIn('input_integrity', report)
        self.assertFalse(report['input_integrity']['passed'])
        self.assertEqual(report['checks'][0]['grade']['status'], 'unknown')

    def test_success_result_requires_all_named_journeys(self):
        folder = self.fixture.root/'check'
        (folder/'app').mkdir(parents=True)
        pin = file_pin(self.fixture.repo/'main.py')
        grade = {'passed': True, 'status': 'passed', 'unknown_effect': False,
                 'runtime_manifest': pin, 'declared_dependency_closure_frozen': True,
                 'platform_frozen': False, 'model_qualified': False, 'app': str(self.fixture.repo),
                 'profile': frozen.PROFILE, 'checks': sorted(frozen.JOURNEY_CHECKS), 'failed_check': None}
        result = folder/'app/result.json'
        result.write_bytes(canonical(grade))
        self.assertTrue(frozen.read_grade(folder, pin, self.fixture.repo)['passed'])
        grade['checks'].pop()
        result.write_bytes(canonical(grade))
        with self.assertRaisesRegex(ValueError, 'incomplete frozen app journey'):
            frozen.read_grade(folder, pin, self.fixture.repo)

    def test_failed_export_mutation_invalidates_application_failure_credit(self):
        digest = self.v2("from pathlib import Path\nimport sys\n(Path(sys.argv[1])/'main.py').write_bytes(b'changed export')\nraise SystemExit(1)\n")
        grade = {'passed': False, 'status': 'application_failure', 'unknown_effect': False,
                 'failed_check': 'api-create-status'}
        with patch.object(acceptance, 'validate_check'), patch.object(acceptance, 'read_grade', return_value=grade):
            report = self.fixture.invoke(digest)
        self.assertFalse(report['passed'])
        self.assertFalse(report['input_integrity']['passed'])
        self.assertEqual(report['checks'][0]['grade']['status'], 'infrastructure_failure')
        self.assertEqual(report['checks'][0]['reported_grade'], grade)

    def test_failed_export_mutation_preserves_prior_unknown(self):
        digest = self.v2("from pathlib import Path\nimport sys\n(Path(sys.argv[1])/'main.py').write_bytes(b'changed export')\nraise SystemExit(1)\n")
        grade = {'passed': False, 'status': 'unknown', 'unknown_effect': True, 'failed_check': 'server-cleanup'}
        with patch.object(acceptance, 'validate_check'), patch.object(acceptance, 'read_grade', return_value=grade):
            report = self.fixture.invoke(digest)
        self.assertFalse(report['passed'])
        self.assertFalse(report['input_integrity']['passed'])
        self.assertTrue(report['unknown_effect'])
        self.assertEqual(report['checks'][0]['grade']['status'], 'unknown')


if __name__ == '__main__':
    unittest.main()
