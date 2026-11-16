"""Actual configuration admission, never interpreter/browser dispatch."""
import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile
import unittest

from inventory_grader import runner
from inventory_grader.api import OracleFailure


class ConfigurationTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(dir=os.environ['TMPDIR'])
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.app = self.root / 'app'
        self.app.mkdir()
        self.output = self.root / 'output'
        self.policy = self.root / 'policy.json'
        selected = Path(__file__).resolve().parents[2] / '.hermes/plans/inventory-error-presentation-v1.json'
        self.policy.write_bytes(selected.read_bytes())
        self.digest = hashlib.sha256(self.policy.read_bytes()).hexdigest()
        self.metadata = {name: 'a' * 64 for name in ('.gitignore', '.gitattributes')}

    def configure(self, **changes):
        values = dict(app=self.app, output=self.output, python=Path(sys.executable),
                      browser=Path(sys.executable), nonce='a' * 32, policy_path=self.policy,
                      policy_sha=self.digest, metadata=self.metadata)
        values.update(changes)
        return runner._configuration(**values)

    def refused(self, **changes):
        with self.assertRaises(OracleFailure) as caught:
            self.configure(**changes)
        self.assertEqual(caught.exception.status, 'infrastructure_failure')
        self.assertFalse(self.output.exists())
        return caught.exception

    def test_valid_configuration_pins_actual_bytes_without_output_or_dispatch(self):
        result = self.configure()
        app, output, python, browser, path, policy, metadata, pins = result
        self.assertEqual(app, self.app)
        self.assertEqual(output, self.output)
        self.assertEqual(python, browser, 'Same real executable is a config-only fixture, not browser readiness')
        self.assertEqual(path, self.policy)
        self.assertEqual(policy.sha256, self.digest)
        self.assertEqual(metadata, self.metadata)
        self.assertTrue(pins)
        self.assertEqual(len(pins), len({pin['path'] for pin in pins}))
        for pin in pins:
            raw = Path(pin['path']).read_bytes()
            self.assertEqual(pin['sha256'], 'sha256:' + hashlib.sha256(raw).hexdigest())
            self.assertEqual(pin['byte_len'], len(raw))
        self.assertFalse(self.output.exists())

    def test_policy_digest_mismatch_refuses_without_creating_output(self):
        self.refused(policy_sha='0' * 64)

    def test_nonobject_policy_refuses_with_matching_raw_digest(self):
        self.policy.write_bytes(b'null')
        self.refused(policy_sha=hashlib.sha256(b'null').hexdigest())

    def test_wrong_metadata_shape_is_not_an_application_defect(self):
        for metadata in (None, [], True, {}, {'.gitignore': 'a' * 64}):
            with self.subTest(metadata=metadata):
                self.refused(metadata=metadata)

    def test_candidate_owned_policy_is_refused(self):
        policy = self.app / 'policy.json'
        policy.write_bytes(self.policy.read_bytes())
        self.refused(policy_path=policy)

    def test_nested_candidate_evidence_is_refused(self):
        self.refused(output=self.app / 'evidence')
        self.assertFalse((self.app / 'evidence').exists())

    def test_checker_owned_candidate_is_refused(self):
        self.refused(app=Path(runner.__file__).parent)

    def test_missing_interpreter_does_not_create_output(self):
        self.refused(python=self.root / 'absent.exe')

    def test_batch_interpreter_is_refused_even_when_file_exists(self):
        batch = self.root / 'python.cmd'
        batch.write_bytes(b'not executed')
        self.refused(python=batch)

    def test_existing_output_and_evidence_are_preserved(self):
        self.output.mkdir()
        marker = self.output / 'foreign.txt'
        marker.write_bytes(b'preserve')
        with self.assertRaises(OracleFailure) as caught:
            self.configure()
        self.assertEqual(caught.exception.status, 'infrastructure_failure')
        self.assertEqual(marker.read_bytes(), b'preserve')


if __name__ == '__main__':
    unittest.main(verbosity=2)
