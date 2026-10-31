"""Declared runtime closure tests; no browser/model qualification."""
import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / 'scripts'), str(ROOT / 'research/factory-bridge')]
from bridge_common import canonical, file_pin
import factory_artifact_acceptance as acceptance
import frozen_check_runtime as frozen


class RuntimeTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()
        self.tree = self.root / 'runtime'
        self.tree.mkdir()
        (self.tree / 'dependency.dll').write_bytes(b'initial-runtime')

    def test_tree_manifest_detects_edit_missing_and_added_dependency(self):
        expected = frozen.tree_inventory(self.tree)
        for mode in ('edit', 'missing', 'extra'):
            with self.subTest(mode=mode):
                target = self.tree / 'dependency.dll'
                target.write_bytes(b'initial-runtime')
                if mode == 'edit':
                    target.write_bytes(b'changed-runtime')
                elif mode == 'missing':
                    target.unlink()
                else:
                    (self.tree / 'extra.pth').write_bytes(b'execute_unapproved')
                with self.assertRaises(ValueError):
                    frozen.check_tree({'root': str(self.tree), 'entries': expected})
                (self.tree / 'extra.pth').unlink(missing_ok=True)

    def test_tree_manifest_keeps_empty_directories_and_bounds(self):
        (self.tree / 'empty').mkdir()
        manifest = {'root': str(self.tree), 'entries': frozen.tree_inventory(self.tree)}
        self.assertIn('empty', manifest['entries'])
        frozen.check_tree(manifest)
        (self.tree / 'empty').rmdir()
        with self.assertRaises(ValueError):
            frozen.check_tree(manifest)
        (self.tree / 'empty').mkdir()
        with self.assertRaises(ValueError):
            frozen.tree_inventory(self.tree, max_entries=1)
        with self.assertRaises(ValueError):
            frozen.tree_inventory(self.tree, max_bytes=1)

    def test_nonobject_runtime_documents_refused(self):
        for value in (None, [], 'opaque', 1, True):
            with self.subTest(value=value):
                document = self.root / ('runtime-' + str(len(json.dumps(value))) + '.json')
                document.write_bytes(canonical(value))
                with self.assertRaises(ValueError):
                    frozen.validate_runtime(file_pin(document), self.root/'app', self.root/'output')
                self.assertFalse((self.root/'output').exists())

    def test_v2_nonobject_runtime_refused_by_real_cli_before_output(self):
        document = self.root / 'null.json'
        document.write_bytes(b'null')
        config = {'schema_version': 2, 'allow_eol': [], 'checks': [{
            'id': 'task-app', 'argv': [sys.executable, '-I', '-S', '-B', str(ROOT/'scripts/task_app_frozen.py')],
            'pins': [file_pin(sys.executable)], 'timeout_secs': 120, 'runtime': file_pin(document)}]}
        path = self.root / 'config.json'
        path.write_bytes(canonical(config))
        output = self.root / 'delivery'
        process = subprocess.run([sys.executable, '-I', '-B', str(ROOT/'scripts/factory_artifact_acceptance.py'),
                                  'run', '--config', str(path), '--config-sha256', file_pin(path)['sha256'],
                                  '--output', str(output), '--allow-trusted-local'],
                                 cwd=ROOT, capture_output=True, timeout=30)
        self.assertEqual(process.returncode, 2)
        self.assertIn(b'invalid frozen runtime', process.stderr)
        self.assertFalse(output.exists())


if __name__ == '__main__':
    unittest.main()
