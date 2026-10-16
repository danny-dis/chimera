"""Fault-boundary regressions for the local-worker path; no real inference."""
import contextlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
sys.path.insert(0, str(ROOT / 'examples/workers'))
import ollama_local as local
import qualify_local_worker as qualifier
from test_local_worker_qualification import DIGEST, ollama_fixture


@contextlib.contextmanager
def fault_server(length, delay=0):
    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_GET(self):
            self.send_response(200)
            self.send_header('Content-Length', length)
            self.end_headers()
            time.sleep(delay)
            try:
                self.wfile.write(b'{}')
            except OSError:
                pass
            self.close_connection = True

    server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
    thread = threading.Thread(target=server.serve_forever,
                              kwargs={'poll_interval': 0.01}, daemon=True)
    thread.start()
    try:
        yield f'http://127.0.0.1:{server.server_port}'
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=2)


class LocalTransportFaults(unittest.TestCase):
    def test_truncated_valid_json_is_not_a_complete_reply(self):
        with fault_server('100') as endpoint:
            with self.assertRaisesRegex(ValueError, 'Truncated'):
                local.LocalOllama(endpoint, 1).request('/api/tags')

    def test_malformed_or_excessive_content_length_rejected(self):
        for length in ['-1', 'not-a-number', str(local.LIMIT + 1)]:
            with self.subTest(length=length), fault_server(length) as endpoint:
                with self.assertRaises(ValueError):
                    local.LocalOllama(endpoint, 1).request('/api/tags')

    def test_socket_inactivity_times_out(self):
        with fault_server('2', delay=0.2) as endpoint:
            start = time.monotonic()
            with self.assertRaises(TimeoutError):
                local.LocalOllama(endpoint, 0.03).request('/api/tags')
            self.assertLess(time.monotonic() - start, 2)

    def test_capabilities_must_be_a_string_array(self):
        for capabilities in ['completion', {'completion': True}, [None], None]:
            with self.subTest(capabilities=capabilities):
                client = local.LocalOllama('http://127.0.0.1:11434')
                replies = [{'models': [{'name': 'test:local', 'digest': DIGEST, 'size': 1}]},
                           {'details': {'format': 'gguf'}, 'capabilities': capabilities}]
                with mock.patch.object(client, 'request', side_effect=replies):
                    with self.assertRaises(ValueError):
                        client.identity('test:local')


class QualificationFaults(unittest.TestCase):
    def test_mismatched_or_missing_provenance_blocks_even_zero_exit(self):
        for source in [None, 'scripted-fixture']:
            with self.subTest(source=source), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary) / 'proof'
                def fake_success(*args, **kwargs):
                    report = root / 'candidate-1/report.json'
                    report.parent.mkdir()
                    report.write_text(json.dumps({'model': 'test:local', 'adapter': 'ollama',
                                                  'inference_source': source,
                                                  'inference_attested': False}), encoding='utf-8')
                    return subprocess.CompletedProcess([], 0)
                with mock.patch.object(qualifier.LocalOllama, 'identity',
                                       return_value={'model': 'test:local', 'digest': DIGEST, 'size': 1}), \
                        mock.patch.object(qualifier.subprocess, 'run', side_effect=fake_success), \
                        mock.patch.object(qualifier, 'acceptance_pass') as acceptance:
                    receipt = qualifier.qualify(sys.executable, root, 'http://127.0.0.1:11434',
                                                ['test:local'], True)
                acceptance.assert_not_called()
                self.assertEqual(receipt['status'], 'blocked')
                self.assertEqual(receipt['inference_source'], 'unverified-local-service')
                self.assertFalse(receipt['inference_attested'])
                self.assertIsNone(receipt['selected'])

    def test_uncertain_outer_or_inner_timeout_blocks_later_candidates(self):
        for failure in [subprocess.TimeoutExpired(['fixture'], 1),
                        subprocess.CompletedProcess([], 75)]:
            with self.subTest(failure=type(failure).__name__):
                with tempfile.TemporaryDirectory() as temporary, ollama_fixture() as (endpoint, calls):
                    options = ({'side_effect': failure} if isinstance(failure, Exception)
                               else {'return_value': failure})
                    with mock.patch.object(qualifier.subprocess, 'run', **options) as run:
                        receipt = qualifier.qualify(sys.executable, Path(temporary) / 'proof', endpoint,
                                                    ['fixture-good:local', 'fixture-bad:local'], True)
                    self.assertEqual(run.call_count, 1)
                    self.assertEqual(receipt['status'], 'blocked')
                    self.assertIsNone(receipt['selected'])
                    self.assertTrue(receipt['requires_inspection'])
                    self.assertEqual([a['status'] for a in receipt['attempts']], ['uncertain'])

    def test_changed_or_missing_sources_fail_closed(self):
        with tempfile.TemporaryDirectory() as temporary:
            source = Path(temporary) / 'source.py'
            source.write_text('before', encoding='utf-8')
            frozen = {str(source): qualifier.sha(source)}
            self.assertTrue(qualifier.inputs_match(frozen))
            source.write_text('after', encoding='utf-8')
            self.assertFalse(qualifier.inputs_match(frozen))
            source.unlink()
            self.assertFalse(qualifier.inputs_match(frozen))

    def test_changed_inputs_prevent_first_dispatch(self):
        with tempfile.TemporaryDirectory() as temporary:
            with mock.patch.object(qualifier, 'inputs_match', return_value=False), \
                    mock.patch.object(qualifier.LocalOllama, 'identity') as identity:
                receipt = qualifier.qualify(sys.executable, Path(temporary) / 'proof',
                                            'http://127.0.0.1:11434', ['fixture:local'], True)
            identity.assert_not_called()
            self.assertEqual(receipt['status'], 'blocked')
            self.assertFalse(receipt['source_unchanged'])
            self.assertEqual(receipt['attempts'], [])


if __name__ == '__main__':
    unittest.main()
