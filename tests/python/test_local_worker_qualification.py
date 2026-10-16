"""Scripted Ollama HTTP fixture + real Factory acceptance; NOT model inference."""
import contextlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
import qualify_local_worker as qualifier

DIGEST = 'a' * 64
GOOD_CODE = """import re
import unicodedata

def slugify(value):
    if not isinstance(value, str):
        raise TypeError('string required')
    text = unicodedata.normalize('NFKD', value.casefold())
    text = ''.join(c for c in text if not unicodedata.combining(c))
    return re.sub('[^a-z0-9]+', '-', text).strip('-')
"""


@contextlib.contextmanager
def ollama_fixture():
    calls = []

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def respond(self, value):
            data = json.dumps(value).encode('utf-8')
            self.send_response(200)
            self.send_header('Content-Type', 'application/json')
            self.send_header('Content-Length', str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def do_GET(self):
            calls.append((self.path, None))
            self.respond({'models': [{'name': name, 'digest': DIGEST, 'size': 1000}
                                    for name in ['fixture-bad:local', 'fixture-good:local',
                                                 'fixture-error:local']]})

        def do_POST(self):
            data = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
            model = data['model']
            calls.append((self.path, model))
            if self.path == '/api/show':
                self.respond({'details': {'format': 'gguf'}, 'capabilities': ['completion']})
            elif model == 'fixture-error:local':
                self.respond({'error': 'scripted worker failure, not real inference'})
            else:
                code = GOOD_CODE if model == 'fixture-good:local' else 'def slugify(value):\n    return "wrong"\n'
                self.respond({'model': model, 'done': True, 'done_reason': 'stop',
                              'message': {'content': json.dumps({'files': {'slug.py': code}})}})

    server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        yield f'http://127.0.0.1:{server.server_port}', calls
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=5)


class QualificationBoundaryTests(unittest.TestCase):
    def test_execution_requires_explicit_consent_before_output_creation(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary) / 'evidence'
            with self.assertRaisesRegex(ValueError, 'allow-execution'):
                qualifier.qualify(sys.executable, output, 'http://127.0.0.1:11434', ['test:local'], False)
            self.assertFalse(output.exists())

    def test_duplicate_candidates_fail_before_network_or_output(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary) / 'evidence'
            with self.assertRaises(ValueError), mock.patch.object(qualifier.LocalOllama, 'request') as call:
                qualifier.qualify(sys.executable, output, 'http://127.0.0.1:11434', ['a', 'a'], True)
            call.assert_not_called()
            self.assertFalse(output.exists())

    def test_refuses_to_overwrite_previous_evidence(self):
        with tempfile.TemporaryDirectory() as temporary:
            with self.assertRaises(FileExistsError):
                qualifier.qualify(sys.executable, temporary, 'http://127.0.0.1:11434', ['a'], True)

    def test_missing_model_is_not_selected_or_sent_to_generation(self):
        with tempfile.TemporaryDirectory() as temporary, ollama_fixture() as (endpoint, calls):
            receipt = qualifier.qualify(sys.executable, Path(temporary) / 'proof', endpoint, ['absent:local'], True)
            self.assertEqual(receipt['status'], 'blocked')
            self.assertIsNone(receipt['selected'])
            self.assertEqual(receipt['attempts'][0]['status'], 'failed')
            self.assertFalse(any(path == '/api/chat' for path, _ in calls))

    def test_nonzero_harness_exit_never_selects_candidate(self):
        with tempfile.TemporaryDirectory() as temporary, ollama_fixture() as (endpoint, calls):
            with mock.patch.object(qualifier.subprocess, 'run', return_value=subprocess.CompletedProcess([], 1)):
                receipt = qualifier.qualify(sys.executable, Path(temporary) / 'proof', endpoint, ['fixture-good:local'], True)
            self.assertEqual(receipt['status'], 'blocked')
            self.assertIsNone(receipt['selected'])

    def test_no_receipt_is_not_qualification_even_with_zero_exit(self):
        with tempfile.TemporaryDirectory() as temporary, ollama_fixture() as (endpoint, calls):
            with mock.patch.object(qualifier.subprocess, 'run', return_value=subprocess.CompletedProcess([], 0)):
                receipt = qualifier.qualify(sys.executable, Path(temporary) / 'proof', endpoint, ['fixture-good:local'], True)
            self.assertEqual(receipt['status'], 'blocked')
            self.assertIsNone(receipt['selected'])


class RealFactoryFixtureTests(unittest.TestCase):
    @unittest.skipUnless(os.environ.get('GHOST_TEST_CLI'), 'Explicit real Factory CLI required')
    def test_rejects_wrong_code_and_failed_worker_then_selects_accepted_candidate(self):
        cli = Path(os.environ['GHOST_TEST_CLI']).resolve(strict=True)
        persistent = os.environ.get('GHOST_QUALIFICATION_OUTPUT')
        with contextlib.ExitStack() as stack:
            root = (Path(persistent) if persistent else
                    Path(stack.enter_context(tempfile.TemporaryDirectory())) / 'proof')
            endpoint, calls = stack.enter_context(ollama_fixture())
            receipt = qualifier.qualify(cli, root, endpoint,
                                        ['fixture-bad:local', 'fixture-error:local', 'fixture-good:local'], True,
                                        inference_source='scripted-fixture')
            self.assertEqual(receipt['status'], 'qualified', receipt)
            self.assertEqual([a['status'] for a in receipt['attempts']], ['failed', 'failed', 'passed'])
            self.assertEqual(receipt['selected']['model'], 'fixture-good:local')
            self.assertEqual(receipt['selected']['digest'], DIGEST)
            self.assertFalse(receipt['offline_attested'])
            self.assertEqual(receipt['inference_source'], 'scripted-fixture')
            self.assertFalse(receipt['inference_attested'])
            self.assertEqual(receipt['selected']['inference_source'], 'scripted-fixture')
            self.assertTrue(receipt['source_unchanged'])
            report = json.loads((root / 'candidate-3/report.json').read_text(encoding='utf-8'))
            self.assertTrue(qualifier.acceptance_pass(report))
            self.assertEqual(report['program'], sys.executable)
            self.assertEqual(report['inference_source'], 'scripted-fixture')
            self.assertFalse(report['inference_attested'])
            self.assertTrue(report['primary_unchanged'])
            self.assertEqual(report['changed_files'], ['slug.py'])
            self.assertTrue(all(path in ('/api/tags', '/api/show', '/api/chat') for path, _ in calls))
            (root / 'fixture-scope.json').write_text(json.dumps({
                'scope': 'scripted-loopback-ollama-fixture-real-factory-not-model-inference',
                'http_calls': calls, 'passed': True}, indent=2), encoding='utf-8')


if __name__ == '__main__':
    unittest.main()
