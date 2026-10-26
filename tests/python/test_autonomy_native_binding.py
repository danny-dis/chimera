"""Controlled-build reuse invariants; actual binding is also exercised natively."""
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / 'research/autonomy'), str(ROOT / 'research/factory-bridge')]
import native_binding
from bridge_common import new_json


class NativeBindingTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()
        self.origin = self.root / 'built'
        self.consumer = self.root / 'consumer'
        self.origin.mkdir()
        self.consumer.mkdir()
        self.receipt = self.root / 'receipt.json'
        new_json(self.receipt, {'source_root': str(self.origin), 'source_before': {'a.rs': 'a' * 64}})

    def test_equal_inventory_preserves_original_build_root_and_honest_reuse(self):
        with patch.object(native_binding, 'verify_component_build', return_value={'factory': {'path': 'opaque'}}) as verify, patch.object(native_binding, 'native_inventory', return_value={'a.rs': 'a' * 64}):
            result = native_binding.verify_native(self.receipt, 'factory', self.consumer)
        self.assertTrue(result['passed'])
        self.assertFalse(result['rebuilt_here'])
        self.assertEqual(str(self.origin), result['built_source_root'])
        self.assertEqual(str(self.consumer), result['consuming_source_root'])
        verify.assert_called_once_with(self.receipt, self.origin)

    def test_source_addition_or_change_is_not_admitted(self):
        for inventory in ({'a.rs': 'b' * 64}, {'a.rs': 'a' * 64, 'new.rs': 'c' * 64}, {}):
            with self.subTest(inventory=inventory), patch.object(native_binding, 'verify_component_build', return_value={'factory': {}}), patch.object(native_binding, 'native_inventory', return_value=inventory):
                with self.assertRaises(ValueError):
                    native_binding.verify_native(self.receipt, 'factory', self.consumer)

    def test_failed_original_build_verification_is_not_bypassed(self):
        with patch.object(native_binding, 'verify_component_build', side_effect=ValueError('bad Cargo evidence')):
            with self.assertRaisesRegex(ValueError, 'bad Cargo evidence'):
                native_binding.verify_native(self.receipt, 'factory', self.consumer)

    def test_unknown_role_rejected_without_file_access(self):
        with self.assertRaises(ValueError):
            native_binding.verify_native(self.root / 'absent', 'model', self.consumer)


if __name__ == '__main__':
    unittest.main()
