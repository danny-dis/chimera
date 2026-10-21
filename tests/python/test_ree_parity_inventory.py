"""Pinned inventory tests; no provider execution or qualification evidence."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/ree_inventory.py"


class InventoryTests(unittest.TestCase):
    def test_inventory_validator_exists(self):
        self.assertTrue(SCRIPT.is_file(), "missing pinned inventory implementation")

    def load_api(self):
        spec = importlib.util.spec_from_file_location("ree_inventory", SCRIPT)
        api = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(api)
        return api

    def data(self):
        return json.loads((ROOT / "tasks/ree/parity.json").read_text(encoding="utf-8"))

    def test_inventory_reconciles_every_contract_and_cli(self):
        api = self.load_api()
        data = self.data()
        api.validate(data)
        self.assertEqual(len(data["operations"]), 170)
        self.assertTrue(data["source_reconciliation"]["source_only_cli"])
        self.assertFalse(data["source_reconciliation"]["release_equals_source"])
        self.assertFalse(any(x["qualified"] for x in data["operations"]))

    def test_missing_duplicate_effect_and_mapping_tampering_rejected(self):
        api = self.load_api()
        for kind in ("missing", "duplicate", "effect", "mapping", "qualification", "source"):
            with self.subTest(kind=kind):
                d = self.data()
                if kind == "missing":
                    d["operations"].pop()
                elif kind == "duplicate":
                    d["operations"][1] = copy.deepcopy(d["operations"][0])
                elif kind == "effect":
                    d["operations"][0]["effects"]["mutatesTarget"] = "false"
                elif kind == "mapping":
                    d["cli"][0]["operations"] = ["invented_operation"]
                elif kind == "qualification":
                    d["operations"][0]["qualified"] = True
                else:
                    d["source_reconciliation"]["source_only_cli"] = []
                with self.assertRaises(ValueError):
                    api.validate(d)

    def test_source_hash_validation_detects_modified_bytes(self):
        import tempfile
        api = self.load_api()
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "a.js").write_bytes(b"real")
            digest = api.sha256(b"real")
            api.validate_files(root, [{"path": "a.js", "sha256": digest}])
            (root / "a.js").write_bytes(b"changed")
            with self.assertRaises(ValueError):
                api.validate_files(root, [{"path": "a.js", "sha256": digest}])
            with self.assertRaises(ValueError):
                api.validate_files(root, [{"path": "../a.js", "sha256": digest}])


if __name__ == "__main__":
    unittest.main()
