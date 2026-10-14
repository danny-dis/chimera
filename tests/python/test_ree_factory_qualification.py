"""Negative qualification guards; temporary synthetic files, never live-provider evidence."""
import importlib.util
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

ROOT = pathlib.Path(__file__).resolve().parents[2]
SCRIPTS = ROOT / "scripts"
sys.path.insert(0, str(SCRIPTS))
spec = importlib.util.spec_from_file_location("ree_qualification", SCRIPTS / "verify_ree_factory.py")
qualification = importlib.util.module_from_spec(spec)
spec.loader.exec_module(qualification)


class QualificationGuards(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = pathlib.Path(self.temp.name)
        scripts = self.root / "scripts"
        scripts.mkdir()
        for name in ["verify_ree_factory.py", "verify_ree.py"]:
            shutil.copyfile(SCRIPTS / name, scripts / name)
        self.target = self.root / "examples/ree/search-app"
        self.target.mkdir(parents=True)
        (self.target / "main.js").write_text("// synthetic non-executed fixture", encoding="utf-8")
        self.script = scripts / "verify_ree_factory.py"

    def argv(self, output):
        return [str(self.script), "--node", str(self.root / "node.exe"),
                "--rea", str(self.root / "rea.mjs"), "--factory-root", str(output)]

    def test_optimized_execution_rejected_before_any_write(self):
        output = self.root / "new-records"
        run = subprocess.run([sys.executable, "-O", *self.argv(output)], capture_output=True)
        self.assertNotEqual(run.returncode, 0)
        self.assertIn(b"optimized Python execution is unsupported", run.stderr)
        self.assertFalse(output.exists())

    def test_target_overlap_rejected_before_creation(self):
        output = self.target / "new-records"
        with mock.patch.object(qualification, "__file__", str(self.script)), mock.patch.object(sys, "argv", self.argv(output)):
            with self.assertRaisesRegex(RuntimeError, "records cannot overlap"):
                qualification.main()
        self.assertFalse(output.exists())
        self.assertEqual(sorted(p.name for p in self.target.iterdir()), ["main.js"])

    def test_build_inventory_includes_untracked_sources_and_configuration(self):
        import build_ree_factory
        paths = ["Cargo.toml", "Cargo.lock", "crates/untracked/Cargo.toml",
                 "crates/untracked/src/lib.rs", ".cargo/config.toml"]
        for name in paths:
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("synthetic inventory input", encoding="utf-8")
        inventory = build_ree_factory.source_inventory(self.root)
        self.assertEqual(set(inventory), set(paths))
        self.assertTrue(all(len(value) == 64 for value in inventory.values()))

    def test_missing_build_provenance_is_rejected(self):
        binary = self.root / "ghost-cli.exe"
        binary.write_bytes(b"synthetic stale binary; not executable")
        with self.assertRaisesRegex(RuntimeError, "build receipt is required"):
            qualification.require_build_provenance(self.root, binary, None)


if __name__ == "__main__":
    unittest.main()
