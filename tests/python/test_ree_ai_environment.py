"""Offline Windows environment regressions; no model or provider execution."""
import copy
import importlib.util
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest import mock


ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "ree_ai_worker.py"
LOG_ROOT = ROOT / ".agent-work" / "ree"


def load_worker():
    spec = importlib.util.spec_from_file_location("ree_ai_environment_worker", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class WindowsEnvironmentRegressionTests(unittest.TestCase):
    def setUp(self):
        self.worker = load_worker()
        # Keep even temporary artifacts in the repository's ignored receipt area.
        LOG_ROOT.mkdir(parents=True, exist_ok=True)
        self.temporary = tempfile.TemporaryDirectory(prefix="environment-", dir=LOG_ROOT)
        self.addCleanup(self.temporary.cleanup)
        self.base = Path(self.temporary.name).resolve()
        self.workspace = self.base / "workspace"
        self.output = self.base / "output"
        self.workspace.mkdir()
        self.output.mkdir()
        self.config = {
            "snapshot": False,
            "share": "disabled",
            "permission": {"*": "deny", "read": "allow", "edit": "allow"},
            "enabled_providers": ["opencode"],
            "mcp": {},
            "instructions": [],
        }

    def test_only_allowlisted_parent_values_and_owned_runtime_paths_are_returned(self):
        inherited = {
            "SystemRoot": r"C:\Windows",
            "WINDIR": r"C:\Windows",
            "PATH": r"C:\Windows\System32;C:\approved-bin",
            "ComSpec": r"C:\Windows\System32\cmd.exe",
        }
        excluded = {
            "OPENAI_API_KEY": "SYNTHETIC-DO-NOT-INHERIT",
            "ANTHROPIC_API_KEY": "SYNTHETIC-DO-NOT-INHERIT",
            "OPENCODE_API_KEY": "SYNTHETIC-DO-NOT-INHERIT",
            "AWS_SECRET_ACCESS_KEY": "SYNTHETIC-DO-NOT-INHERIT",
            "GITHUB_TOKEN": "SYNTHETIC-DO-NOT-INHERIT",
            "OPENCODE_CONFIG": "SYNTHETIC-parent-config.json",
            "OPENCODE_CONFIG_DIR": "SYNTHETIC-parent-config-dir",
            "OPENCODE_CONFIG_CONTENT": '{"permission":"allow"}',
            "OPENCODE_DISABLE_PROJECT_CONFIG": "false",
            "OPENCODE_DISABLE_CLAUDE_CODE": "false",
            "OPENCODE_DISABLE_EXTERNAL_SKILLS": "false",
            "OPENCODE_DISABLE_AUTOUPDATE": "false",
            "OPENCODE_DISABLE_DEFAULT_PLUGINS": "false",
            "NODE_OPTIONS": "--require SYNTHETIC-parent-hook.js",
            "NODE_PATH": "SYNTHETIC-parent-modules",
            "PYTHONPATH": "SYNTHETIC-parent-python",
            "HTTP_PROXY": "http://SYNTHETIC.invalid",
            "ARBITRARY_PARENT_VALUE": "SYNTHETIC-DO-NOT-INHERIT",
        }
        folders = {
            "HOME": "home", "USERPROFILE": "home", "APPDATA": "roaming",
            "LOCALAPPDATA": "local", "TEMP": "tmp", "TMP": "tmp",
            "XDG_CONFIG_HOME": "config", "XDG_DATA_HOME": "data",
            "XDG_CACHE_HOME": "cache", "XDG_STATE_HOME": "state",
        }
        excluded.update({key: str(self.workspace) for key in folders})
        excluded.update(PSModuleAnalysisCachePath=str(self.workspace / "parent-cache"),
                        PWD="SYNTHETIC-parent-cwd", TERMINAL_CWD="SYNTHETIC-parent-cwd")
        # Missing allowlisted values must remain absent, not receive fallback values.
        for allowed in (inherited, {"SystemRoot": inherited["SystemRoot"]}, {}):
            with self.subTest(inherited_keys=sorted(allowed)):
                with mock.patch.dict(os.environ, {**excluded, **allowed}, clear=True):
                    environment = self.worker.worker_environment(
                        self.output, self.workspace, self.config)
                expected = {
                    **allowed,
                    **{key: str(self.output / folder) for key, folder in folders.items()},
                    "OPENCODE_CONFIG_CONTENT": json.dumps(self.config),
                    "OPENCODE_DISABLE_PROJECT_CONFIG": "true",
                    "OPENCODE_DISABLE_CLAUDE_CODE": "true",
                    "OPENCODE_DISABLE_EXTERNAL_SKILLS": "true",
                    "OPENCODE_DISABLE_AUTOUPDATE": "true",
                    "OPENCODE_DISABLE_DEFAULT_PLUGINS": "true",
                    "PSModuleAnalysisCachePath": str(
                        self.output / "cache" / "PowerShellModuleAnalysisCache"),
                    "PWD": self.workspace.as_posix(),
                    "TERMINAL_CWD": str(self.workspace),
                }
                self.assertEqual(environment, expected)
                for key, folder in folders.items():
                    path = Path(environment[key])
                    self.assertEqual(path, self.output / folder)
                    self.assertTrue(path.is_absolute() and path.is_dir())
                    self.assertFalse(path.is_relative_to(self.workspace))
                cache = Path(environment["PSModuleAnalysisCachePath"])
                self.assertTrue(cache.parent.is_dir())
                self.assertFalse(cache.exists(), "helper must not write a cache file")
                self.assertEqual(list(self.workspace.iterdir()), [])
                self.assertEqual({p.name for p in self.output.iterdir()}, set(folders.values()))
                self.assertTrue(all(p.is_dir() for p in self.output.iterdir()))

    def test_parent_environment_and_nested_config_are_unchanged(self):
        parent = {
            "SystemRoot": r"C:\Windows", "PATH": "SYNTHETIC-parent-path",
            "HOME": "SYNTHETIC-parent-home", "OPENAI_API_KEY": "SYNTHETIC-secret",
            "OPENCODE_CONFIG_CONTENT": '{"permission":{"*":"allow"}}',
        }
        original_config = copy.deepcopy(self.config)
        with mock.patch.dict(os.environ, parent, clear=True):
            original_environment = dict(os.environ)
            environment = self.worker.worker_environment(
                self.output, self.workspace, self.config)
            self.assertEqual(dict(os.environ), original_environment)
            self.assertEqual(self.config, original_config)
            self.assertEqual(json.loads(environment["OPENCODE_CONFIG_CONTENT"]), original_config)
            self.assertIsNot(environment, os.environ)
            environment["PATH"] = "SYNTHETIC-child-only"
            self.assertEqual(dict(os.environ), original_environment)

    def test_equal_and_both_nested_overlap_directions_reject_before_mkdir_or_write(self):
        child = self.workspace / "existing-child"
        child.mkdir()
        sentinel = child / "sentinel.txt"
        sentinel.write_bytes(b"SYNTHETIC unchanged candidate")
        before = sorted(p.relative_to(self.base).as_posix() for p in self.base.rglob("*"))
        for output, workspace in (
            (self.workspace, self.workspace),
            (child, self.workspace),
            (self.workspace, child),
        ):
            with self.subTest(output=output, workspace=workspace):
                with mock.patch.object(Path, "mkdir", side_effect=AssertionError("premature mkdir")) as mkdir, \
                     mock.patch.object(Path, "open", side_effect=AssertionError("premature open")) as opened, \
                     mock.patch.object(Path, "write_text", side_effect=AssertionError("premature text write")) as text, \
                     mock.patch.object(Path, "write_bytes", side_effect=AssertionError("premature byte write")) as binary:
                    with self.assertRaisesRegex(ValueError, "disjoint from the candidate"):
                        self.worker.worker_environment(output, workspace, self.config)
                    mkdir.assert_not_called()
                    opened.assert_not_called()
                    text.assert_not_called()
                    binary.assert_not_called()
                self.assertEqual(
                    sorted(p.relative_to(self.base).as_posix() for p in self.base.rglob("*")),
                    before)
                self.assertEqual(sentinel.read_bytes(), b"SYNTHETIC unchanged candidate")

    def test_mkdir_errors_propagate_without_retry_or_parent_environment_fallback(self):
        for folder, error in (
            ("home", PermissionError("SYNTHETIC denied runtime home")),
            ("local", OSError("SYNTHETIC failed local runtime directory")),
        ):
            with self.subTest(folder=folder):
                output = self.output / folder
                output.mkdir()
                real_mkdir = Path.mkdir
                attempted = []

                def failing_mkdir(path, *args, **kwargs):
                    attempted.append(path)
                    if path == output / folder:
                        raise error
                    return real_mkdir(path, *args, **kwargs)

                original_config = copy.deepcopy(self.config)
                with mock.patch.dict(os.environ, {
                    "HOME": str(self.workspace), "LOCALAPPDATA": str(self.workspace),
                    "OPENAI_API_KEY": "SYNTHETIC-must-not-fallback",
                }, clear=True):
                    original_environment = dict(os.environ)
                    with mock.patch.object(Path, "mkdir", autospec=True, side_effect=failing_mkdir), \
                         mock.patch.object(Path, "open", side_effect=AssertionError("unexpected file write")) as opened:
                        with self.assertRaises(type(error)) as raised:
                            self.worker.worker_environment(output, self.workspace, self.config)
                        self.assertIs(raised.exception, error)
                        opened.assert_not_called()
                    self.assertEqual(dict(os.environ), original_environment)
                self.assertEqual(self.config, original_config)
                expected_attempts = (["home"] if folder == "home"
                                     else ["home", "home", "roaming", "local"])
                self.assertEqual(attempted, [output / name for name in expected_attempts])
                self.assertEqual({p.name for p in output.iterdir()},
                                 set() if folder == "home" else {"home", "roaming"})
                self.assertEqual(list(self.workspace.iterdir()), [])

    def test_real_runtime_path_file_collision_fails_closed(self):
        blocked = self.output / "home"
        blocked.write_bytes(b"SYNTHETIC existing file, not a home directory")
        with mock.patch.dict(os.environ, {"HOME": str(self.workspace)}, clear=True):
            with self.assertRaises(FileExistsError):
                self.worker.worker_environment(self.output, self.workspace, self.config)
        self.assertEqual(blocked.read_bytes(), b"SYNTHETIC existing file, not a home directory")
        self.assertEqual(list(self.output.iterdir()), [blocked])
        self.assertEqual(list(self.workspace.iterdir()), [])


if __name__ == "__main__":
    unittest.main()
