"""Local/synthetic HTTP capture tests; not real-provider qualification."""
import importlib.util
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))


def load_qualifier():
    path = ROOT / 'scripts/verify_ree_http.py'
    if not path.exists():
        return None
    spec = importlib.util.spec_from_file_location('ree_http_qualification', path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class CaptureTests(unittest.TestCase):
    def test_exact_utf8_whitespace_bytes_are_retained_and_parsed(self):
        module = load_qualifier()
        self.assertIsNotNone(module, 'canonical HTTP qualifier is missing')
        raw = ' { "message": "café ☀" }\r\n'.encode('utf-8')
        with tempfile.TemporaryDirectory() as temp:
            capture = module.ResponseCapture(Path(temp) / 'http')
            row = capture.retain('GET', '/health', None, 200,
                                 {'Content-Type': 'application/json'}, io.BytesIO(raw))
            self.assertEqual((capture.root / row['body_file']).read_bytes(), raw)
            self.assertEqual(capture.parse(row), {'message': 'café ☀'})
            self.assertEqual(row['body_bytes'], len(raw))
            self.assertTrue(row['complete'])
            capture.close()

    def test_error_and_malformed_body_retained_before_parse(self):
        module = load_qualifier()
        with tempfile.TemporaryDirectory() as temp:
            capture = module.ResponseCapture(Path(temp) / 'http')
            try:
                row = capture.retain('POST', '/api/v1/jobs', b'{}', 401, {}, io.BytesIO(b'not json\r\n'))
                with self.assertRaises(ValueError):
                    capture.parse(row)
                self.assertEqual((capture.root / row['body_file']).read_bytes(), b'not json\r\n')
                rows = [json.loads(x) for x in (capture.root / 'index.jsonl').read_text().splitlines()]
                self.assertEqual(rows, [row])
            finally:
                capture.close()

    def test_bounds_and_timeout_preserve_prefix_and_refuse_parse(self):
        module = load_qualifier()
        class Interrupted:
            def __init__(self): self.calls = 0
            def read(self, size):
                self.calls += 1
                if self.calls == 1: return b'abc'
                raise TimeoutError('synthetic timeout')
        for stream, limit, expected in [(io.BytesIO(b'abcdefgh'), 4, b'abcd'), (Interrupted(), 8, b'abc')]:
            with self.subTest(limit=limit), tempfile.TemporaryDirectory() as temp:
                capture = module.ResponseCapture(Path(temp) / 'http', max_body=limit, max_total=16)
                try:
                    row = capture.retain('GET', '/health', None, 200, {}, stream)
                    self.assertFalse(row['complete'])
                    self.assertEqual((capture.root / row['body_file']).read_bytes(), expected)
                    with self.assertRaisesRegex(RuntimeError, 'incomplete'):
                        capture.parse(row)
                finally: capture.close()

    def test_quota_exclusive_output_and_no_secret_headers(self):
        module = load_qualifier()
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp) / 'http'
            capture = module.ResponseCapture(root, max_total=4)
            try:
                first = capture.retain('GET', '/health', None, 200,
                    {'Authorization': 'Bearer SECRET', 'Set-Cookie': 'SECRET', 'Content-Type': 'application/json'}, io.BytesIO(b'{}'))
                second = capture.retain('GET', '/health', None, 200, {}, io.BytesIO(b'{}'))
                self.assertNotEqual(first['body_file'], second['body_file'])
                with self.assertRaisesRegex(RuntimeError, 'quota'):
                    capture.retain('GET', '/health', None, 200, {}, io.BytesIO(b'{}'))
                with self.assertRaises(FileExistsError): module.ResponseCapture(root)
                self.assertNotIn('SECRET', (root / 'index.jsonl').read_text())
            finally: capture.close()

    def test_binding_rejects_changed_bytes_request_and_job(self):
        module = load_qualifier()
        with tempfile.TemporaryDirectory() as temp:
            capture = module.ResponseCapture(Path(temp) / 'http')
            try:
                row = capture.retain('GET', '/api/v1/jobs/one', None, 200, {}, io.BytesIO(b'{"id":"one"}'))
                self.assertEqual(capture.bound_json(row, 'GET', '/api/v1/jobs/one', None, 200, 'one'), {'id': 'one'})
                for args in [('POST', '/api/v1/jobs/one', None, 200, 'one'),
                             ('GET', '/api/v1/jobs/two', None, 200, 'one'),
                             ('GET', '/api/v1/jobs/one', b'{}', 200, 'one'),
                             ('GET', '/api/v1/jobs/one', None, 201, 'one'),
                             ('GET', '/api/v1/jobs/one', None, 200, 'two')]:
                    with self.assertRaisesRegex(RuntimeError, 'binding'): capture.bound_json(row, *args)
                (capture.root / row['body_file']).write_bytes(b'{"id":"two"}')
                with self.assertRaisesRegex(RuntimeError, 'binding'): capture.parse(row)
            finally: capture.close()

    def test_refusal_and_timeout_indexed_without_token(self):
        module = load_qualifier()
        from unittest import mock
        from urllib.error import URLError
        with tempfile.TemporaryDirectory() as temp:
            capture = module.ResponseCapture(Path(temp) / 'http')
            client = module.HttpClient('http://127.0.0.1:9', 'TOPSECRET', capture)
            try:
                for error in [URLError('refused'), TimeoutError('deadline')]:
                    with mock.patch.object(client.opener, 'open', side_effect=error):
                        with self.assertRaises((URLError, TimeoutError)):
                            client.request('GET', '/health')
                rows = [json.loads(x) for x in (capture.root / 'index.jsonl').read_text().splitlines()]
                self.assertEqual(len(rows), 2)
                self.assertTrue(all(x['status'] is None and not x['complete'] for x in rows))
                self.assertNotIn('TOPSECRET', (capture.root / 'index.jsonl').read_text())
            finally: capture.close()

    def test_optimized_and_invalid_build_fail_before_writes(self):
        module = load_qualifier()
        import subprocess
        from unittest import mock
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / 'never-created'
            args = ['--build-receipt', str(Path(temp) / 'missing.json'), '--node', 'node', '--rea', 'rea', '--output', str(output)]
            result = subprocess.run([sys.executable, '-O', str(ROOT / 'scripts/verify_ree_http.py'), *args], capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(b'optimized Python', result.stderr)
            self.assertFalse(output.exists())
            with mock.patch.object(module, 'require_build_provenance', side_effect=RuntimeError('invalid build')):
                with self.assertRaisesRegex(RuntimeError, 'invalid build'): module.main(args)
            self.assertFalse(output.exists())


if __name__ == '__main__':
    unittest.main()
