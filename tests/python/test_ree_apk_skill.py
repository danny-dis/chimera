"""Passive apk-reverse integration tests; never execute vendored code."""
import hashlib
import json
from pathlib import Path
import runpy
import shutil
import tempfile
import unittest
from contextlib import contextmanager
from unittest import mock


@contextmanager
def fixture():
    with tempfile.TemporaryDirectory(prefix="ree-apk-skill-") as temporary:
        root = Path(temporary)
        shutil.copytree(ROOT / "third_party/apk-reverse", root / "third_party/apk-reverse")
        (root / "tasks/ree").mkdir(parents=True)
        shutil.copyfile(ROOT / "tasks/ree/apk-reverse.lock.json", root / "tasks/ree/apk-reverse.lock.json")
        yield root


def replace_lock(root, change):
    path = root / "tasks/ree/apk-reverse.lock.json"
    lock = json.loads(path.read_text())
    change(lock)
    path.write_text(json.dumps(lock), encoding="utf-8")


ROOT = Path(__file__).absolute().parents[2]
VERIFIER = ROOT / "scripts/ree_apk_skill.py"


class ApkSkillTests(unittest.TestCase):
    def test_trusted_inventory_matches_every_vendored_byte(self):
        self.assertTrue(VERIFIER.is_file(), "passive verifier is not implemented")
        api = runpy.run_path(str(VERIFIER))
        result = api["inspect_status"](ROOT)
        self.assertTrue(result["integrity"]["ok"], result)
        lock = json.loads((ROOT / "tasks/ree/apk-reverse.lock.json").read_text())
        vendor = ROOT / "third_party/apk-reverse"
        actual = sorted(p.relative_to(vendor).as_posix() for p in vendor.rglob("*") if p.is_file())
        self.assertEqual(actual, sorted(entry["path"] for entry in lock["files"]))
        for entry in lock["files"]:
            data = (vendor / entry["path"]).read_bytes()
            self.assertEqual(entry["sha256"], hashlib.sha256(data).hexdigest())
            self.assertEqual(entry["bytes"], len(data))
        self.assertEqual(result["integrity"]["files"], len(actual))
        self.assertEqual(result["integrity"]["bytes"], sum(e["bytes"] for e in lock["files"]))
        self.assertEqual(lock["source"]["commit"], "4aaa586725313b4b58b653df72635925fcad2be1")
        self.assertIn("LICENSE", actual)

    def inspect(self, root):
        return runpy.run_path(str(VERIFIER))["inspect_status"](root)

    def assert_failed(self, root):
        result = self.inspect(root)
        self.assertFalse(result["integrity"]["ok"], result)
        self.assertTrue(result["integrity"]["errors"], result)
        return result

    def test_tampered_same_size_file_fails(self):
        with fixture() as root:
            path = root / "third_party/apk-reverse/LICENSE"
            data = path.read_bytes()
            path.write_bytes(b"X" + data[1:])
            self.assert_failed(root)

    def test_missing_file_fails_without_traceback(self):
        with fixture() as root:
            (root / "third_party/apk-reverse/LICENSE").unlink()
            self.assert_failed(root)

    def test_unlisted_file_fails(self):
        with fixture() as root:
            (root / "third_party/apk-reverse/extra.py").write_text("raise RuntimeError('never import')")
            self.assert_failed(root)

    def test_unlisted_empty_directory_fails(self):
        with fixture() as root:
            (root / "third_party/apk-reverse/extra").mkdir()
            self.assert_failed(root)

    def test_missing_or_invalid_json_lock_fails(self):
        for data in (None, "{", "[]", '{"schema_version":1,"schema_version":1}'):
            with self.subTest(data=data), fixture() as root:
                path = root / "tasks/ree/apk-reverse.lock.json"
                if data is None:
                    path.unlink()
                else:
                    path.write_text(data)
                self.assert_failed(root)

    def test_manifest_shape_and_pin_are_validated(self):
        mutations = [
            lambda lock: lock.update(schema_version=True),
            lambda lock: lock.update(unknown="field"),
            lambda lock: lock.update(vendor_root="../outside"),
            lambda lock: lock["source"].update(commit="0" * 40),
            lambda lock: lock["source"].update(url="https://example.invalid"),
            lambda lock: lock["tree_mapping"].update(LICENSE="outside"),
            lambda lock: lock.update(inventory_sha256="0" * 64),
            lambda lock: lock["files"][0].update(bytes=True),
            lambda lock: lock["files"][0].update(bytes=-1),
            lambda lock: lock["files"][0].update(sha256="A" * 64),
            lambda lock: lock["files"][0].update(upstream_path="LICENSE-WRONG"),
            lambda lock: lock["files"].append(dict(lock["files"][0])),
            lambda lock: lock["files"].append(dict(lock["files"][0], path="license")),
            lambda lock: lock.update(files=[]),
        ]
        for number, change in enumerate(mutations):
            with self.subTest(mutation=number), fixture() as root:
                replace_lock(root, change)
                self.assert_failed(root)

    def test_unsafe_manifest_paths_fail_before_content_reads(self):
        bad_paths = ["../outside", "/outside", "C:/outside", "C:outside", "a\\\\b", "a//b", "./LICENSE", "LICENSE:stream", "a/../LICENSE", "CON", "license.", "license "]
        for value in bad_paths:
            with self.subTest(path=value), fixture() as root:
                replace_lock(root, lambda lock: lock["files"][0].update(path=value))
                original_open = Path.open
                permitted_lock = root / "tasks/ree/apk-reverse.lock.json"
                opened = []

                def guarded_open(path, *args, **kwargs):
                    opened.append(path)
                    if path != permitted_lock:
                        raise AssertionError("unsafe vendor content read before manifest validation")
                    return original_open(path, *args, **kwargs)

                with mock.patch.object(Path, "open", guarded_open):
                    self.assert_failed(root)
                self.assertEqual(opened, [permitted_lock])

    def test_recomputed_changed_inventory_digest_is_not_the_pinned_inventory(self):
        with fixture() as root:
            def change(lock):
                lock["files"][0]["bytes"] += 1
                lock["inventory_sha256"] = hashlib.sha256(json.dumps(lock["files"], sort_keys=True, separators=(",", ":"), ensure_ascii=True).encode("ascii")).hexdigest()
            replace_lock(root, change)
            self.assert_failed(root)


class PassiveBoundaryTests(unittest.TestCase):
    def test_status_never_runs_tools_imports_upstream_or_contacts_devices(self):
        import builtins
        import importlib
        import socket
        import subprocess
        original_import = builtins.__import__

        def guarded_import(name, *args, **kwargs):
            if name.split(".")[0] in {"doctor", "capabilities", "apk_diff", "frida"}:
                raise AssertionError("upstream or optional module imported: " + name)
            return original_import(name, *args, **kwargs)

        with mock.patch.object(builtins, "__import__", side_effect=guarded_import), \
                mock.patch.object(importlib, "import_module", side_effect=AssertionError("dynamic import")), \
                mock.patch.object(subprocess, "run", side_effect=AssertionError("tool run")), \
                mock.patch.object(subprocess, "Popen", side_effect=AssertionError("tool spawn")), \
                mock.patch.object(socket, "create_connection", side_effect=AssertionError("device/network contact")):
            result = runpy.run_path(str(VERIFIER))["inspect_status"](ROOT)
        self.assertTrue(result["integrity"]["ok"], result)

    def test_presence_never_becomes_execution_qualification(self):
        api = runpy.run_path(str(VERIFIER))
        for present in (False, True):
            with self.subTest(present=present), mock.patch.object(api["shutil"], "which", return_value="C:/fixture/tool.exe" if present else None):
                result = api["inspect_status"](ROOT)
            self.assertTrue(result["integrity"]["ok"], result)
            self.assertFalse(result["android_profile_qualified"])
            self.assertFalse(result["http_api_operation"])
            self.assertFalse(result["native_cli_operation"])
            self.assertTrue(result["tools"])
            for tool in result["tools"].values():
                self.assertEqual(tool["present_on_path"], present)
                self.assertFalse(tool["execution_verified"])

    def test_reparse_files_and_ancestor_directories_are_rejected(self):
        from types import SimpleNamespace
        original_lstat = Path.lstat
        for relative in ("third_party/apk-reverse/LICENSE", "third_party/apk-reverse", "tasks/ree/apk-reverse.lock.json"):
            with self.subTest(relative=relative):
                target = ROOT / relative

                def fake_lstat(path, *args, **kwargs):
                    value = original_lstat(path, *args, **kwargs)
                    if path == target:
                        return SimpleNamespace(st_mode=value.st_mode, st_size=value.st_size, st_file_attributes=0x400)
                    return value

                with mock.patch.object(Path, "lstat", fake_lstat):
                    result = runpy.run_path(str(VERIFIER))["inspect_status"](ROOT)
                self.assertFalse(result["integrity"]["ok"], result)
                self.assertTrue(any("reparse" in error for error in result["integrity"]["errors"]))

    def test_invalid_inventory_does_not_even_probe_tool_presence(self):
        with tempfile.TemporaryDirectory() as directory:
            api = runpy.run_path(str(VERIFIER))
            with mock.patch.object(api["shutil"], "which", side_effect=AssertionError("presence checked after failed integrity")):
                result = api["inspect_status"](Path(directory))
            self.assertFalse(result["integrity"]["ok"])
            self.assertEqual(result["tools"], {})


if __name__ == "__main__":
    unittest.main()
