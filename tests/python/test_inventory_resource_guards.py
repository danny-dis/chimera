"""Deterministic teardown scheduling controls; no real browser is launched."""
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from inventory_grader import resources
from inventory_grader.api import OracleFailure


class InnerBrowser:
    def __init__(self, executable, output):
        self.on_close = lambda: None
        self.failure = None

    def __exit__(self, *exception):
        self.on_close()
        if self.failure:
            raise self.failure


class ResourceTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(dir=os.environ['TMPDIR'])
        self.addCleanup(self.temporary.cleanup)
        self.output = Path(self.temporary.name)
        with patch.object(resources, 'Browser', InnerBrowser):
            self.browser = resources.LocalBrowser('browser.exe', self.output)

    def receipt(self):
        return json.loads((self.output / 'inventory-resources.json').read_text())

    def test_late_external_resource_rejects_after_inner_lifetime_closes(self):
        self.browser.inner.on_close = lambda: setattr(self.browser, 'external', True)
        with self.assertRaises(OracleFailure) as caught:
            self.browser.__exit__(None, None, None)
        self.assertEqual((caught.exception.check, caught.exception.status),
                         ('ui-external-resource', 'application_failure'))
        self.assertTrue(self.receipt()['external_resource'])

    def test_late_route_failure_remains_infrastructure_not_app_defect(self):
        self.browser.inner.on_close = lambda: setattr(self.browser, 'route_failed', True)
        with self.assertRaises(OracleFailure) as caught:
            self.browser.__exit__(None, None, None)
        self.assertEqual(caught.exception.status, 'infrastructure_failure')
        self.assertTrue(self.receipt()['route_failed'])

    def test_late_retention_overflow_rejects(self):
        self.browser.inner.on_close = lambda: setattr(self.browser, 'overflow', True)
        with self.assertRaises(OracleFailure):
            self.browser.__exit__(None, None, None)
        self.assertTrue(self.receipt()['overflow'])

    def test_cleanup_unknown_dominates_a_late_external_resource(self):
        self.browser.inner.on_close = lambda: setattr(self.browser, 'external', True)
        self.browser.inner.failure = RuntimeError('unverified close')
        with self.assertRaises(OracleFailure) as caught:
            self.browser.__exit__(None, None, None)
        self.assertEqual(caught.exception.status, 'unknown')
        self.assertTrue(self.receipt()['external_resource'])

    def test_clean_teardown_retains_observed_empty_ledger(self):
        self.assertIsNone(self.browser.__exit__(None, None, None))
        self.assertFalse(self.receipt()['external_resource'])
        self.assertFalse(self.receipt()['route_failed'])
        self.assertEqual(self.receipt()['events'], [])


if __name__ == '__main__':
    unittest.main(verbosity=2)
