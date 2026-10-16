"""Offline regression for type-substituted persisted comparison metadata."""
import copy
import json
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
from ree_ai_qualification import bind_comparison


class PersistedReceiptTypes(unittest.TestCase):
    def test_bool_integer_and_float_substitutions_are_not_equal(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            identity = {'candidate_root': str(root)}
            receipt = {'run_identity': identity, 'scenarios': [], 'integrity_verified': True,
                       'counts': {'verified': 1, 'duration': 1.0}, 'flags': [False]}
            path = root / 'receipt.json'
            path.write_text(json.dumps(receipt))
            bind_comparison(receipt, path, identity, [])
            variants = [dict(receipt, integrity_verified=1),
                        dict(receipt, counts={'verified': True, 'duration': 1.0}),
                        dict(receipt, counts={'verified': 1, 'duration': 1}),
                        dict(receipt, flags=[0])]
            for changed in variants:
                with self.subTest(changed=changed):
                    path.write_text(json.dumps(changed))
                    with self.assertRaisesRegex(RuntimeError, 'persisted comparison'):
                        bind_comparison(receipt, path, identity, [])

    def test_json_key_order_and_whitespace_do_not_change_identity(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            identity = {'candidate_root': str(root)}
            receipt = {'scenarios': [], 'run_identity': identity, 'integrity_verified': True}
            path = root / 'receipt.json'
            path.write_text(json.dumps(copy.deepcopy(receipt), indent=4, sort_keys=True))
            bind_comparison(receipt, path, identity, [])


if __name__ == '__main__':
    unittest.main()
