"""Protocol conformance only; the local HTTP fixture is not model inference."""
import importlib.util
import json
from pathlib import Path
import unittest

ADAPTER = Path(__file__).resolve().parents[1] / "local_model.py"


class LocalModelContract(unittest.TestCase):
    def test_only_explicit_ipv4_loopback_completion_endpoint_is_allowed(self):
        self.assertTrue(ADAPTER.is_file(), "registered local proposer adapter is missing")
        spec = importlib.util.spec_from_file_location("local_proposer", ADAPTER)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        self.assertEqual(module.endpoint("http://127.0.0.1:11434/v1/chat/completions"),
                         "http://127.0.0.1:11434/v1/chat/completions")
        for url in ["https://example.com/v1/chat/completions",
                    "http://localhost:11434/v1/chat/completions",
                    "http://127.0.0.1:11434/v1/chat/completions?key=secret",
                    "http://user:pass@127.0.0.1:11434/v1/chat/completions",
                    "http://127.0.0.1:11434/other", "http://127.0.0.1:0/v1/chat/completions"]:
            with self.subTest(url=url), self.assertRaises(ValueError):
                module.endpoint(url)


class LocalTransport(unittest.TestCase):
    def test_transport_returns_actual_bounded_response_without_credentials(self):
        import http.server
        import threading
        spec = importlib.util.spec_from_file_location("local_proposer", ADAPTER)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        observed = []
        reply = json.dumps({"model": "fixture-not-inference", "choices": [{"message": {"content": "{\"kind\":\"stop\",\"reason\":\"fixture\"}"}}]}).encode()
        class Handler(http.server.BaseHTTPRequestHandler):
            def do_POST(self):
                observed.append((dict(self.headers), json.loads(self.rfile.read(int(self.headers['Content-Length'])))))
                self.send_response(200)
                self.end_headers()
                self.wfile.write(reply)
            def log_message(self, *args):
                pass
        with http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler) as server:
            thread = threading.Thread(target=server.serve_forever, daemon=True)
            thread.start()
            try:
                raw = module.complete({"endpoint": f"http://127.0.0.1:{server.server_port}/v1/chat/completions", "model": "fixture", "timeout_ms": 2000, "feedback": {"sequence": 1}})
            finally:
                server.shutdown()
                thread.join()
        self.assertEqual(raw, reply)
        headers, body = observed[0]
        self.assertNotIn('Authorization', headers)
        self.assertFalse(body['stream'])
        self.assertEqual(body['model'], 'fixture')
        self.assertIn('sequence', body['messages'][1]['content'])


class TransportFailures(unittest.TestCase):
    def test_redirect_is_not_followed_and_oversized_reply_is_rejected(self):
        import http.server
        import threading
        import urllib.error
        spec = importlib.util.spec_from_file_location("local_proposer", ADAPTER)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        requests = []
        class Handler(http.server.BaseHTTPRequestHandler):
            def do_POST(self):
                requests.append(self.path)
                self.rfile.read(int(self.headers['Content-Length']))
                if len(requests) == 1:
                    self.send_response(302)
                    self.send_header('Location', 'http://example.com/forbidden')
                    self.end_headers()
                else:
                    self.send_response(200)
                    self.end_headers()
                    self.wfile.write(b'x' * (module.RESPONSE_BYTES + 1))
            def log_message(self, *args):
                pass
        with http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler) as server:
            thread = threading.Thread(target=server.serve_forever, daemon=True)
            thread.start()
            request = {"endpoint": f"http://127.0.0.1:{server.server_port}/v1/chat/completions", "model": "fixture", "timeout_ms": 2000, "feedback": {}}
            try:
                with self.assertRaises(urllib.error.HTTPError):
                    module.complete(request)
                with self.assertRaisesRegex(ValueError, 'response exceeds bound'):
                    module.complete(request)
            finally:
                server.shutdown()
                thread.join()
        self.assertEqual(requests, ['/v1/chat/completions'] * 2)


if __name__ == "__main__":
    unittest.main()
