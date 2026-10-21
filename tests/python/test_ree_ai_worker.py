"""Offline SYNTHETIC protocol tests; never live model/provider evidence.

All artifacts, including fake child scripts, remain in ignored REE receipts.
"""
import importlib.util
import io
import json
from pathlib import Path
import sys
import unittest
import uuid
import subprocess

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "ree_ai_worker.py"
LOG_ROOT = ROOT / ".agent-work" / "ree" / "ai-continuation"


def load_bridge():
    if not SCRIPT.is_file():
        raise AssertionError("REE AI worker bridge has not been implemented")
    spec = importlib.util.spec_from_file_location("ree_ai_worker", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def fresh_case():
    base = LOG_ROOT / ("synthetic-" + uuid.uuid4().hex)
    workspace = base / "workspace"
    receipts = base / "receipts"
    workspace.mkdir(parents=True)
    receipts.mkdir()
    return workspace, receipts


class RequestTests(unittest.TestCase):
    def test_strict_bounded_request_and_absolute_workspace(self):
        bridge = load_bridge()
        workspace, _ = fresh_case()
        request = {"workspace": str(workspace), "prompt": "SYNTHETIC approved task", "permissions": {"network": False, "allowed_tools": ["read", "edit", "write"], "extra_write_dirs": []}}
        admitted = bridge.read_request(io.BytesIO(json.dumps(request).encode()))
        self.assertEqual(admitted["workspace"], str(workspace.resolve()))
        for raw in (b'{"workspace":"x","workspace":"y"}', b'{"n":NaN}', b'{"n":1e999}', b'[]', b'{} {}', b'\xff', b' ' * (bridge.MAX_REQUEST_BYTES + 1)):
            with self.subTest(raw=raw[:60]):
                with self.assertRaises(ValueError):
                    bridge.read_request(io.BytesIO(raw))
        for key, bad in (("workspace", "relative"), ("workspace", str(workspace / "missing")), ("prompt", " "), ("prompt", 3)):
            invalid = dict(request, **{key: bad})
            with self.subTest(key=key, bad=bad):
                with self.assertRaises(ValueError):
                    bridge.read_request(io.BytesIO(json.dumps(invalid).encode()))


def synthetic_events():
    """Explicit invented events for offline schema/transport tests ONLY."""
    def event(kind, part_kind, part_id, **fields):
        return {"type": kind, "timestamp": 1000, "sessionID": "ses_SYNTHETIC", "part": {"type": part_kind, "id": part_id, "sessionID": "ses_SYNTHETIC", "messageID": "msg_SYNTHETIC", **fields}}
    return [
        event("step_start", "step-start", "prt_start"),
        event("tool_use", "tool", "prt_edit", tool="write", state={"status": "completed", "input": {"filePath": "SYNTHETIC.txt", "content": "SYNTHETIC ONLY"}, "output": "SYNTHETIC ONLY"}),
        event("text", "text", "prt_text", text="SYNTHETIC completion, not model evidence", time={"start": 1000, "end": 1001}),
        event("step_finish", "step-finish", "prt_finish", reason="stop", cost=0.0, tokens={"input": 2, "output": 3, "reasoning": 0, "cache": {"read": 0, "write": 0}}),
    ]


def jsonl(events):
    return b"".join(json.dumps(event).encode() + b"\n" for event in events)


class EventTests(unittest.TestCase):
    def test_completed_bound_session_text_edit_and_cost_required(self):
        bridge = load_bridge()
        good = synthetic_events()
        result = bridge.validate_events(jsonl(good))
        self.assertEqual(result["session_id"], "ses_SYNTHETIC")
        self.assertEqual(result["cost_usd"], 0)
        self.assertEqual(result["input_tokens"], 2)
        self.assertEqual(result["output_tokens"], 3)
        variants = [[], good[1:], good[:2] + good[3:], good[:1] + good[2:], good[:-1], good + [{"type": "error", "error": {"name": "SYNTHETIC"}}], good + [good[-1]]]
        for index, events in enumerate(variants):
            with self.subTest(index=index), self.assertRaises(ValueError):
                bridge.validate_events(jsonl(events))
        for path, bad in (("cost", None), ("cost", -1), ("cost", True), ("reason", "length"), ("tokens", {})):
            events = json.loads(json.dumps(good))
            events[-1]["part"][path] = bad
            with self.subTest(path=path, bad=bad), self.assertRaises(ValueError):
                bridge.validate_events(jsonl(events))
        for raw in (jsonl(good) + b'not json\n', jsonl(good).replace(b'"cost": 0.0', b'"cost": NaN'), jsonl(good).replace(b'"cost": 0.0', b'"cost": 1e999'), jsonl(good).replace(b'"cost": 0.0', b'"cost": 0, "cost": 0'), jsonl(good)[:-1], b'[]\n', b'\xff\n'):
            with self.subTest(raw=raw[-80:]), self.assertRaises(ValueError):
                bridge.validate_events(raw)
        for mutate in (lambda e: e[2]["part"].update(sessionID="ses_OTHER"), lambda e: e[2]["part"].update(messageID="msg_OTHER"), lambda e: e[2]["part"].update(time={}), lambda e: e[1]["part"]["state"].update(status="error"), lambda e: e[1]["part"].update(type="not-tool"), lambda e: e[1]["part"].update(tool="bash")):
            events = json.loads(json.dumps(good))
            mutate(events)
            with self.assertRaises(ValueError):
                bridge.validate_events(jsonl(events))


class CaptureTests(unittest.TestCase):
    def test_real_child_capture_timeout_overflow_and_nonzero_are_not_success(self):
        bridge = load_bridge()
        workspace, receipts = fresh_case()
        for name, code, timeout, limit, expected in [
            ('ok', "print('SYNTHETIC')", 10, 1024, 'complete'),
            ('nonzero', 'import sys; print("SYNTHETIC");sys.exit(3)', 10, 1024, 'nonzero'),
            ('overflow', 'print("X"*4096)', 10, 64, 'overflow'),
            ('timeout', 'import time;print("SYNTHETIC",flush=True);time.sleep(5)', .5, 1024, 'timeout')]:
            with self.subTest(name=name):
                output = receipts / name
                output.mkdir()
                result = bridge.capture_child([sys.executable, '-c', code], workspace, output,
                                              {}, timeout=timeout, limit=limit)
                self.assertEqual(result['state'], expected)
                self.assertTrue((output / 'opencode.stdout').is_file())
                self.assertTrue((output / 'opencode.stderr').is_file())
                self.assertGreaterEqual(result['sampled_peak_tree_rss_bytes'], 0)
                self.assertLessEqual((output / 'opencode.stdout').stat().st_size, limit)

    def test_cli_without_external_approval_fails_before_receipts(self):
        workspace, receipts = fresh_case()
        result = subprocess.run([sys.executable, str(SCRIPT), '--opencode', sys.executable,
            '--model', 'opencode/space-bunny-free', '--receipt-dir', str(receipts)],
            input=json.dumps({'workspace': str(workspace), 'prompt': 'SYNTHETIC'}).encode(),
            cwd=workspace, capture_output=True, timeout=15)
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn(b'"type": "final"', result.stdout)
        self.assertEqual(list(receipts.iterdir()), [])


class ToolSchemaGuards(unittest.TestCase):
    def test_missing_or_empty_identifiers_and_completed_fields_rejected(self):
        bridge = load_bridge()
        for mutate in [
            lambda p: p.pop('id'), lambda p: p.update(id=''), lambda p: p.update(messageID=''),
            lambda p: p['state'].pop('input'), lambda p: p['state'].update(input={}),
            lambda p: p['state'].pop('output'), lambda p: p['state'].update(output=None)]:
            events = synthetic_events()
            mutate(events[1]['part'])
            with self.subTest(mutation=str(mutate)), self.assertRaises(ValueError):
                bridge.validate_events(jsonl(events))


class WindowsEnvironmentGuards(unittest.TestCase):
    def test_runtime_homes_and_windows_cache_paths_are_outside_candidate(self):
        bridge = load_bridge()
        workspace, receipts = fresh_case()
        config = {'snapshot': False}
        self.assertTrue(hasattr(bridge, 'worker_environment'), 'Windows cache environment helper missing')
        environment = bridge.worker_environment(receipts, workspace, config)
        for key in ['APPDATA', 'LOCALAPPDATA', 'HOME', 'USERPROFILE', 'TEMP', 'TMP',
                    'XDG_CONFIG_HOME', 'XDG_DATA_HOME', 'XDG_CACHE_HOME', 'XDG_STATE_HOME']:
            with self.subTest(key=key):
                path = Path(environment[key])
                self.assertTrue(path.is_absolute() and path.is_dir())
                self.assertTrue(path.is_relative_to(receipts))
                self.assertFalse(path.is_relative_to(workspace))
        self.assertEqual(environment['PWD'], workspace.as_posix())
        self.assertEqual(json.loads(environment['OPENCODE_CONFIG_CONTENT']), config)
        cache = Path(environment['PSModuleAnalysisCachePath'])
        self.assertTrue(cache.parent.is_dir() and cache.is_relative_to(receipts))


if __name__ == "__main__":
    unittest.main()
