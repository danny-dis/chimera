"""Real CLI preflight fixtures with a blocked network boundary; never publish."""
import importlib.util
from pathlib import Path
import runpy
import sys
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
DIRECTORY = ROOT / 'examples/generated_publication'
FROZEN = Path('C:/Users/pc/Documents/projects/ghost-autonomy/scripts')
sys.path[:0] = [str(DIRECTORY), str(FROZEN)]
spec = importlib.util.spec_from_file_location('native_output_fixtures',
    ROOT / 'tests/python/test_native_publication_admission.py')
FIXTURES = importlib.util.module_from_spec(spec)
spec.loader.exec_module(FIXTURES)


class PublicationOutputTests(unittest.TestCase):
    def setUp(self):
        self.fixture = FIXTURES.NativeAdmissionTests()
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)
        self.fixture.admit()
        self.pin = FIXTURES.pin(self.fixture.document)

    def invoke(self, output):
        argv = [str(DIRECTORY / 'run_publication.py'), '--qualification',
                str(self.fixture.document), '--qualification-sha256', self.pin['sha256'][7:],
                '--name', 'native-output-fixture', '--authorize-zoey', '--output', str(output)]
        with patch.object(sys, 'argv', argv), patch(
                'task_app_grader.owned_process.OwnedProcess',
                side_effect=RuntimeError('BLOCKED_NETWORK_BOUNDARY')) as boundary:
            try:
                runpy.run_path(argv[0], run_name='__main__')
            except BaseException as error:
                return error, boundary.call_count
        self.fail('CLI must not reach live network in this fixture')

    def test_explicit_attempt_directory_is_used_before_blocked_network(self):
        output = self.fixture.root / 'owned-attempt'
        error, calls = self.invoke(output)
        self.assertIsInstance(error, RuntimeError, 'CLI is missing explicit output admission')
        self.assertIn('BLOCKED_NETWORK_BOUNDARY', str(error))
        self.assertEqual(calls, 1)
        self.assertTrue((output / 'intent.json').is_file())
        self.assertTrue((output / 'control/qualification.json').is_file())
        self.assertEqual((output / 'control/qualification.json').read_bytes(),
                         self.fixture.document.read_bytes())


    def test_existing_attempt_directory_is_preserved_before_network(self):
        output = self.fixture.root / 'owned-attempt'
        output.mkdir()
        marker = output / 'preserved.txt'
        marker.write_bytes(b'previous attempt must not be adopted')
        error, calls = self.invoke(output)
        self.assertIsInstance(error, FileExistsError)
        self.assertEqual(calls, 0)
        self.assertEqual(marker.read_bytes(), b'previous attempt must not be adopted')
        self.assertFalse((output / 'intent.json').exists())

    def test_candidate_owned_output_is_refused_before_creation(self):
        output = self.fixture.source / 'attempt'
        error, calls = self.invoke(output)
        self.assertIn('outside accepted source', str(error))
        self.assertEqual(calls, 0)
        self.assertFalse(output.exists())

    def test_relative_output_is_refused_before_creation(self):
        error, calls = self.invoke(Path('not-an-absolute-attempt'))
        self.assertIn('absolute', str(error))
        self.assertEqual(calls, 0)

    def test_junction_parent_is_refused_without_writing_target(self):
        import os
        import subprocess
        actual = self.fixture.root / 'actual-parent'
        actual.mkdir()
        alias = self.fixture.root / 'redirected-parent'
        if os.name == 'nt':
            subprocess.run([os.environ['COMSPEC'], '/D', '/C', 'mklink', '/J',
                            str(alias), str(actual)], check=True, capture_output=True, timeout=10)
            self.addCleanup(alias.rmdir)
        else:
            alias.symlink_to(actual, target_is_directory=True)
            self.addCleanup(alias.unlink)
        error, calls = self.invoke(alias / 'attempt')
        self.assertIn('must not be redirected', str(error))
        self.assertEqual(calls, 0)
        self.assertFalse((actual / 'attempt').exists())


if __name__ == '__main__':
    unittest.main()
