"""Snapshot race guards: real hashing with controlled post-hash mutations."""
import hashlib
import os
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from bridge_common import BridgeError
from inventory_grader import admission
from inventory_grader.api import OracleFailure

OBSERVATIONS = []


class SnapshotIdentityTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix='snapshot-id-', dir=os.environ['TMPDIR'])
        self.addCleanup(temporary.cleanup)
        self.home = Path(temporary.name)
        self.app = self.home / 'app'
        self.app.mkdir()
        fixture = {
            'server.py': b'import storage\nraise AssertionError("must not execute")\n',
            'storage.py': b'import sqlite3\n',
            'index.html': b'<!doctype html><title>Inventory</title>\n',
            'README.md': ('\n'.join(admission.DOC_RULES['README.md']) + '\n').encode(),
            'ACCEPTANCE.md': (admission.DOC_RULES['ACCEPTANCE.md'][0]
                              + '\n## Journeys\nCreate, reserve, release, restart.\n'
                              + '## Limitations\nLocal-only, non-production.\n').encode(),
            '.gitignore': b'__pycache__/\n', '.gitattributes': b'* text=auto\n',
        }
        for name, raw in fixture.items():
            (self.app / name).write_bytes(raw)
        self.metadata = {name: hashlib.sha256(fixture[name]).hexdigest()
                         for name in ('.gitignore', '.gitattributes')}
        self.original_bytes = fixture
        self.target = self.app / 'index.html'

    def snapshot_with(self, mutation):
        real_pin = admission.file_pin
        observed = []

        def controlled_pin(path):
            before = path.lstat()
            pin = real_pin(path)
            # Normalize incidental read access times; only the selected mutation varies.
            os.utime(path, ns=(before.st_atime_ns, before.st_mtime_ns))
            if path == self.target:
                mutation(path, before)
                after = path.lstat()
                observed.append(dict(pin=pin, before=admission._identity(before),
                                     after=admission._identity(after),
                                     atime_before_ns=before.st_atime_ns,
                                     atime_after_ns=after.st_atime_ns))
            return pin

        with patch.object(admission, 'file_pin', side_effect=controlled_pin):
            snapshot = admission.source_snapshot(self.app, self.metadata)
        self.assertEqual(len(observed), 1)
        OBSERVATIONS.append(dict(test=self.id(), observations=observed, snapshot=snapshot))
        return snapshot, observed[0]

    def assert_refused(self, snapshot):
        self.assertFalse(snapshot['complete'])
        self.assertIn('physical source read failed: OSError', snapshot['violations'])
        with self.assertRaises(OracleFailure) as error:
            admission.admit(self.app, snapshot)
        self.assertEqual(error.exception.check, 'source-layout')

    def test_access_time_only_change_accepts_unchanged_real_bytes(self):
        def touch_access(path, before):
            os.utime(path, ns=(before.st_atime_ns + 2_000_000_000, before.st_mtime_ns))

        snapshot, observed = self.snapshot_with(touch_access)
        actual = {name: (self.app / name).read_bytes() for name in self.original_bytes}
        self.assertEqual(actual, self.original_bytes)
        self.assertEqual(observed['before'], observed['after'])
        self.assertNotEqual(observed['atime_before_ns'], observed['atime_after_ns'])
        self.assertEqual(observed['pin']['sha256'],
                         'sha256:' + hashlib.sha256(actual['index.html']).hexdigest())
        OBSERVATIONS[-1]['all_app_bytes_unchanged'] = True
        OBSERVATIONS[-1]['app_sha256'] = {
            name: hashlib.sha256(raw).hexdigest() for name, raw in actual.items()}
        self.assertTrue(snapshot['complete'], snapshot['violations'])
        self.assertEqual(snapshot['violations'], [])
        checks, _ = admission.admit(self.app, snapshot)
        self.assertIn('source-layout', checks)
        self.assertIn('source-documentation', checks)

    def test_content_growth_during_snapshot_is_rejected(self):
        def grow(path, before):
            path.write_bytes(self.original_bytes['index.html'] + b'changed')
            os.utime(path, ns=(before.st_atime_ns, before.st_mtime_ns))

        snapshot, observed = self.snapshot_with(grow)
        self.assertNotEqual(observed['before']['size'], observed['after']['size'])
        self.assert_refused(snapshot)

    def test_modification_time_only_change_is_rejected(self):
        def touch_modified(path, before):
            os.utime(path, ns=(before.st_atime_ns, before.st_mtime_ns + 2_000_000_000))

        snapshot, observed = self.snapshot_with(touch_modified)
        self.assertNotEqual(observed['before']['mtime_ns'], observed['after']['mtime_ns'])
        self.assertEqual(self.target.read_bytes(), self.original_bytes['index.html'])
        self.assert_refused(snapshot)

    def test_same_bytes_replacement_inode_is_rejected(self):
        def replace(path, before):
            replacement = self.home / 'replacement.html'
            replacement.write_bytes(self.original_bytes['index.html'])
            os.utime(replacement, ns=(before.st_atime_ns, before.st_mtime_ns))
            os.replace(replacement, path)

        snapshot, observed = self.snapshot_with(replace)
        self.assertNotEqual(observed['before']['inode'], observed['after']['inode'])
        self.assertEqual(observed['before']['size'], observed['after']['size'])
        self.assertEqual(observed['before']['mtime_ns'], observed['after']['mtime_ns'])
        self.assertEqual(self.target.read_bytes(), self.original_bytes['index.html'])
        self.assert_refused(snapshot)

    def test_new_hardlink_during_snapshot_is_rejected(self):
        def link(path, before):
            os.link(path, self.home / 'outside.html')

        snapshot, observed = self.snapshot_with(link)
        self.assertEqual(observed['before']['links'], 1)
        self.assertEqual(observed['after']['links'], 2)
        self.assert_refused(snapshot)

    def test_device_mode_and_attributes_changes_are_individually_rejected(self):
        real_lstat = Path.lstat
        for field, mask in (('st_dev', 1), ('st_mode', 0o200), ('st_file_attributes', 0x20)):
            with self.subTest(field=field):
                changed = False

                def mutate(path, before):
                    nonlocal changed
                    changed = True

                def controlled_lstat(path, *args, **kwargs):
                    info = real_lstat(path, *args, **kwargs)
                    if changed and path == self.target:
                        values = {name: getattr(info, name) for name in (
                            'st_dev', 'st_ino', 'st_size', 'st_mtime_ns', 'st_atime_ns',
                            'st_nlink', 'st_mode')}
                        values['st_file_attributes'] = getattr(info, 'st_file_attributes', 0)
                        values[field] ^= mask
                        return SimpleNamespace(**values)
                    return info

                # These stat-only changes are simulated; hashing still reads real bytes.
                with patch.object(Path, 'lstat', controlled_lstat):
                    snapshot, observed = self.snapshot_with(mutate)
                changed_keys = {key for key in observed['before']
                                if observed['before'][key] != observed['after'][key]}
                expected = {'st_dev': 'device', 'st_mode': 'mode',
                            'st_file_attributes': 'attributes'}[field]
                self.assertEqual(changed_keys, {expected})
                self.assert_refused(snapshot)

    def test_same_length_content_drift_after_snapshot_remains_rejected(self):
        snapshot, _ = self.snapshot_with(lambda path, before: None)
        self.assertTrue(snapshot['complete'], snapshot['violations'])
        before = self.target.lstat()
        raw = self.original_bytes['index.html']
        self.target.write_bytes(b'X' + raw[1:])
        os.utime(self.target, ns=(before.st_atime_ns, before.st_mtime_ns))
        self.assertEqual(admission._identity(before), admission._identity(self.target.lstat()))
        # Admit reads only Python/docs; explicitly exercise the retained HTML content pin.
        with self.assertRaisesRegex(BridgeError, '^pinned file drift$'):
            admission._read(next(pin for pin in snapshot['files']
                                 if Path(pin['path']).name == 'index.html'))


if __name__ == '__main__':
    unittest.main(verbosity=2)
