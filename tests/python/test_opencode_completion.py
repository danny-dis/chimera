"""Guards for actual OpenCode completion, not merely some model text."""
import contextlib
import importlib.util
import io
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest import mock

PATH = Path(__file__).resolve().parents[2] / 'examples/workers/opencode_worker.py'
SPEC = importlib.util.spec_from_file_location('adapter_completion', PATH)
ADAPTER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ADAPTER)

class CompletionTests(unittest.TestCase):
    def execute(self, events):
        with tempfile.TemporaryDirectory() as directory:
            previous = Path.cwd()
            try:
                os.chdir(directory)
                child = mock.Mock()
                child.stdout = iter(event if isinstance(event, str) else json.dumps(event) for event in events)
                child.wait.return_value = 0
                output = io.StringIO()
                request = {'workspace': directory, 'prompt': 'private task'}
                with mock.patch('sys.argv', ['worker']), mock.patch('sys.stdin', io.StringIO(json.dumps(request))), mock.patch('shutil.which', return_value='worker.exe'), mock.patch('subprocess.Popen', return_value=child), contextlib.redirect_stdout(output):
                    status = ADAPTER.main()
                return status, output.getvalue()
            finally:
                os.chdir(previous)

    def test_intermediate_text_without_completed_final_step_is_not_success(self):
        status, _ = self.execute([{'type': 'text', 'part': {'text': 'still working'}}])
        self.assertNotEqual(status, 0)

    def test_truncated_stream_after_text_is_not_success(self):
        status, _ = self.execute([{'type': 'text', 'part': {'text': 'done'}}, '{"type":'])
        self.assertNotEqual(status, 0)

    def test_length_limited_reply_is_not_success(self):
        status, _ = self.execute([{'type': 'text', 'part': {'text': 'partial'}}, {'type': 'step_finish', 'part': {'reason': 'length'}}])
        self.assertNotEqual(status, 0)

    def test_final_step_cannot_borrow_earlier_text(self):
        status, _ = self.execute([{'type': 'text', 'part': {'text': 'thinking'}}, {'type': 'step_finish', 'part': {'reason': 'tool-calls'}}, {'type': 'step_start'}, {'type': 'step_finish', 'part': {'reason': 'stop'}}])
        self.assertNotEqual(status, 0)

    def test_missing_next_start_cannot_reuse_finished_step_text(self):
        status, _ = self.execute([{'type': 'text', 'part': {'text': 'intermediate'}}, {'type': 'step_finish', 'part': {'reason': 'tool-calls'}}, {'type': 'tool_use', 'part': {'tool': 'read', 'state': {'status': 'completed'}}}, {'type': 'step_finish', 'part': {'reason': 'stop'}}])
        self.assertNotEqual(status, 0)

    def test_missing_usage_remains_unknown(self):
        status, output = self.execute([{'type': 'text', 'part': {'text': 'done'}}, {'type': 'step_finish', 'part': {'reason': 'stop'}}])
        self.assertEqual(status, 0)
        self.assertNotIn('usage=', output)

    def test_invalid_usage_values_never_leak_or_become_zero(self):
        status, output = self.execute([{'type': 'text', 'part': {'text': 'done'}}, {'type': 'step_finish', 'part': {'reason': 'stop', 'tokens': {'input': True, 'output': -1, 'reasoning': 'PRIVATE_USAGE'}}}])
        self.assertEqual(status, 0)
        self.assertIn('usage={}', output)
        self.assertNotIn('PRIVATE_USAGE', output)
        self.assertNotIn('"input": 0', output)

    def test_error_after_completed_reply_is_still_fatal(self):
        status, output = self.execute([{'type': 'text', 'part': {'text': 'done'}}, {'type': 'step_finish', 'part': {'reason': 'stop'}}, {'type': 'error', 'error': {'message': 'PRIVATE_ERROR'}}])
        self.assertNotEqual(status, 0)
        self.assertNotIn('PRIVATE_ERROR', output)

    def test_completed_reply_succeeds_without_relaying_private_fields(self):
        status, output = self.execute([{'type': 'tool_use', 'part': {'tool': 'write', 'state': {'status': 'completed', 'input': {'secret': 'PRIVATE_CONTENT'}}}}, {'type': 'step_start'}, {'type': 'text', 'part': {'text': 'PRIVATE_RESPONSE'}}, {'type': 'step_finish', 'part': {'reason': 'stop', 'tokens': {'input': 12, 'output': 3, 'reasoning': 0}, 'cost': 0}}])
        self.assertEqual(status, 0)
        self.assertIn('write completed', output)
        self.assertIn('"input": 12', output.replace('\\"', '"'))
        self.assertNotIn('PRIVATE_', output)

if __name__ == '__main__':
    unittest.main()