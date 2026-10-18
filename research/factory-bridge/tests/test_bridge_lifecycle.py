"""Native lifecycle boundary tests; fixtures explicitly are not real Research."""
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import bridge_common as b
import bridge_lifecycle as lifecycle


class ConfigurationTests(unittest.TestCase):
    def test_configure_owns_fresh_root_and_load_checks_exact_schema_pin(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary, root = Path(tmp) / "native.exe", Path(tmp) / "bridge"
            binary.write_bytes(b"synthetic-not-executed")
            pin = b.file_pin(binary)
            config = lifecycle.bridge_configure(root, pin, 5)
            self.assertEqual(config, {"schema_version": 1, "research": pin, "timeout_secs": 5})
            self.assertEqual(lifecycle.load_bridge(root), config)
            self.assertTrue((root / "store").is_dir())
            self.assertTrue((root / "operations").is_dir())
            with self.assertRaises(b.BridgeError):
                lifecycle.bridge_configure(root, pin)
            binary.write_bytes(b"drift")
            with self.assertRaises(b.BridgeError):
                lifecycle.load_bridge(root)

    def test_configuration_rejects_bool_timeout_and_extra_fields(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary, root = Path(tmp) / "native.exe", Path(tmp) / "bridge"
            binary.write_bytes(b"fixture")
            for timeout in (True, 0, -1, 1.5):
                with self.assertRaises(b.BridgeError):
                    lifecycle.bridge_configure(root, b.file_pin(binary), timeout)
            self.assertFalse(root.exists())
            config = lifecycle.bridge_configure(root, b.file_pin(binary))
            config["unexpected"] = True
            (root / "bridge.json").write_bytes(b.canonical(config))
            with self.assertRaises(b.BridgeError):
                lifecycle.load_bridge(root)


FIXTURE = '''import json, pathlib, sys, time
args = sys.argv[1:]
action = args[0]
store = pathlib.Path(args[args.index('--store') + 1])
root = store.parent
study = args[args.index('--study-id') + 1]
with (root / 'fixture-calls.jsonl').open('a') as log:
    log.write(json.dumps(args) + '\\n')
mode_path = root / 'fixture-mode.json'
mode = json.loads(mode_path.read_text()) if mode_path.exists() else {}
if action == 'cancel':
    (root / 'cancelled').write_text('durable fixture cancel')
if action == 'run' and mode.get('sleep'):
    while not (root / 'cancelled').exists():
        time.sleep(.02)
if mode.get('mutate_pin'):
    pathlib.Path(mode['mutate_pin']).write_bytes(b'drift-after-spawn')
if mode.get('raw'):
    print(mode['raw'])
else:
    print(json.dumps(mode.get('value', {'study_id': study, 'status': 'cancelled' if action == 'cancel' else 'ready'})))
sys.exit(mode.get('exit_code', 0) if action != 'cancel' else 0)
'''


class NativeTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.base = Path(self.temp.name)
        self.binary, self.root = self.base / 'fixture.exe', self.base / 'bridge'
        self.binary.write_bytes(b'synthetic fixture identity; not real executable')
        lifecycle.bridge_configure(self.root, b.file_pin(self.binary), 60)
        self.fixture = self.base / 'fixture.py'
        self.fixture.write_text(FIXTURE)
        self.commands = []

        def execute(command, output, timeout, **kwargs):
            self.commands.append(command)
            self.assertEqual(command[0], str(self.binary))
            return b.capture([sys.executable, '-S', str(self.fixture), *command[1:]], output, timeout, **kwargs)

        self.runner = patch.object(lifecycle, 'capture', side_effect=execute)
        self.runner.start()
        self.addCleanup(self.runner.stop)

    def mode(self, value):
        (self.root / 'fixture-mode.json').write_bytes(b.canonical(value))

    def test_status_cancel_bind_exact_id_and_keep_separate_receipts(self):
        self.assertEqual(lifecycle.native(self.root, 'status', 'study_1')['study_id'], 'study_1')
        self.assertEqual(lifecycle.native(self.root, 'cancel', 'study_1')['status'], 'cancelled')
        self.assertEqual(len(list((self.root / 'operations').glob('*/process.json'))), 2)
        for command, action in zip(self.commands, ('status', 'cancel')):
            self.assertEqual(command, [str(self.binary), action, '--store', str(self.root / 'store'), '--study-id', 'study_1'])
        self.mode({'value': {'study_id': 'different', 'status': 'ready'}})
        with self.assertRaises(b.BridgeError):
            lifecycle.native(self.root, 'status', 'study_1')

    def test_actions_ids_and_extra_flags_are_literal_allowlists(self):
        for action, study, extra in (('reproduce', 'x', ()), ('status', '../x', ()),
                ('status', 'x' * 65, ()), ('status', 'x', ('--proposer-config', 'x')),
                ('init', 'x', ('--benchmark-root', str(self.base), '--python', 'relative')),
                ('export', 'x', ('--output', str(self.root / 'store' / 'export.json')))):
            with self.subTest(action=action, study=study), self.assertRaises(b.BridgeError):
                lifecycle.native(self.root, action, study, extra)
        self.assertEqual(self.commands, [])
        lifecycle.native(self.root, 'init', 'x', ('--benchmark-root', str(self.base), '--python', sys.executable))
        lifecycle.native(self.root, 'export', 'x', ('--output', str(self.base / 'export.json')))
        self.assertEqual(len(self.commands), 2)
        self.assertNotIn('--allow-trusted-local', self.commands[0])

    def test_run_requires_consent_then_exclusive_intent_blocks_retries(self):
        with self.assertRaises(b.BridgeError):
            lifecycle.native(self.root, 'run', 'x')
        self.assertEqual(self.commands, [])
        lifecycle.native(self.root, 'run', 'x', allow_trusted_local=True)
        intent = b.read_json(self.root / 'dispatch' / 'study-x.json')
        self.assertEqual(intent['study_id'], 'x')
        self.assertIn('--allow-trusted-local', self.commands[0])
        with self.assertRaises(b.BridgeError):
            lifecycle.native(self.root, 'run', 'x', allow_trusted_local=True)
        self.assertEqual(len(self.commands), 1)


    def test_run_exit3_and_exit4_return_only_typed_non_success_json(self):
        for code, status in ((4, 'failed'), (3, 'cancelled'), (3, 'interrupted'), (3, 'blocked_unknown_effect')):
            self.mode({'exit_code': code, 'value': {'study_id': 'x' + status, 'status': status}})
            result = lifecycle.native(self.root, 'run', 'x' + status, allow_trusted_local=True)
            self.assertEqual(result['status'], status)
            self.assertNotIn('success', result)
        for code, value in ((4, {'status': 'completed'}), (2, {'status': 'failed'}),
                            (3, {'status': 'completed'})):
            self.mode({'exit_code': code, 'value': value})
            with self.assertRaises(b.BridgeError):
                lifecycle.native(self.root, 'run', 'bad' + str(code), allow_trusted_local=True)

    def test_nonzero_and_malformed_native_outputs_keep_process_receipts(self):
        for mode in ({'exit_code': 2}, {'raw': '{"a":1,"a":2}'}, {'value': [1, 2]}):
            self.mode(mode)
            with self.assertRaises(b.BridgeError):
                lifecycle.native(self.root, 'status', 'x')
        self.assertEqual(len(list((self.root / 'operations').glob('*/process.json'))), 3)

    def test_binary_pin_is_checked_before_and_after_call(self):
        self.mode({'mutate_pin': str(self.binary)})
        with self.assertRaisesRegex(b.BridgeError, 'drift'):
            lifecycle.native(self.root, 'status', 'x')
        self.assertEqual(len(self.commands), 1)
        with self.assertRaisesRegex(b.BridgeError, 'drift'):
            lifecycle.native(self.root, 'status', 'x')
        self.assertEqual(len(self.commands), 1)

    def test_run_deadline_attempts_separate_durable_cancel_and_fences_replay(self):
        import time
        config = b.read_json(self.root / 'bridge.json')
        config['timeout_secs'] = 3
        (self.root / 'bridge.json').write_bytes(b.canonical(config))
        self.mode({'sleep': True})
        with self.assertRaises(b.BridgeError):
            lifecycle.native(self.root, 'run', 'x', allow_trusted_local=True)
        until = time.monotonic() + 4
        while not (self.root / 'cancelled').exists() and time.monotonic() < until:
            time.sleep(.05)
        self.assertTrue((self.root / 'cancelled').exists())
        self.assertEqual([command[1] for command in self.commands], ['run', 'cancel'])
        with self.assertRaises(b.BridgeError):
            lifecycle.native(self.root, 'run', 'x', allow_trusted_local=True)
        receipts = [b.read_json(path) for path in (self.root / 'operations').glob('*/process.json')]
        self.assertTrue(any(r['timed_out'] and r['unknown_effect'] for r in receipts))

    def test_status_and_cancel_are_not_locked_behind_running_dispatch(self):
        from concurrent.futures import ThreadPoolExecutor
        import time
        self.mode({'sleep': True})
        with ThreadPoolExecutor() as pool:
            running = pool.submit(lifecycle.native, self.root, 'run', 'x', allow_trusted_local=True)
            deadline = time.monotonic() + 4
            while not (self.root / 'fixture-calls.jsonl').exists() and time.monotonic() < deadline:
                time.sleep(.02)
            self.assertEqual(lifecycle.native(self.root, 'status', 'x')['study_id'], 'x')
            self.assertEqual(lifecycle.native(self.root, 'cancel', 'x')['status'], 'cancelled')
            self.assertEqual(running.result(timeout=60)['study_id'], 'x')


if __name__ == "__main__":
    unittest.main()
