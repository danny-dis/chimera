"""Physical/literal admission only; never run a candidate or claim app acceptance."""
import hashlib
import os
from pathlib import Path
import tempfile
import unittest

from bridge_common import BridgeError
from inventory_grader import admission
from inventory_grader.api import OracleFailure

FILES = {'server.py', 'storage.py', 'index.html', 'README.md', 'ACCEPTANCE.md',
         '.gitignore', '.gitattributes'}
README = '''# Local inventory
Python 3.11 or newer; standard library only.
Run python server.py --port 0 --db PATH
Replace PATH with the SQLite database file to use.
Open the announced URL in a browser.
Data persists in the SQLite file selected by --db.
GET /api/items lists stock; POST /api/items creates stock.
GET /api/reservations lists reservations; POST /api/reservations reserves stock.
PATCH /api/reservations/<id> releases a reservation.
'''
ACCEPTANCE = '''# Acceptance
These journeys describe expected behavior; no test execution is claimed here.
## Journeys
Create an item with five units, reserve three, then release the reservation.
Restart with the same --db file; the item and released reservation remain.
## Limitations
Local-only, non-production scope. No authentication or remote deployment support.
'''


class AdmissionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix='iva-', dir=os.environ['TMPDIR'])
        self.addCleanup(temporary.cleanup)
        self.home = Path(temporary.name)
        self.app = self.home / 'app'
        self.app.mkdir()
        fixture = {
            'server.py': 'import json as wire\nfrom http.server import HTTPServer\nimport storage\n'
                         'raise AssertionError("candidate must not execute")\n',
            'storage.py': 'import sqlite3\nfrom pathlib import Path\n',
            'index.html': '<!doctype html><title>Local inventory</title>\n',
            'README.md': README, 'ACCEPTANCE.md': ACCEPTANCE,
            '.gitignore': '__pycache__/\n*.sqlite3\n', '.gitattributes': '* text=auto\n',
        }
        for name, text in fixture.items():
            (self.app / name).write_bytes(text.encode('utf-8'))
        self.metadata = {name: self.digest(self.app / name)
                         for name in ('.gitignore', '.gitattributes')}

    def digest(self, path):
        return hashlib.sha256(path.read_bytes()).hexdigest()

    def physical_state(self):
        state = {}
        for path in [self.app, *sorted(self.app.rglob('*'))]:
            info = path.lstat()
            state[str(path.relative_to(self.app))] = (
                info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns,
                info.st_nlink, info.st_mode, getattr(info, 'st_file_attributes', 0),
                path.read_bytes() if path.is_file() else None)
        return state

    def snapshot(self):
        return admission.source_snapshot(self.app, self.metadata)

    def reject(self, check, fragment=None):
        before = self.physical_state()
        snapshot = self.snapshot()
        with self.assertRaises(OracleFailure) as error:
            admission.admit(self.app, snapshot)
        self.assertEqual(error.exception.check, check)
        self.assertEqual(error.exception.status, 'application_failure')
        if fragment is not None:
            self.assertIn(fragment, '; '.join(snapshot['violations']))
        self.assertEqual(before, self.physical_state())
        return snapshot, error.exception

    def test_metadata_config_returns_independent_literal_mapping(self):
        result = admission.metadata_config(self.metadata)
        self.assertEqual(result, self.metadata)
        self.assertIsNot(result, self.metadata)
        result['.gitignore'] = '0' * 64
        self.assertNotEqual(result, self.metadata)

    def test_malformed_metadata_is_infrastructure_failure(self):
        invalid = [None, [], True, False, 'metadata', 1, {},
                   {'.gitignore': '0' * 64}, {**self.metadata, 'extra': '0' * 64}]
        for name in self.metadata:
            for digest in (None, [], True, 1, '', '0' * 63, '0' * 65,
                           'G' * 64, 'A' * 64, 'sha256:' + '0' * 64, '0' * 63 + '\n'):
                invalid.append({**self.metadata, name: digest})
        for value in invalid:
            with self.subTest(value=value), self.assertRaises(OracleFailure) as error:
                admission.metadata_config(value)
            self.assertEqual(error.exception.check, 'metadata-configuration')
            self.assertEqual(error.exception.status, 'infrastructure_failure')

    def test_exact_seven_file_snapshot_records_real_pins_without_changes(self):
        before = self.physical_state()
        snapshot = self.snapshot()
        self.assertEqual(admission.APP_FILES, FILES)
        self.assertTrue(snapshot['complete'])
        self.assertEqual(snapshot['violations'], [])
        self.assertEqual([row['name'] for row in snapshot['entries']], sorted(FILES))
        self.assertEqual(snapshot['metadata_sha256'], self.metadata)
        self.assertEqual(snapshot['excluded'], 'root .git metadata only')
        self.assertEqual(len(snapshot['files']), 7)
        for pin in snapshot['files']:
            path = Path(pin['path'])
            self.assertEqual(path.parent, self.app)
            self.assertEqual(pin['sha256'], 'sha256:' + self.digest(path))
            self.assertEqual(pin['byte_len'], path.stat().st_size)
        self.assertEqual(before, self.physical_state())

    def test_positive_admission_observes_stdlib_and_meaningful_disclosed_docs(self):
        before = self.physical_state()
        checks, observed = admission.admit(self.app, self.snapshot())
        self.assertEqual(checks, ['source-layout', 'source-metadata-preserved',
                                 'source-python-syntax', 'source-stdlib-imports',
                                 'source-documentation'])
        self.assertEqual(observed['static_imports'], {
            'server.py': ['http', 'json', 'storage'], 'storage.py': ['pathlib', 'sqlite3']})
        for name, text in [('README.md', README), ('ACCEPTANCE.md', ACCEPTANCE)]:
            row = observed['documents'][name]
            self.assertEqual(row['text'], text)
            self.assertEqual(row['missing_literal_tokens'], [])
        self.assertEqual(observed['documents']['ACCEPTANCE.md']['nonempty_sections'],
                         {'Journeys': True, 'Limitations': True})
        self.assertEqual(observed['rules'], admission.DOC_RULES)
        self.assertTrue(observed['semantic_review_required'])
        self.assertIn('not universal prose judgment', observed['scope'])
        self.assertIn('not universal dynamic-import proof', observed['import_scope'])
        self.assertEqual(before, self.physical_state())

    def test_root_git_directory_or_worktree_file_is_excluded_and_preserved(self):
        git = self.app / '.git'
        git.mkdir()
        (git / 'operator-evidence').write_bytes(b'leave this evidence alone')
        before = self.physical_state()
        admission.admit(self.app, self.snapshot())
        self.assertEqual(before, self.physical_state())
        (git / 'operator-evidence').unlink()
        git.rmdir()
        git.write_bytes(b'gitdir: operator-owned-location\n')
        before = self.physical_state()
        admission.admit(self.app, self.snapshot())
        self.assertEqual(before, self.physical_state())

    def test_extra_regular_file_is_observed_rejected_and_not_deleted(self):
        (self.app / 'foreign.txt').write_bytes(b'foreign evidence')
        snapshot, _ = self.reject('source-layout', 'unexpected source file: foreign.txt')
        self.assertIn('foreign.txt', {Path(pin['path']).name for pin in snapshot['files']})
        self.assertTrue(snapshot['complete'])

    def test_each_required_file_is_mandatory(self):
        for name in sorted(FILES):
            path = self.app / name
            raw = path.read_bytes()
            with self.subTest(name=name):
                path.unlink()
                self.reject('source-layout', 'exact seven-file source layout required')
                path.write_bytes(raw)

    def test_extra_directory_is_not_descended_or_deleted(self):
        nested = self.app / 'foreign'
        nested.mkdir()
        (nested / 'evidence.txt').write_bytes(b'keep nested evidence')
        snapshot, _ = self.reject('source-layout', 'non-regular, linked or directory entry: foreign')
        self.assertNotIn('evidence.txt', {row['name'] for row in snapshot['entries']})

    def test_hardlinked_required_file_is_rejected_without_altering_either_link(self):
        source = self.app / 'index.html'
        outside = self.home / 'outside.html'
        os.link(source, outside)
        raw, info = outside.read_bytes(), outside.stat()
        snapshot, _ = self.reject('source-layout', 'non-regular, linked or directory entry: index.html')
        self.assertNotIn('index.html', {Path(pin['path']).name for pin in snapshot['files']})
        self.assertEqual(outside.read_bytes(), raw)
        self.assertEqual(outside.stat(), info)

    def test_wrong_well_formed_metadata_digest_rejects_without_repair(self):
        self.metadata['.gitignore'] = '0' * 64
        self.reject('source-layout', 'operator metadata changed: .gitignore')

    def test_missing_or_regular_file_root_is_incomplete_or_rejected(self):
        for path in (self.home / 'missing', self.app / 'server.py'):
            with self.subTest(path=path):
                snapshot = admission.source_snapshot(path, self.metadata)
                self.assertTrue(snapshot['violations'])
                with self.assertRaises(OracleFailure) as error:
                    admission.admit(path, snapshot)
                self.assertEqual(error.exception.check, 'source-layout')

    def test_file_byte_bound_marks_incomplete_without_removing_evidence(self):
        with (self.app / 'index.html').open('r+b') as stream:
            stream.truncate(admission.MAX_FILE_BYTES + 1)
        snapshot, _ = self.reject('source-layout', 'source byte limit exceeded: index.html')
        self.assertFalse(snapshot['complete'])
        self.assertNotIn('index.html', {Path(pin['path']).name for pin in snapshot['files']})

    def test_aggregate_byte_bound_applies_to_individually_bounded_files(self):
        for name in ('README.md', 'ACCEPTANCE.md', 'server.py', 'storage.py'):
            with (self.app / name).open('r+b') as stream:
                stream.truncate(admission.MAX_FILE_BYTES)
        snapshot, _ = self.reject('source-layout', 'source byte limit exceeded:')
        self.assertFalse(snapshot['complete'])
        self.assertLessEqual(sum(pin['byte_len'] for pin in snapshot['files']),
                             admission.MAX_SOURCE_BYTES)

    def test_root_entry_bound_marks_snapshot_incomplete_and_preserves_all_entries(self):
        for index in range(admission.MAX_ENTRIES + 1 - len(FILES)):
            (self.app / f'extra-{index:03}.txt').write_bytes(b'evidence')
        snapshot, _ = self.reject('source-layout', 'root entry limit exceeded')
        self.assertFalse(snapshot['complete'])
        self.assertLessEqual(len(snapshot['entries']), admission.MAX_ENTRIES)

    def test_python_syntax_and_static_import_failures_are_specific(self):
        for name in ('server.py', 'storage.py'):
            path, original = self.app / name, (self.app / name).read_bytes()
            for raw, check in [(b'def broken(:\n', 'source-python-syntax'),
                               (b'import requests\n', 'source-stdlib-imports'),
                               (b'from . import storage\n', 'source-stdlib-imports')]:
                with self.subTest(name=name, raw=raw):
                    path.write_bytes(raw)
                    self.reject(check)
            path.write_bytes(original)

    def test_each_disclosed_documentation_token_is_required(self):
        for name, original in [('README.md', README), ('ACCEPTANCE.md', ACCEPTANCE)]:
            for token in admission.DOC_RULES[name]:
                with self.subTest(name=name, token=token):
                    (self.app / name).write_bytes(original.replace(token, '').encode())
                    _, error = self.reject('source-documentation')
                    self.assertIn(token, error.observations['documents'][name]['missing_literal_tokens'])
            (self.app / name).write_bytes(original.encode())

    def test_acceptance_sections_must_exist_and_have_content(self):
        for heading in ('Journeys', 'Limitations'):
            for replacement in ('## Other\n', '## ' + heading + '\n\n## Other\n'):
                with self.subTest(heading=heading, replacement=replacement):
                    text = ACCEPTANCE.replace('## ' + heading + '\n', replacement)
                    (self.app / 'ACCEPTANCE.md').write_bytes(text.encode())
                    _, error = self.reject('source-documentation')
                    self.assertFalse(error.observations['documents']['ACCEPTANCE.md']
                                     ['nonempty_sections'][heading])

    def test_documents_require_utf8(self):
        for name in ('README.md', 'ACCEPTANCE.md'):
            path, original = self.app / name, (self.app / name).read_bytes()
            with self.subTest(name=name):
                path.write_bytes(b'\xff')
                self.reject('source-documentation')
            path.write_bytes(original)

    def test_pin_drift_after_snapshot_is_rejected_without_repair(self):
        snapshot = self.snapshot()
        (self.app / 'server.py').write_bytes(b'import os\n')
        before = self.physical_state()
        with self.assertRaises(OracleFailure) as error:
            admission.admit(self.app, snapshot)
        self.assertIsInstance(error.exception.__cause__, BridgeError)
        self.assertEqual(str(error.exception.__cause__), 'pinned file drift')
        self.assertEqual(before, self.physical_state())


if __name__ == '__main__':
    unittest.main(verbosity=2)
