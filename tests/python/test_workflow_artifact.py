"""Real Git checkout identity checks; no provider or network needed."""
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[2] / 'scripts/workflow_artifact.py'


class ArtifactTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.source = self.root / 'source'
        self.source.mkdir()
        self.git(self.source, 'init', '-q')
        for key, value in [('user.name', 'Fixture'), ('user.email', 'fixture@example.invalid'),
                           ('commit.gpgsign', 'false'), ('core.autocrlf', 'false')]:
            self.git(self.source, 'config', key, value)
        (self.source / 'app.py').write_bytes(b'print("working")\n')
        (self.source / 'README.md').write_bytes(b'Documented startup\nSecond line\n')
        self.git(self.source, 'add', 'app.py', 'README.md')
        self.git(self.source, 'commit', '-qm', 'fixture')
        self.commit = self.git(self.source, 'rev-parse', 'HEAD').strip().decode()
        self.artifact = self.root / 'artifact'
        self.git(self.root, '-c', 'core.autocrlf=true', 'clone', '-q', '--no-hardlinks',
                 str(self.source), str(self.artifact))
        spec = importlib.util.spec_from_file_location('workflow_artifact', SCRIPT)
        self.module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.module)

    def git(self, directory, *args):
        return subprocess.check_output(['git', '-C', str(directory), *args], stderr=subprocess.PIPE)

    def test_eol_conversion_is_explicit_not_application_acceptance(self):
        report = self.module.compare_export(self.source, self.artifact, self.commit,
                                            eol_paths=('app.py', 'README.md'))
        self.assertTrue(report['passed'])
        self.assertEqual(report['commit'], self.commit)
        self.assertFalse(report['runtime_qualified'])
        self.assertEqual(set(report['eol_only_differences']), {'app.py', 'README.md'})
        self.assertNotEqual(report['source_sha256'], report['artifact_sha256'])

    def test_strict_default_rejects_changed_working_bytes(self):
        with self.assertRaisesRegex(ValueError, 'working bytes differ'):
            self.module.compare_export(self.source, self.artifact, self.commit)

    def test_matching_hidden_edits_do_not_match_accepted_blob(self):
        for repo in (self.source, self.artifact):
            self.git(repo, 'update-index', '--assume-unchanged', 'app.py')
            (repo / 'app.py').write_bytes(b'print("tampered")\n')
        with self.assertRaisesRegex(ValueError, 'working file differs from accepted blob'):
            self.module.compare_export(self.source, self.artifact, self.commit,
                                       eol_paths=('README.md',))

    def test_untracked_output_is_not_a_clean_export(self):
        (self.artifact / 'unexpected.txt').write_bytes(b'extra')
        with self.assertRaisesRegex(ValueError, 'checkout is not clean'):
            self.module.compare_export(self.source, self.artifact, self.commit,
                                       eol_paths=('app.py', 'README.md'))

    def test_invalid_commit_is_not_repaired_or_resolved(self):
        for commit in ('HEAD', self.commit[:7], self.commit.upper(), ' ' + self.commit):
            with self.subTest(commit=commit), self.assertRaisesRegex(ValueError, 'object ID'):
                self.module.compare_export(self.source, self.artifact, commit)

    def test_only_delivery_paths_get_eol_permission(self):
        with self.assertRaisesRegex(ValueError, 'working bytes differ: app.py'):
            self.module.compare_export(self.source, self.artifact, self.commit,
                                       eol_paths=('README.md',))

    def test_invalid_allowlist_path_is_rejected(self):
        for name in ('../', '/', '.', 'README.md/../', 'C:/', '', 'app\\\\'):
            with self.subTest(name=name), self.assertRaisesRegex(ValueError, 'relative path'):
                self.module.compare_export(self.source, self.artifact, self.commit,
                                           eol_paths=(name,))

    def test_cli_returns_machine_readable_identity_without_accepting_runtime(self):
        result = subprocess.run([sys.executable, '-B', str(SCRIPT), '--source', str(self.source),
                                 '--artifact', str(self.artifact), '--commit', self.commit,
                                 '--allow-eol', 'README.md', '--allow-eol', 'app.py'],
                                capture_output=True, text=True, timeout=60)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(result.stdout.strip(), 'CLI emitted no identity receipt')
        self.assertFalse(json.loads(result.stdout)['runtime_qualified'])

    def test_cli_content_failure_is_nonzero_and_machine_readable(self):
        result = subprocess.run([sys.executable, '-B', str(SCRIPT), '--source', str(self.source),
                                 '--artifact', str(self.artifact), '--commit', self.commit],
                                capture_output=True, text=True, timeout=60)
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(json.loads(result.stdout)['passed'])

    def plain_checkouts(self):
        for repo in (self.source, self.artifact):
            self.git(repo, 'config', 'core.autocrlf', 'false')
            (repo / 'app.py').write_bytes(b'print("working")\n')
            (repo / 'README.md').write_bytes(b'Documented startup\nSecond line\n')
            self.git(repo, 'add', '--renormalize', 'app.py', 'README.md')
            self.git(repo, 'diff', '--cached', '--exit-code')

    def test_replacement_refs_cannot_substitute_accepted_commit(self):
        self.plain_checkouts()
        (self.source / 'app.py').write_bytes(b'print("replacement")\n')
        self.git(self.source, 'add', 'app.py')
        self.git(self.source, 'commit', '-qm', 'replacement')
        replacement = self.git(self.source, 'rev-parse', 'HEAD').strip().decode()
        self.git(self.artifact, 'fetch', '-q', str(self.source), replacement)
        self.git(self.artifact, 'checkout', '-q', '--detach', replacement)
        for repo in (self.source, self.artifact):
            self.git(repo, 'replace', self.commit, replacement)
            self.git(repo, 'update-ref', 'HEAD', self.commit)
            self.assertFalse(self.git(repo, 'status', '--porcelain'))
        with self.assertRaises(ValueError):
            self.module.compare_export(self.source, self.artifact, self.commit)

    def test_non_utf8_binary_cannot_be_an_eol_exception(self):
        self.plain_checkouts()
        (self.source / 'binary.dat').write_bytes(b'\xff\xfe\xfdDATA\r\nEND')
        self.git(self.source, 'add', 'binary.dat')
        self.git(self.source, 'commit', '-qm', 'binary')
        commit = self.git(self.source, 'rev-parse', 'HEAD').strip().decode()
        self.git(self.artifact, 'fetch', '-q', str(self.source), commit)
        self.git(self.artifact, 'checkout', '-q', '--detach', commit)
        self.git(self.artifact, 'update-index', '--assume-unchanged', 'binary.dat')
        (self.artifact / 'binary.dat').write_bytes(b'\xff\xfe\xfdDATA\nEND')
        with self.assertRaises(ValueError):
            self.module.compare_export(self.source, self.artifact, commit,
                                       eol_paths=('binary.dat',))

    def test_matching_unapproved_eol_drift_from_blob_is_rejected(self):
        self.plain_checkouts()
        for repo in (self.source, self.artifact):
            self.git(repo, 'update-index', '--assume-unchanged', 'app.py')
            (repo / 'app.py').write_bytes(b'print("working")\r\n')
        with self.assertRaises(ValueError):
            self.module.compare_export(self.source, self.artifact, self.commit)

    def test_frozen_source_manifest_pins_accepted_working_representation(self):
        self.plain_checkouts()
        for repo in (self.source, self.artifact):
            self.git(repo, 'update-index', '--assume-unchanged', 'app.py')
            (repo / 'app.py').write_bytes(b'print("working")\r\n')
        pins = {name: hashlib.sha256((self.source / name).read_bytes()).hexdigest()
                for name in ('app.py', 'README.md')}
        report = self.module.compare_export(self.source, self.artifact, self.commit,
                                            expected_source_sha256=pins)
        self.assertTrue(report['passed'])
        (self.artifact / 'app.py').write_bytes(b'print("working")\n')
        with self.assertRaises(ValueError):
            self.module.compare_export(self.source, self.artifact, self.commit,
                                       expected_source_sha256=pins)
        (self.source / 'app.py').write_bytes(b'print("working")\n')
        with self.assertRaises(ValueError):
            self.module.compare_export(self.source, self.artifact, self.commit,
                                       expected_source_sha256=pins)

    def manifest_cli(self, document):
        manifest = self.root / 'operator-manifest.json'
        manifest.write_text(json.dumps(document), encoding='utf-8')
        return subprocess.run([sys.executable, '-B', str(SCRIPT), '--source', str(self.source),
                               '--artifact', str(self.artifact), '--commit', self.commit,
                               '--source-manifest', str(manifest)],
                              capture_output=True, text=True, timeout=60)

    def test_cli_null_manifest_never_downgrades_to_unpinned_policy(self):
        self.plain_checkouts()
        result = self.manifest_cli(None)
        self.assertNotEqual(result.returncode, 0, result.stdout)
        report = json.loads(result.stdout)
        self.assertFalse(report['passed'])
        self.assertIn('manifest', report['error'])

    def test_cli_complete_manifest_retains_pinned_policy(self):
        self.plain_checkouts()
        pins = {name: hashlib.sha256((self.source / name).read_bytes()).hexdigest()
                for name in ('app.py', 'README.md')}
        result = self.manifest_cli(pins)
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(json.loads(result.stdout)['source_identity_policy'],
                         'frozen-working-byte-manifest')


if __name__ == '__main__':
    unittest.main()
