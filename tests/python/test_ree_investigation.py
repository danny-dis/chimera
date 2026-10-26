"""Synthetic protocol controls only: these tests never execute native engines."""
import copy
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / 'research/investigation'),
                str(ROOT / 'research/investigation/tests')]
from investigation_contract import request
from investigation_graph import graph, validate_report
from investigation_runner import replay, run
from investigation_store import inventory
from bridge_common import BridgeError, canonical, file_pin, new_json, read_json
from synthetic_protocol import SyntheticCapture, make_request


class InvestigationTests(unittest.TestCase):
    def setUp(self):
        scratch = (Path('C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch')
                   if os.name == 'nt' else Path(tempfile.gettempdir()))
        scratch.mkdir(parents=True, exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(prefix='ree-investigation-test-', dir=scratch)
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.value = make_request(self.root)
        self.path = self.root / 'evidence/request.json'
        self.output = Path(self.value['output'])

    def execute(self, capture=None):
        new_json(self.path, self.value)
        self.capture = capture or SyntheticCapture(self.value)
        return run(self.path, True, True, True, self.capture)

    def rewrite(self, path, value):
        path.write_bytes(canonical(value))

    def reseal(self):
        self.rewrite(self.output / 'seal.json', {'schema_version': 1,
                     'snapshot': inventory(self.output, exclude=('seal.json',))})

    def test_serial_request_graph_and_replay_no_spawn(self):
        result = self.execute()
        self.assertEqual(result['status'], 'completed')
        self.assertEqual(len(self.capture.calls), 2)
        g = result['graph']
        self.assertEqual(len(g['reference_edges']), 1)
        edge = g['reference_edges'][0]
        self.assertEqual(edge['relation'], 'observed-reference')
        self.assertEqual(edge['source_address'], '0x140001000')
        self.assertEqual(edge['target_address'], '0x140002000')
        self.assertTrue(edge['kind']['call'])
        self.assertEqual(edge['json_pointer'], '/normalized_result/outgoing_references/0')
        self.assertEqual([v['relation'] for v in g['xref_sources']], ['xref-source'] * 2)
        self.assertEqual(g['xref_sources'][1]['address'], 'ram:0x140001004')
        self.assertEqual(edge['confidence'], 'observed')
        self.assertEqual(edge['authority'], 'shipped-artifact')
        self.assertFalse(g['runtime_verified'])
        self.assertEqual(g['equivalence'], 'not-assessed')
        before = inventory(self.output)
        with patch('subprocess.Popen', side_effect=AssertionError('replay spawned')):
            self.assertEqual(replay(self.output), result)
        self.assertEqual(inventory(self.output), before)

    def test_every_typed_operation(self):
        self.value['queries'] = [{'operation': op, 'selector': '' if op == 'overview' else 'entry'}
            for op in ('overview', 'search-procedures', 'function', 'instructions', 'xrefs')]
        self.value['queries'][-1]['selector'] = '0x140001000'
        self.value['queries'].append({'operation': 'read-bytes', 'selector': '0x140001000', 'length': 3})
        result = self.execute()
        self.assertEqual(result['status'], 'completed')
        self.assertEqual(len(self.capture.calls), 6)
        self.assertIn('--length=3', self.capture.calls[-1])
        self.assertEqual(len(result['graph']['reference_edges']), 1)

    def test_schema_is_exact(self):
        changes = [lambda v: v.update(schema_version=True), lambda v: v.update(extra=1),
                   lambda v: v['limits'].update(max_steps=True),
                   lambda v: v['limits'].update(total_timeout_secs=301),
                   lambda v: v['queries'][0].update(extra='argv'),
                   lambda v: v['queries'][0].update(operation='shell'),
                   lambda v: v['queries'][0].update(length=1),
                   lambda v: v['queries'][0].update(selector='a\n'),
                   lambda v: v.update(queries=v['queries'] * 5),
                   lambda v: v.update(queries=[{'operation': 'overview', 'selector': 'entry'}]),
                   lambda v: v.update(queries=[{'operation': 'read-bytes', 'selector': 'main', 'length': 1}]),
                   lambda v: v.update(queries=[{'operation': 'read-bytes', 'selector': '0x10', 'length': True}]),
                   lambda v: v['binary'].update(sha256='0' * 64),
                   lambda v: v.update(ghidra='relative'),
                   lambda v: v.update(output=str(self.root / 'targets/out')),
                   lambda v: v.update(node=v['target'])]
        for change in changes:
            value = copy.deepcopy(self.value)
            change(value)
            with self.subTest(value=value), self.assertRaises((BridgeError, OSError)):
                request(value)

    def test_literal_selector_not_shell_or_option(self):
        self.value['queries'] = [{'operation': 'function', 'selector': '--help; echo nope'}]
        result = self.execute()
        self.assertEqual(result['status'], 'completed')
        self.assertIn('--selector=--help; echo nope', self.capture.calls[0])
        self.assertNotIn('echo', self.capture.calls[0])

    def test_all_consents_required_and_exact_boolean(self):
        new_json(self.path, self.value)
        for flags in ((False, True, True), (True, False, True), (True, True, False), (1, True, True)):
            with self.subTest(flags=flags), self.assertRaises(BridgeError):
                run(self.path, *flags, capture_fn=lambda *a, **k: self.fail('spawn'))
        self.assertFalse(self.output.exists())

    def test_budget_before_dispatch_and_eight_step_ceiling(self):
        self.value['limits']['total_timeout_secs'] = 30
        new_json(self.path, self.value)
        with patch('investigation_runner.time.monotonic', side_effect=[0, 31, 31]):
            result = run(self.path, True, True, True, capture_fn=lambda *a, **k: self.fail('spawn'))
        self.assertEqual(result['stop'], 'budget')
        self.assertEqual(result['steps'], [])
        self.assertEqual(replay(self.output), result)

    def test_cap_overflow_retains_uncertainty(self):
        self.value['limits'].update(stdout_bytes=4, stderr_bytes=4)
        result = self.execute()
        self.assertEqual(result['status'], 'unknown')
        self.assertEqual(len(self.capture.calls), 1)
        self.assertTrue(result['unknown_effect'])
        self.assertEqual(replay(self.output), result)

    def test_nonzero_and_missing_process_terminal(self):
        fixture = SyntheticCapture(self.value)
        def incomplete(*args, **kwargs):
            fixture(*args, **kwargs)
            process = args[1] / 'process.json'
            process.unlink()
        result = self.execute(incomplete)
        self.assertEqual(result['status'], 'unknown')
        self.assertTrue(result['unknown_effect'])
        self.assertEqual(result['graph']['reference_edges'], [])
        with patch('subprocess.Popen', side_effect=AssertionError('spawn')):
            self.assertEqual(replay(self.output), result)
        self.assertEqual(len(fixture.calls), 1)

    def test_nonzero_exit_with_plausible_report_is_not_accepted(self):
        fixture = SyntheticCapture(self.value)
        def nonzero(*args, **kwargs):
            fixture(*args, **kwargs)
            path = args[1] / 'process.json'
            terminal = read_json(path)
            terminal['exit_code'] = 1
            self.rewrite(path, terminal)
        result = self.execute(nonzero)
        self.assertTrue(result['unknown_effect'])
        self.assertEqual(result['graph']['sources'], [])
        self.assertEqual(replay(self.output), result)

    def test_malformed_report_and_rebound_parameters(self):
        # Each rejection is exercised independently against pure report validation.
        self.execute()
        report = read_json(self.output / 'step-000/native/report.json')
        changes = [lambda v: v.update(operation='xrefs'),
                   lambda v: v.update(parameters={'procedure': 'other'}),
                   lambda v: v.update(artifact_sha256='c' * 64),
                   lambda v: v.update(runtime_verified=0),
                   lambda v: v.update(reconstruction_authorized=True),
                   lambda v: v.update(extra=1),
                   lambda v: v['normalized_result']['outgoing_references'][0]['kind'].update(call=1),
                   lambda v: v['normalized_result'].pop('outgoing_references')]
        for change in changes:
            mutated = copy.deepcopy(report)
            change(mutated)
            with self.subTest(change=change), self.assertRaises(BridgeError):
                validate_report(mutated, self.value['queries'][0], self.value['target']['sha256'][7:])

    def test_rebound_native_capture_stops_serial_dispatch(self):
        fixture = SyntheticCapture(self.value, lambda raw, report: report.update(parameters={'procedure': 'other'}))
        result = self.execute(fixture)
        self.assertEqual(result['status'], 'unknown')
        self.assertEqual(len(fixture.calls), 1)
        self.assertEqual(replay(self.output), result)

    def test_changed_target_is_not_rebound_to_new_pin(self):
        fixture = SyntheticCapture(self.value)
        def changed(*args, **kwargs):
            fixture(*args, **kwargs)
            Path(self.value['target']['path']).write_bytes(b'CHANGED synthetic target')
        result = self.execute(changed)
        self.assertTrue(result['unknown_effect'])
        self.assertEqual(result['graph']['sources'], [])
        with self.assertRaises(BridgeError):
            replay(self.output)
        self.assertEqual(len(fixture.calls), 1)

    def test_target_tool_hardlink_alias_rejected(self):
        node = Path(self.value['node']['path'])
        node.unlink()
        try:
            os.link(self.value['target']['path'], node)
        except OSError as error:
            self.skipTest('hardlinks unavailable: ' + str(error))
        self.value['node'] = file_pin(node)
        with self.assertRaises(BridgeError):
            request(self.value)

    def test_collision_preserves_existing_evidence(self):
        self.execute()
        before = inventory(self.output)
        with self.assertRaises(BridgeError):
            run(self.path, True, True, True, capture_fn=lambda *a, **k: self.fail('spawn'))
        self.assertEqual(inventory(self.output), before)

    def test_missing_terminal_seal_is_read_only_unknown(self):
        self.execute()
        (self.output / 'seal.json').unlink()
        before = inventory(self.output)
        with patch('subprocess.Popen', side_effect=AssertionError('spawn')):
            result = replay(self.output)
        self.assertEqual(result['stop'], 'missing-terminal-seal')
        self.assertTrue(result['unknown_effect'])
        self.assertEqual(inventory(self.output), before)

    def test_tampered_added_missing_and_graph_rederivation(self):
        self.execute()
        target = self.output / 'step-000/native/analysis.stdout'
        original = target.read_bytes()
        for action in ('changed', 'missing', 'added', 'empty-directory'):
            with self.subTest(action=action):
                extra = self.output / 'foreign'
                if action == 'changed': target.write_bytes(b'changed')
                elif action == 'missing': target.unlink()
                elif action == 'added': extra.write_bytes(b'foreign')
                else: extra.mkdir()
                with self.assertRaises(BridgeError): replay(self.output)
                target.write_bytes(original)
                if extra.is_dir(): extra.rmdir()
                elif extra.exists(): extra.unlink()
        result = read_json(self.output / 'result.json')
        result['graph']['reference_edges'][0]['target_address'] = 'invented'
        self.rewrite(self.output / 'result.json', result)
        self.reseal()  # Rehashing a forged projection cannot replace graph rederivation.
        with self.assertRaisesRegex(BridgeError, 'rederivation'):
            replay(self.output)

    def test_selected_tool_drift_and_missing_capture_output(self):
        self.execute()
        node = Path(self.value['node']['path'])
        original = node.read_bytes()
        node.write_bytes(b'changed')
        with self.assertRaises(BridgeError): replay(self.output)
        node.write_bytes(original)
        (self.output / 'step-000/capture/stderr.bin').unlink()
        with self.assertRaises(BridgeError): replay(self.output)

    def test_real_replay_cli_and_no_consent_run_cli(self):
        result = self.execute()
        cli = ROOT / 'scripts/ree_investigate.py'
        proc = subprocess.run([sys.executable, '-B', str(cli), 'replay', '--directory', str(self.output)],
                              capture_output=True, timeout=15, check=False)
        self.assertEqual(proc.returncode, 0, proc.stderr.decode())
        self.assertEqual(json.loads(proc.stdout), result)
        resource_path = self.path.parent / 'resources.json'
        new_json(resource_path, {'schema_version': 1, 'purpose': 'ree-native',
                 'required_available_memory_bytes': 1, 'required_free_disk_bytes': 1,
                 'workspace': str(self.root), 'assets': [{'role': 'runtime',
                 'path': self.value['binary']['path']}], 'qualification': None})
        resource_digest = file_pin(resource_path)['sha256']
        resource_args = ['--resource-policy', str(resource_path), '--resource-policy-sha256', resource_digest]
        proc = subprocess.run([sys.executable, '-B', str(cli), 'run', '--request', str(self.path), *resource_args],
                              capture_output=True, timeout=15, check=False)
        self.assertEqual(proc.returncode, 2)
        self.assertIn('consents', proc.stderr.decode())
        spec = importlib.util.spec_from_file_location('ree_cli_test', cli)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        cli_value = copy.deepcopy(self.value)
        cli_value['output'] = str(self.output.parent / 'cli-session')
        cli_request = self.path.parent / 'cli-request.json'
        new_json(cli_request, cli_value)
        fixture = SyntheticCapture(cli_value)
        def injected(path, *consents, **kwargs):
            return run(path, *consents, capture_fn=fixture, **kwargs)
        with patch.object(module, 'run', side_effect=injected) as execute, patch('builtins.print'):
            self.assertEqual(module.main(['run', '--request', str(cli_request), *resource_args, '--trusted-local',
                '--allow-engine-execution', '--allow-loopback-ipc']), 0)
        execute.assert_called_once_with(str(cli_request), True, True, True,
                                        resource_policy_path=str(resource_path), resource_policy_sha256=resource_digest)
        self.assertEqual(len(fixture.calls), 2)
        self.assertEqual(replay(cli_value['output'])['status'], 'completed')

    def test_dispatch_exception_keeps_intent_and_never_retries(self):
        calls = []
        def interrupted(args, output, timeout, limit):
            calls.append(args)
            self.assertTrue((output.parent / 'intent.json').is_file())
            raise OSError('SYNTHETIC interrupted before process terminal')
        result = self.execute(interrupted)
        self.assertEqual(len(calls), 1)
        self.assertTrue(result['unknown_effect'])
        self.assertEqual(result['status'], 'unknown')
        with patch('subprocess.Popen', side_effect=AssertionError('spawn')):
            self.assertEqual(replay(self.output), result)


if __name__ == '__main__':
    unittest.main()
