"""Loopback HTTP/isolated filesystem fixtures, never real-model qualification."""
import contextlib
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from types import SimpleNamespace
import unittest
from unittest import mock

WORKERS = Path(__file__).resolve().parents[2] / 'examples' / 'workers'
sys.path.insert(0, str(WORKERS))
import ollama_local as local
import ollama_worker as worker

MODEL = 'fixture-local:latest'
DIGEST = 'a' * 64


class ScriptedOllama:
    """Scripted protocol fixture: no model, inference, or external requests."""

    def __init__(self):
        self.tags = {'models': [{'name': MODEL, 'digest': DIGEST, 'size': 123}]}
        self.show = {'details': {'format': 'gguf'}, 'capabilities': ['completion']}
        self.chat = {'model': MODEL, 'done': True, 'done_reason': 'stop',
                     'message': {'content': json.dumps({'files': {'answer.py': 'new\n'}})}}
        self.calls = []
        self.overrides = {}
        fixture = self

        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                self.respond()

            def do_POST(self):
                self.respond()

            def respond(self):
                raw = self.rfile.read(int(self.headers.get('Content-Length', 0)))
                fixture.calls.append((self.command, self.path, json.loads(raw) if raw else None))
                value = fixture.overrides.get(self.path, {
                    '/api/tags': fixture.tags, '/api/show': fixture.show,
                    '/api/chat': fixture.chat}.get(self.path, {}))
                if callable(value):
                    value = value()
                if isinstance(value, tuple):
                    self.send_response(302)
                    self.send_header('Location', value[0])
                    self.end_headers()
                    return
                data = value if isinstance(value, bytes) else json.dumps(value).encode()
                self.send_response(200)
                self.send_header('Content-Length', str(len(data)))
                self.end_headers()
                self.wfile.write(data)

            def log_message(self, *args):
                pass

        self.server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        self.endpoint = 'http://127.0.0.1:' + str(self.server.server_port)
        self.thread = threading.Thread(target=self.server.serve_forever,
                                       kwargs={'poll_interval': 0.01}, daemon=True)
        self.thread.start()

    def close(self):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=5)


class OllamaWorkerTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.workspace = Path(temporary.name).resolve()
        original = Path.cwd()
        os.chdir(self.workspace)
        self.addCleanup(os.chdir, original)
        self.fixture = ScriptedOllama()
        self.addCleanup(self.fixture.close)
        self.client = local.LocalOllama(self.fixture.endpoint, 2)
        self.args = SimpleNamespace(endpoint=self.fixture.endpoint, model=MODEL,
                                    expected_digest=DIGEST, files=['answer.py'], timeout_secs=2)
        self.request = {'workspace': str(self.workspace), 'prompt': 'Fixture task',
                        'permissions': {'allowed_tools': ['write']}}
        self.target = self.workspace / 'answer.py'
        self.target.write_text('original', encoding='utf-8')

    def run_adapter(self):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            result = worker.run_worker(self.args, self.request)
        return result, [json.loads(line) for line in output.getvalue().splitlines()]

    def assert_rejected(self):
        output = io.StringIO()
        with contextlib.redirect_stdout(output), self.assertRaises(ValueError):
            worker.run_worker(self.args, self.request)
        self.assertNotIn('"type": "final"', output.getvalue())
        self.assertEqual(self.target.read_text(encoding='utf-8'), 'original')

    def cli(self):
        return subprocess.run([
            sys.executable, '-B', str(WORKERS / 'ollama_worker.py'),
            '--endpoint', self.fixture.endpoint, '--model', MODEL,
            '--expected-digest', DIGEST, '--file', 'answer.py', '--timeout-secs', '2'],
            input=json.dumps(self.request), capture_output=True, text=True,
            cwd=self.workspace, timeout=10)

    def test_endpoint_and_timeout_restrictions(self):
        for endpoint in ['http://127.0.0.1:1/', 'http://[::1]:11434']:
            self.assertEqual(local.LocalOllama(endpoint, 1).endpoint, endpoint.rstrip('/'))
        for endpoint in ['https://127.0.0.1:1', 'http://localhost:1', 'http://127.0.0.2:1',
                         'http://192.0.2.1:1', 'http://user:pass@127.0.0.1:1',
                         'http://127.0.0.1', 'http://127.0.0.1:0', 'http://127.0.0.1:65536',
                         'http://127.0.0.1:1/api', 'http://127.0.0.1:1/?q=x',
                         'http://127.0.0.1:1/#fragment']:
            with self.subTest(endpoint=endpoint), self.assertRaises(ValueError):
                local.LocalOllama(endpoint, 1)
        for timeout in [True, 0, -1, 301, '1', float('nan'), float('inf')]:
            with self.subTest(timeout=timeout), self.assertRaises(ValueError):
                local.LocalOllama(self.fixture.endpoint, timeout)

    def test_identity_uses_native_tags_and_show(self):
        self.assertEqual(self.client.identity(MODEL, DIGEST),
                         {'model': MODEL, 'digest': DIGEST, 'size': 123})
        self.assertEqual(self.fixture.calls, [('GET', '/api/tags', None),
                                              ('POST', '/api/show', {'model': MODEL})])

    def test_identity_requires_unique_exact_installed_name(self):
        entry = self.fixture.tags['models'][0]
        for inventory in [[], [dict(entry, name='fixture-local')], [entry, entry]]:
            with self.subTest(inventory=inventory), self.assertRaises(ValueError):
                self.fixture.tags['models'] = inventory
                self.client.identity(MODEL, DIGEST)

    def test_rejects_cloud_and_invalid_model_names(self):
        for model in ['', 'fixture:cloud', 'fixture:Cloud-fast', 'bad name', None]:
            with self.subTest(model=model), self.assertRaises(ValueError):
                self.client.identity(model, DIGEST)
        self.assertEqual(self.fixture.calls, [])

    def test_rejects_noncanonical_or_mismatched_digest(self):
        entry = self.fixture.tags['models'][0]
        for digest in [None, '', 'A' * 64, 'a' * 63, 'sha256:' + DIGEST, 'b' * 64]:
            with self.subTest(digest=digest), self.assertRaises(ValueError):
                entry['digest'] = digest
                self.client.identity(MODEL, DIGEST)

    def test_requires_positive_integer_local_size(self):
        for size in [None, True, 0, -1, 1.5, '123']:
            with self.subTest(size=size), self.assertRaises(ValueError):
                self.fixture.tags['models'][0]['size'] = size
                self.client.identity(MODEL, DIGEST)

    def test_rejects_remote_metadata_in_tags_or_show(self):
        for metadata in [self.fixture.tags['models'][0], self.fixture.show]:
            for key in ['remote_host', 'remote_model']:
                with self.subTest(key=key, metadata=metadata):
                    metadata[key] = 'remote-fixture'
                    with self.assertRaises(ValueError):
                        self.client.identity(MODEL, DIGEST)
                    del metadata[key]

    def test_requires_gguf_completion_metadata(self):
        for show in [{}, {'details': {'format': 'safetensors'}, 'capabilities': ['completion']},
                     {'details': {'format': 'gguf'}, 'capabilities': ['embedding']}]:
            with self.subTest(show=show), self.assertRaises(ValueError):
                self.fixture.show = show
                self.client.identity(MODEL, DIGEST)

    def test_environment_proxies_are_ignored(self):
        environment = {key: 'http://127.0.0.1:1' for key in
                       ['http_proxy', 'https_proxy', 'all_proxy', 'HTTP_PROXY', 'HTTPS_PROXY']}
        with mock.patch.dict(os.environ, environment), mock.patch(
                'urllib.request.proxy_bypass', return_value=False):
            self.assertEqual(local.LocalOllama(self.fixture.endpoint, 2).identity(MODEL)['digest'],
                             DIGEST)

    def test_redirects_are_not_followed_even_to_loopback(self):
        self.fixture.overrides['/api/tags'] = (self.fixture.endpoint + '/redirected',)
        with self.assertRaises(ValueError):
            self.client.identity(MODEL, DIGEST)
        self.assertEqual([call[1] for call in self.fixture.calls], ['/api/tags'])

    def test_transport_rejects_malformed_duplicate_and_error_json(self):
        for value in [b'{', b'{"models":[],"models":[]}', [], {'error': 'fixture error'}]:
            with self.subTest(value=value), self.assertRaises(ValueError):
                self.fixture.overrides['/api/tags'] = value
                self.client.identity(MODEL, DIGEST)

    def test_transport_enforces_request_and_response_bounds(self):
        with self.assertRaises(ValueError):
            self.client.request('/api/chat', {'text': 'x' * local.LIMIT})
        self.assertEqual(self.fixture.calls, [])
        self.fixture.overrides['/api/tags'] = b' ' * (local.LIMIT + 1)
        with self.assertRaises(ValueError):
            self.client.identity(MODEL, DIGEST)

    def test_success_writes_utf8_before_final_and_sends_nonstream_chat(self):
        text = 'fixture = "\u03bb"\n'
        self.fixture.chat['message']['content'] = json.dumps({'files': {'answer.py': text}})
        observed = []
        real_print = print
        def observe(value, **kwargs):
            if json.loads(value)['type'] == 'final':
                observed.append(self.target.read_text(encoding='utf-8'))
            real_print(value, **kwargs)
        with mock.patch('builtins.print', side_effect=observe):
            code, events = self.run_adapter()
        self.assertEqual((code, observed), (0, [text]))
        self.assertEqual([event['type'] for event in events], ['tool_call', 'final'])
        chat = next(body for _, path, body in self.fixture.calls if path == '/api/chat')
        self.assertEqual((chat['model'], chat['stream'], chat['format']), (MODEL, False, 'json'))
        self.assertEqual(json.loads(chat['messages'][1]['content'])['approved_files'],
                         {'answer.py': 'original'})

    def test_wrong_cwd_is_rejected_before_http(self):
        other = self.workspace / 'other'
        other.mkdir()
        self.request['workspace'] = str(other)
        self.assert_rejected()
        self.assertEqual(self.fixture.calls, [])

    def test_read_only_or_missing_permissions_rejected_before_http(self):
        for permissions in [{}, {'allowed_tools': ['read']}, {'allowed_tools': []}]:
            with self.subTest(permissions=permissions):
                self.request['permissions'] = permissions
                self.assert_rejected()
        self.assertEqual(self.fixture.calls, [])

    def test_invalid_prompt_or_request_model_rejected_before_http(self):
        for prompt in [None, '', '   ', 3, 'x' * (local.LIMIT // 4 + 1)]:
            with self.subTest(prompt_type=type(prompt).__name__):
                self.request['prompt'] = prompt
                self.assert_rejected()
        self.request.update(prompt='fixture', model='different:latest')
        self.assert_rejected()
        self.assertEqual(self.fixture.calls, [])

    def test_unsafe_approved_paths_rejected_before_http(self):
        for name in ['../escape.py', '/absolute', 'sub/../../escape', 'sub//file',
                     './answer.py', 'sub\\file', 'C:/escape', '.git/config', 'NUL', 'a.']:
            with self.subTest(name=name):
                self.args.files = [name]
                self.assert_rejected()
        self.assertEqual(self.fixture.calls, [])

    def test_duplicate_approved_paths_rejected_case_insensitively(self):
        for names in [['answer.py', 'answer.py'], ['answer.py', 'ANSWER.py']]:
            with self.subTest(names=names):
                self.args.files = names
                self.assert_rejected()
        self.assertEqual(self.fixture.calls, [])

    def test_unapproved_or_invalid_output_is_validated_before_any_write(self):
        for files in [{'answer.py': 'changed', 'unapproved.py': 'bad'},
                      {'../escape.py': 'bad'}, {'answer.py': 7}, {}]:
            with self.subTest(files=files):
                self.fixture.chat['message']['content'] = json.dumps({'files': files})
                self.assert_rejected()
        self.assertFalse((self.workspace / 'unapproved.py').exists())

    def test_duplicate_generated_json_keys_rejected_without_write(self):
        for content in ['{"files":{"answer.py":"first","answer.py":"second"}}',
                        '{"files":{"answer.py":"first"},"files":{"answer.py":"second"}}']:
            with self.subTest(content=content):
                self.fixture.chat['message']['content'] = content
                self.assert_rejected()

    def test_symlink_paths_rejected_using_portable_filesystem_mock(self):
        # Windows may prohibit creating symlinks: mock only the link observation.
        with mock.patch.object(Path, 'is_symlink', return_value=True):
            self.assert_rejected()
        self.assertEqual(self.fixture.calls, [])

    def test_hardlinked_target_cannot_modify_other_file(self):
        with tempfile.TemporaryDirectory() as outside:
            original = Path(outside) / 'original.py'
            original.write_text('original', encoding='utf-8')
            self.target.unlink()
            os.link(original, self.target)
            result = self.cli()
            events = [json.loads(line)['type'] for line in result.stdout.splitlines()]
            self.assertEqual((result.returncode, original.read_text(encoding='utf-8'), events),
                             (1, 'original', ['error']))

    def test_generation_must_finish_with_exact_model_and_message(self):
        for changes in [{'model': 'other:latest'}, {'done': False}, {'done': 1},
                        {'done_reason': 'length'}, {'message': {}},
                        {'message': {'content': None}}]:
            with self.subTest(changes=changes):
                response = dict(self.fixture.chat)
                self.fixture.overrides['/api/chat'] = dict(response, **changes)
                self.assert_rejected()

    def test_model_digest_change_after_generation_prevents_writes(self):
        def changed_response():
            self.fixture.tags['models'][0]['digest'] = 'b' * 64
            return self.fixture.chat
        self.fixture.overrides['/api/chat'] = changed_response
        self.assert_rejected()
        self.assertEqual(sum(path == '/api/tags' for _, path, _ in self.fixture.calls), 2)

    def test_cli_malformed_and_truncated_responses_exit_nonzero_without_final(self):
        for response in [b'{"private-marker":',
                         dict(self.fixture.chat, done=False, done_reason='length'),
                         dict(self.fixture.chat, message={'content': '{"files":'})]:
            with self.subTest(response=response):
                self.fixture.overrides['/api/chat'] = response
                result = self.cli()
                self.assertNotEqual(result.returncode, 0, result.stdout)
                events = [json.loads(line) for line in result.stdout.splitlines()]
                self.assertEqual([event['type'] for event in events], ['error'])
                self.assertFalse(events[0]['recoverable'])
                self.assertRegex(events[0]['message'], r'^Local worker failed: [A-Za-z]+$')
                self.assertNotIn('private-marker', result.stdout + result.stderr)
                self.assertEqual(self.target.read_text(encoding='utf-8'), 'original')


if __name__ == '__main__':
    unittest.main()
