from pathlib import Path
import tempfile
import unittest
from factory_mote_worker import prepare_workspace


class PreparationTests(unittest.TestCase):
    def test_new_nested_file_is_declared_missing_and_parent_exists(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            existing, missing = prepare_workspace(root, ['cmd/worker/main.go'])
            self.assertEqual(existing, [])
            self.assertEqual(missing, ['cmd/worker/main.go'])
            self.assertTrue((root / 'cmd/worker').is_dir())
            self.assertFalse((root / 'cmd/worker/main.go').exists())

    def test_existing_bytes_are_preserved(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / 'file.go').write_bytes(b'unchanged\n')
            self.assertEqual(prepare_workspace(root, ['file.go']), (['file.go'], []))
            self.assertEqual((root / 'file.go').read_bytes(), b'unchanged\n')

    def test_escape_refused_before_creating_any_directory(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            with self.assertRaises(ValueError):
                prepare_workspace(root, ['../escape/owned.go'])
            self.assertEqual(list(root.iterdir()), [])


if __name__ == '__main__':
    unittest.main(verbosity=2)
