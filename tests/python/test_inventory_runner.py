"""Pure composition controls; no browser, application or model is executed."""
from contextlib import contextmanager
from copy import deepcopy
import json
import os
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from inventory_grader import runner
from inventory_grader.api import OracleFailure
from task_app_grader.protocol import Failure


class BrowserFixture:
    def __init__(self, executable, output):
        self.allowed = []
        self.closed = False

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.closed = True

    def allow(self, url):
        self.allowed.append(url)

    def ensure_local(self):
        pass


class OracleFixture:
    events = ()
    overflow = False

    def __init__(self, runtime, *, error_presentation):
        self.runtime = runtime

    def exercise(self, url, nonce, expected):
        return dict(expected, checks=expected['checks'] + ['fixture-ui'])

    def resume(self, url, expected):
        pass


class RunnerTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(dir=os.environ['TMPDIR'])
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.app = self.root / 'app'
        self.app.mkdir()
        self.output = self.root / 'evidence'
        self.launches = []
        self.closed = []
        self.metadata = {name: 'a' * 64 for name in ('.gitignore', '.gitattributes')}
        self.snapshot = dict(complete=True, files=[], entries=[], violations=[])
        self.expected = dict(items=[], reservations=[], checks=['fixture-api'])

    @contextmanager
    def service(self, app, python, db, directory, *, port):
        self.launches.append(dict(app=app, db=db, directory=directory, port=port))
        directory.mkdir()
        try:
            yield 'http://127.0.0.1:' + str(port or 31001)
        finally:
            self.closed.append(directory.name)
            (directory / 'lifecycle.json').write_text(json.dumps(dict(
                owned_process_result=dict(owned_tree_stopped=True), log_pipes_complete=True)),
                encoding='utf-8')

    def consume(self, *, snapshots=None, exercise_error=None, audit_error=None, service=None):
        configuration = (self.app, self.output, Path('python.exe'), Path('browser.exe'),
                         self.root / 'policy.json', SimpleNamespace(sha256='b' * 64), self.metadata, [])
        snapshots = snapshots or [deepcopy(self.snapshot), deepcopy(self.snapshot)]
        with patch.object(runner, '_configuration', return_value=configuration), \
                patch.object(runner, '_audit_controls', side_effect=audit_error), \
                patch.object(runner, 'source_snapshot', side_effect=snapshots), \
                patch.object(runner, 'admit', return_value=(['fixture-source'], {})), \
                patch.object(runner, 'InventoryBrowser', OracleFixture), \
                patch.object(runner, '_free_port', return_value=31002), \
                patch.object(runner.api, 'exercise', return_value=self.expected,
                             side_effect=exercise_error), \
                patch.object(runner.api, 'same') as same, \
                patch.object(runner.api, 'sqlite_readback') as sqlite:
            result = runner.run(self.app, self.output, app_python='python.exe', browser='browser.exe',
                                nonce='a' * 32, error_policy_path='policy.json',
                                error_policy_sha256='b' * 64, metadata_sha256=self.metadata,
                                service_factory=service or self.service, browser_factory=BrowserFixture)
        self.assertEqual(json.loads((self.output / 'result.json').read_text(encoding='utf-8')), result)
        return result, same, sqlite

    def test_composition_restarts_same_database_and_preserves_explicit_limits(self):
        result, same, sqlite = self.consume()
        self.assertFalse(result['passed'])
        self.assertTrue(result['behavior_passed'])
        self.assertTrue(result['source_review_required'])
        self.assertEqual(result['status'], 'review_required')
        self.assertTrue(result['source_unchanged'] and result['controls_unchanged'])
        self.assertFalse(result['dependency_closure_frozen'] or result['model_qualified'])
        self.assertEqual([row['port'] for row in self.launches], [0, 31002])
        self.assertEqual([row['db'] for row in self.launches], [self.output / 'inventory.db'] * 2)
        self.assertEqual(self.closed, ['server-first', 'server-restart'])
        self.assertEqual(len(result['owned_cleanup']), 2)
        self.assertTrue(all(row['verified'] for row in result['owned_cleanup']))
        self.assertEqual(sqlite.call_count, 2)
        self.assertEqual(same.call_count, 1)
        self.assertEqual(len(result['checks']), len(set(result['checks'])))

    def test_application_failure_retained_only_with_unchanged_source(self):
        result, _, _ = self.consume(exercise_error=OracleFailure('seeded-api', 'seeded defect'))
        self.assertEqual(result['status'], 'application_failure')
        self.assertEqual(result['failed_check'], 'seeded-api')
        self.assertFalse(result['passed'] or result['unknown_effect'])
        self.assertEqual(self.closed, ['server-first'])
        self.assertTrue(result['source_unchanged'] and result['controls_unchanged'])

    def test_source_drift_invalidates_app_defect_but_keeps_original_reason(self):
        after = dict(self.snapshot, entries=[{'name': 'changed'}])
        result, _, _ = self.consume(snapshots=[self.snapshot, after],
                                   exercise_error=OracleFailure('seeded-api', 'seeded defect'))
        self.assertEqual(result['status'], 'infrastructure_failure')
        self.assertEqual(result['failed_check'], 'source-drift')
        self.assertEqual(result['primary_failure']['check'], 'seeded-api')
        self.assertFalse(result['source_unchanged'] or result['passed'])

    def test_postflight_control_drift_invalidates_success(self):
        error = Failure('checker-drift', 'edited checker', 'infrastructure_failure')
        result, _, _ = self.consume(audit_error=[None, error])
        self.assertEqual(result['status'], 'infrastructure_failure')
        self.assertEqual(result['failed_check'], 'checker-drift')
        self.assertFalse(result['controls_unchanged'] or result['passed'])

    def test_unknown_cleanup_overrides_earlier_application_failure(self):
        @contextmanager
        def broken(app, python, db, directory, *, port):
            directory.mkdir()
            yield 'http://127.0.0.1:31001'
        result, _, _ = self.consume(service=broken,
                                   exercise_error=OracleFailure('seeded-api', 'seeded defect'))
        self.assertEqual(result['status'], 'unknown')
        self.assertTrue(result['unknown_effect'])
        self.assertEqual(result['primary_failure']['check'], 'seeded-api')
        self.assertFalse(result['owned_cleanup'][0]['verified'])

    def test_nested_unknown_is_not_repairable(self):
        error = RuntimeError('outer')
        error.__cause__ = Failure('owned-stop', 'unverified', 'unknown')
        result = runner._failure(error)
        self.assertEqual(result['status'], 'unknown')
        self.assertFalse(result['passed'])

    def test_cancellation_is_unknown_not_a_candidate_defect(self):
        for error in (KeyboardInterrupt(), SystemExit(3)):
            with self.subTest(error=type(error).__name__):
                self.assertEqual(runner._failure(error)['status'], 'unknown')

    def test_invalid_nonce_refuses_before_creating_output(self):
        with self.assertRaises(OracleFailure) as caught:
            runner._configuration(self.app, self.output, 'python.exe', 'browser.exe', 'bad',
                                  'policy.json', 'b' * 64, self.metadata)
        self.assertEqual(caught.exception.status, 'infrastructure_failure')
        self.assertFalse(self.output.exists())

    def test_failed_check_does_not_skip_terminal_source_audit(self):
        result, _, _ = self.consume(exercise_error=ValueError('local checker failure'))
        self.assertEqual(result['status'], 'infrastructure_failure')
        self.assertEqual(result['failed_check'], 'grader-runtime')
        self.assertTrue(result['source_unchanged'] and result['controls_unchanged'])
        self.assertTrue((self.output / 'source-after.json').exists())


if __name__ == '__main__':
    unittest.main(verbosity=2)
