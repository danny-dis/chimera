"""No-process reproductions of the independently reported checker boundaries."""
from contextlib import contextmanager
import json
from pathlib import Path
import unittest
from unittest.mock import patch

from inventory_grader import runner
from inventory_grader.api import OracleFailure
import test_inventory_runner as fixtures


class ReviewGuardTests(unittest.TestCase):
    def setUp(self):
        self.fixture = fixtures.RunnerTests('runTest')
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)

    def failed_start(self, check, line, *, cleanup=True):
        @contextmanager
        def service(app, python, db, directory, *, port):
            directory.mkdir()
            if line is not None:
                (directory / 'stdout.bin').write_bytes(line)
            if cleanup:
                (directory / 'lifecycle.json').write_text(json.dumps(dict(
                    owned_process_result=dict(owned_tree_stopped=True), log_pipes_complete=True)))
            raise OracleFailure(check, 'measured candidate failure')
            yield
        return service

    def explicit_start_failure(self, check, line, *, cleanup=True):
        output = self.fixture.root / 'restart'
        result = dict(owned_cleanup=[])
        with self.assertRaises(OracleFailure) as caught:
            with runner._running(self.failed_start(check, line, cleanup=cleanup),
                                 self.fixture.app, Path('python.exe'), self.fixture.root / 'db',
                                 output, result, port=31002):
                self.fail('Failed startup must not yield')
        return caught.exception, result

    def test_complete_wrong_explicit_port_remains_a_candidate_defect(self):
        error, result = self.explicit_start_failure(
            'startup-protocol', b'{"host":"127.0.0.1","port":31003}\n')
        self.assertEqual((error.check, error.status), ('startup-protocol', 'application_failure'))
        self.assertTrue(result['owned_cleanup'][0]['verified'])

    def test_complete_malformed_announcement_remains_a_candidate_defect(self):
        error, _ = self.explicit_start_failure('startup-protocol', b'not json\n')
        self.assertEqual((error.check, error.status), ('startup-protocol', 'application_failure'))

    def test_complete_embedded_carriage_return_uses_lf_boundary(self):
        lines = (b'not json\rbroken\n', b'{\r"host":"127.0.0.1","port":31003}\n')
        for index, raw in enumerate(lines):
            with self.subTest(raw=raw):
                self.fixture.root = self.fixture.root / str(index)
                self.fixture.root.mkdir()
                error, result = self.explicit_start_failure('startup-protocol', raw)
                self.assertEqual((error.check, error.status), ('startup-protocol', 'application_failure'))
                self.assertEqual(str(error), 'measured candidate failure')
                self.assertTrue(result['owned_cleanup'][0]['verified'])

    def test_measured_wildcard_listener_remains_a_candidate_defect(self):
        error, _ = self.explicit_start_failure('service-binding', b'{"host":"127.0.0.1","port":31002}\n')
        self.assertEqual((error.check, error.status), ('service-binding', 'application_failure'))

    def test_unestablished_explicit_bind_does_not_credit_a_candidate_defect(self):
        for index, raw in enumerate((None, b'', b'partial')):
            with self.subTest(raw=raw):
                self.fixture.root = self.fixture.root / str(index)
                self.fixture.root.mkdir()
                error, _ = self.explicit_start_failure('startup-protocol', raw)
                self.assertEqual((error.check, error.status), ('restart-startup', 'infrastructure_failure'))

    def test_missing_cleanup_dominates_measured_startup_failure(self):
        error, _ = self.explicit_start_failure('startup-protocol', b'not json\n', cleanup=False)
        self.assertEqual(error.status, 'unknown')

    def test_literal_and_behavioral_pass_is_not_whole_app_approval(self):
        result, _, _ = self.fixture.consume()
        self.assertFalse(result['passed'])
        self.assertTrue(result['behavior_passed'])
        self.assertTrue(result['source_review_required'])
        self.assertEqual((result['status'], result['failed_check']),
                         ('review_required', 'independent-source-review'))

    def test_classified_diagnostic_ledger_survives_success(self):
        events = [dict(kind='response', status=409, expected=True, phase='conflict',
                       request_phase='conflict', url='http://127.0.0.1:31001/api/reservations')]
        with patch.object(fixtures.OracleFixture, 'events', events, create=True), \
                patch.object(fixtures.OracleFixture, 'overflow', False, create=True):
            result, _, _ = self.fixture.consume()
        path = self.fixture.output / 'inventory-browser-events.json'
        self.assertEqual(json.loads(path.read_text())['events'], events)
        self.assertEqual(result['evidence_refs']['browser_events'], str(path))

    def test_unexpected_diagnostic_is_retained_on_exception(self):
        events = [dict(kind='console', level='error', text='unexpected', expected=False)]
        with patch.object(fixtures.OracleFixture, 'events', events, create=True), \
                patch.object(fixtures.OracleFixture, 'overflow', False, create=True), \
                patch.object(fixtures.OracleFixture, 'exercise',
                             side_effect=OracleFailure('ui-browser-events', 'unexpected diagnostic')):
            result, _, _ = self.fixture.consume()
        self.assertEqual(result['status'], 'application_failure')
        self.assertEqual(json.loads((self.fixture.output / 'inventory-browser-events.json').read_text())['events'], events)

    def test_no_browser_ledger_is_invented_before_observation_starts(self):
        result, _, _ = self.fixture.consume(exercise_error=OracleFailure('api-failure', 'before UI'))
        self.assertEqual(result['failed_check'], 'api-failure')
        self.assertNotIn('browser_events', result['evidence_refs'])
        self.assertFalse((self.fixture.output / 'inventory-browser-events.json').exists())


if __name__ == '__main__':
    unittest.main(verbosity=2)
