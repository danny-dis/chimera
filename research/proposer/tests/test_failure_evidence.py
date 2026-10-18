"""Real loopback HTTP failure captures; no model inference."""
import http.server
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import unittest

ADAPTER = Path(__file__).resolve().parents[1] / 'local_model.py'

class StreamingFailureEvidence(unittest.TestCase):
    def invoke(self, status, body, incomplete=False):
        release = threading.Event()
        class Handler(http.server.BaseHTTPRequestHandler):
            def do_POST(self):
                self.rfile.read(int(self.headers['Content-Length']))
                self.send_response(status)
                self.send_header('Content-Length', str(len(body) + (10 if incomplete else 0)))
                self.end_headers()
                self.wfile.write(body)
                self.wfile.flush()
                if incomplete:
                    release.wait(10)
            def log_message(self, *args):
                pass
        with tempfile.TemporaryDirectory() as directory:
            with http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler) as server:
                thread = threading.Thread(target=server.serve_forever, daemon=True)
                thread.start()
                request = Path(directory) / 'request.json'
                request.write_text(json.dumps(dict(endpoint=f'http://127.0.0.1:{server.server_port}/v1/chat/completions', model='fixture-not-inference', timeout_ms=1000, feedback={})), encoding='utf-8')
                try:
                    result = subprocess.run([sys.executable, '-I', '-B', str(ADAPTER), '--request', str(request)], capture_output=True, timeout=20)
                finally:
                    release.set()
                    server.shutdown()
                    thread.join()
        self.assertEqual(result.returncode, 2)
        return result.stdout, json.loads(result.stderr)

    def test_non_success_http_body_is_retained_without_authorizing_a_proposal(self):
        body = b'restricted server diagnostic'
        raw, receipt = self.invoke(503, body)
        self.assertEqual(raw, body, 'HTTP error body was discarded')
        self.assertEqual(receipt['transport']['http_status'], 503)
        self.assertTrue(receipt['transport']['read_complete'])
        self.assertFalse(receipt['proposal_received'])

    def test_oversized_response_retains_only_the_bounded_prefix(self):
        raw, receipt = self.invoke(200, b'x' * 65537)
        self.assertEqual(raw, b'x' * 65536, 'rejected bounded prefix was discarded')
        self.assertTrue(receipt['transport']['truncated'])
        self.assertFalse(receipt['transport']['read_complete'])
        self.assertEqual(receipt['transport']['captured_bytes'], 65536)

    def test_partial_body_timeout_keeps_bytes_received_before_failure(self):
        prefix = b'partial-response-prefix'
        raw, receipt = self.invoke(200, prefix, incomplete=True)
        self.assertEqual(raw, prefix, 'partial response was buffered until it was lost')
        self.assertFalse(receipt['transport']['read_complete'])
        self.assertEqual(receipt['transport']['http_status'], 200)
        self.assertEqual(receipt['transport']['captured_bytes'], len(prefix))

if __name__ == '__main__':
    unittest.main()
