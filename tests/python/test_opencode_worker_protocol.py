"""Unit tests for the OpenCode worker adapter protocol.

These tests verify the adapter's protocol handling using mocked subprocess
and filesystem operations. They are NOT live model proofs — they test the
adapter's decision logic in isolation.
"""
import contextlib
import importlib.util
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

REPO_ROOT = Path(__file__).resolve().parents[2]
ADAPTER_PATH = REPO_ROOT / 'examples' / 'workers' / 'opencode_worker.py'


def load_adapter():
    """Load the adapter module from the repo root."""
    spec = importlib.util.spec_from_file_location('opencode_worker', ADAPTER_PATH)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


adapter = load_adapter()


def make_mock_popen(lines, exit_code=0):
    """Create a mock Popen callable that yields lines and returns exit_code."""
    mock_child = mock.MagicMock()
    mock_child.stdout = iter([*lines, json.dumps({'type': 'step_finish', 'part': {'reason': 'stop'}})])
    mock_child.wait.return_value = exit_code
    return mock.MagicMock(return_value=mock_child)


class TestOpenCodeWorkerProtocol(unittest.TestCase):
    """Unit tests for OpenCode worker adapter protocol handling."""

    def setUp(self):
        self.temp_dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp_dir.cleanup)
        self.workspace = Path(self.temp_dir.name)
        self._original_cwd = os.getcwd()
        os.chdir(self.workspace)
        self.addCleanup(os.chdir, self._original_cwd)

        self.which_patcher = mock.patch('shutil.which', return_value='/fake/opencode')
        self.mock_which = self.which_patcher.start()
        self.addCleanup(self.which_patcher.stop)

    def run_worker(self, request_dict, popen_mock):
        """Run the worker with given request dict and mocked Popen."""
        stdin = io.StringIO(json.dumps(request_dict))
        stdout_capture = io.StringIO()
        with mock.patch('sys.stdin', stdin):
            with mock.patch('sys.argv', ['opencode_worker.py']):
                with contextlib.redirect_stdout(stdout_capture):
                    with mock.patch('subprocess.Popen', popen_mock):
                        return adapter.main()

    def test_no_final_model_text_fails(self):
        """No text event => failure even with exit 0."""
        lines = [
            json.dumps({'type': 'step_start'}),
            json.dumps({'type': 'step_finish'}),
        ]
        popen_mock = make_mock_popen(lines, exit_code=0)
        request = {'workspace': str(self.workspace), 'prompt': 'test'}

        exit_code = self.run_worker(request, popen_mock)

        self.assertNotEqual(exit_code, 0)

    def test_nonzero_subprocess_fails(self):
        """Nonzero exit code => failure."""
        lines = [
            json.dumps({'type': 'text', 'part': {'text': 'some output'}}),
        ]
        popen_mock = make_mock_popen(lines, exit_code=1)
        request = {'workspace': str(self.workspace), 'prompt': 'test'}

        exit_code = self.run_worker(request, popen_mock)

        self.assertEqual(exit_code, 1)

    def test_streamed_error_even_exit0_fails(self):
        """Error event in stream => failure even with exit 0."""
        lines = [
            json.dumps({'type': 'text', 'part': {'text': 'some output'}}),
            json.dumps({'type': 'error', 'message': 'something went wrong'}),
        ]
        popen_mock = make_mock_popen(lines, exit_code=0)
        request = {'workspace': str(self.workspace), 'prompt': 'test'}

        exit_code = self.run_worker(request, popen_mock)

        self.assertNotEqual(exit_code, 0)

    def test_nonobject_json_event_fails(self):
        """Non-dict JSON event => failure."""
        lines = [
            json.dumps({'type': 'text', 'part': {'text': 'some output'}}),
            json.dumps(['not', 'a', 'dict']),
        ]
        popen_mock = make_mock_popen(lines, exit_code=0)
        request = {'workspace': str(self.workspace), 'prompt': 'test'}

        exit_code = self.run_worker(request, popen_mock)

        self.assertNotEqual(exit_code, 0)

    def test_text_event_with_zero_exit_succeeds(self):
        """Text event + exit 0 => worker execution success (not factory acceptance)."""
        lines = [
            json.dumps({'type': 'text', 'part': {'text': 'model output here'}}),
        ]
        popen_mock = make_mock_popen(lines, exit_code=0)
        request = {'workspace': str(self.workspace), 'prompt': 'test'}

        exit_code = self.run_worker(request, popen_mock)

        self.assertEqual(exit_code, 0)

    def test_mismatched_workspace_rejected_before_spawn(self):
        """Workspace mismatch => ValueError before Popen is called."""
        other_workspace = Path(self.temp_dir.name) / 'other'
        other_workspace.mkdir()
        request = {'workspace': str(other_workspace), 'prompt': 'test'}

        popen_mock = make_mock_popen([], exit_code=0)

        with self.assertRaises(ValueError):
            self.run_worker(request, popen_mock)

        popen_mock.assert_not_called()

    def test_workspace_is_explicitly_forwarded_to_opencode(self):
        popen_mock = make_mock_popen([
            json.dumps({'type': 'text', 'part': {'text': 'complete'}}),
        ])
        request = {'workspace': str(self.workspace), 'prompt': 'test'}
        self.run_worker(request, popen_mock)
        command = popen_mock.call_args.args[0]
        self.assertIn('--dir', command)
        self.assertEqual(command[command.index('--dir') + 1], str(self.workspace.resolve()))
        self.assertEqual(popen_mock.call_args.kwargs['cwd'], self.workspace.resolve())


    def test_child_cwd_hints_follow_workspace(self):
        popen_mock = make_mock_popen([
            json.dumps({'type': 'text', 'part': {'text': 'complete'}}),
        ])
        self.run_worker({'workspace': str(self.workspace), 'prompt': 'test'}, popen_mock)
        env = popen_mock.call_args.kwargs['env']
        self.assertEqual(env['TERMINAL_CWD'], str(self.workspace.resolve()))
        self.assertEqual(env['PWD'], self.workspace.resolve().as_posix())

    def test_batch_launcher_is_rejected_before_spawn(self):
        self.mock_which.return_value = 'C:/fixture/opencode.CMD'
        popen_mock = make_mock_popen([])
        result = self.run_worker({'workspace': str(self.workspace), 'prompt': 'test'}, popen_mock)
        self.assertNotEqual(result, 0)
        popen_mock.assert_not_called()


if __name__ == '__main__':
    unittest.main()