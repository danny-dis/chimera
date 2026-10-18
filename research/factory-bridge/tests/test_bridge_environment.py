"""The configured temporary boundary must survive nested bridge processes."""
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from bridge_common import capture


class EnvironmentContractTests(unittest.TestCase):
    def test_nested_capture_preserves_explicit_scratch_directory(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary).resolve()
            with patch.dict(os.environ, {'TMPDIR': str(directory)}):
                result = capture([sys.executable, '-c',
                                  'import os; print(os.environ.get("TMPDIR", "missing"))'],
                                 directory / 'capture', timeout=30)
            self.assertEqual(result['exit_code'], 0)
            self.assertFalse(result['unknown_effect'])
            self.assertEqual(result['stdout'].decode().strip(), str(directory))


if __name__ == '__main__':
    unittest.main()
