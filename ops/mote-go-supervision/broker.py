"""Loopback-only fixed-target broker for the TLS-less MOTE executable."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import json
import secrets
import threading
import time
import urllib.request
import urllib.error
from credential import load_key

ENDPOINT = 'https://api.inceptionlabs.ai/v1/chat/completions'

ACTION_SCHEMA = {'name': 'MoteFileAction', 'strict': True, 'schema': {
    'type': 'object', 'properties': {
        'action': {'type': 'string', 'enum': ['read_file', 'write_file', 'list_dir', 'complete']},
        'path': {'type': 'string'}, 'content': {'type': 'string'}, 'summary': {'type': 'string'}},
    'required': ['action'], 'additionalProperties': False}}


def validate_action_response(value):
    """Refuse, never repair, malformed model actions before native side effects."""
    def unique_object(pairs):
        result = {}
        for key, item in pairs:
            if key in result:
                raise ValueError('Duplicate action key')
            result[key] = item
        return result
    choices = value.get('choices')
    if not isinstance(choices, list) or len(choices) != 1:
        raise ValueError('Exactly one action choice required')
    choice = choices[0]
    if choice.get('finish_reason') != 'stop':
        raise ValueError('Incomplete action response')
    text = choice.get('message', {}).get('content')
    if not isinstance(text, str):
        raise ValueError('Action string required')
    action = json.loads(text, object_pairs_hook=unique_object)
    if not isinstance(action, dict):
        raise ValueError('Action object required')
    fields = {'read_file': {'action', 'path'}, 'write_file': {'action', 'path', 'content'},
              'list_dir': {'action', 'path'}, 'complete': {'action', 'summary'}}
    name = action.get('action')
    if not isinstance(name, str) or name not in fields or set(action) != fields[name]:
        raise ValueError('Unexpected action fields')
    if not all(isinstance(item, str) for item in action.values()):
        raise ValueError('Action fields must be strings')
    if name != 'complete' and not action['path']:
        raise ValueError('Empty action path')


def live_transport(payload):
    key = load_key()
    request = urllib.request.Request(ENDPOINT, data=json.dumps(payload).encode(),
        headers={'Authorization': 'Bearer ' + key, 'Content-Type': 'application/json'})
    try:
        with urllib.request.urlopen(request, timeout=90) as response:
            data = response.read(8 * 1024 * 1024 + 1)
            if len(data) > 8 * 1024 * 1024:
                raise RuntimeError('Provider response exceeds quota')
            return json.loads(data)
    except urllib.error.HTTPError as error:
        raise RuntimeError('Inception HTTP ' + str(error.code)) from None


class MercuryBroker:
    def __init__(self, transport=live_transport, max_requests=80, max_tokens=1000000,
                 completion_tokens=12288, action_schema=False, capture_root=None,
                 reasoning_effort='low', write_target=None):
        if type(completion_tokens) is not int or not 128 <= completion_tokens <= 65536:
            raise ValueError('Invalid completion budget')
        if reasoning_effort not in ('instant', 'low', 'medium', 'high'):
            raise ValueError('Invalid reasoning effort')
        self.transport = transport
        self.max_requests = max_requests
        self.max_tokens = max_tokens
        self.completion_tokens = completion_tokens
        self.capture_root = Path(capture_root) if capture_root is not None else None
        if self.capture_root is not None:
            self.capture_root.mkdir()
        self.requests = self.tokens = 0
        self.token = secrets.token_urlsafe(32)
        self.lock = threading.Lock()
        self.records = []
        owner = self

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass

            def reply(self, status, value):
                raw = json.dumps(value).encode()
                self.send_response(status)
                self.send_header('Content-Type', 'application/json')
                self.send_header('Content-Length', str(len(raw)))
                self.end_headers()
                self.wfile.write(raw)

            def do_POST(self):
                if self.path != '/v1/chat/completions':
                    return self.reply(404, {'error': 'Unsupported endpoint'})
                if self.headers.get('Authorization') != 'Bearer ' + owner.token:
                    return self.reply(401, {'error': 'Unauthorized'})
                try:
                    size = int(self.headers.get('Content-Length', '-1'))
                    if not 0 <= size <= 2 * 1024 * 1024:
                        raise ValueError('Request size out of bounds')
                    payload = json.loads(self.rfile.read(size))
                    if not isinstance(payload, dict) or payload.get('model') != 'mercury-3':
                        raise ValueError('Only mercury-3 is authorized')
                    if payload.get('stream') not in (None, False):
                        raise ValueError('Streaming is unsupported')
                    if not isinstance(payload.get('messages'), list):
                        raise ValueError('Messages array required')
                    allowed = {'model', 'messages', 'temperature', 'top_p', 'max_tokens',
                               'max_completion_tokens', 'stream', 'response_format',
                               'reasoning_effort', 'tools', 'tool_choice', 'stop'}
                    if set(payload) - allowed:
                        raise ValueError('Unknown request fields')
                    payload.pop('max_tokens', None)
                    payload['max_completion_tokens'] = owner.completion_tokens
                    payload['reasoning_effort'] = reasoning_effort
                    if action_schema:
                        # Native MOTE supplies action shapes. Both constrained
                        # modes returned malformed actions in retained probes;
                        # keep native text generation and validate before effects.
                        payload.pop('response_format', None)
                        # A stop delimiter can split valid formatted JSON before
                        # its closing brace. Validate the complete response instead.
                        payload.pop('stop', None)
                        if write_target is not None:
                            payload['response_format'] = {'type': 'json_schema', 'json_schema': {
                                'name': 'SingleOwnedWrite', 'strict': True, 'schema': {
                                    'type': 'object', 'properties': {
                                        'action': {'type': 'string', 'enum': ['write_file']},
                                        'path': {'type': 'string', 'enum': [write_target]},
                                        'content': {'type': 'string'}},
                                    'required': ['action', 'path', 'content'],
                                    'additionalProperties': False}}}
                except (ValueError, TypeError):
                    return self.reply(400, {'error': 'Invalid bounded model request'})
                with owner.lock:
                    if owner.requests >= owner.max_requests or owner.tokens >= owner.max_tokens:
                        return self.reply(429, {'error': 'Mission request/token budget exhausted'})
                    owner.requests += 1
                    started = time.monotonic()
                    usage = None
                    try:
                        if owner.capture_root is not None:
                            (owner.capture_root / ('request-%04d.json' % owner.requests)).write_text(
                                json.dumps(payload, ensure_ascii=False, indent=2), encoding='utf-8')
                        value = owner.transport(payload)
                        if owner.capture_root is not None:
                            (owner.capture_root / ('response-%04d.json' % owner.requests)).write_text(
                                json.dumps(value, ensure_ascii=False, indent=2), encoding='utf-8')
                        usage = value.get('usage', {})
                        tokens = usage.get('total_tokens')
                        if type(tokens) is not int or tokens < 0:
                            raise ValueError('Missing authoritative token usage')
                        owner.tokens += tokens
                        if action_schema:
                            validate_action_response(value)
                            if write_target is not None:
                                action = json.loads(value['choices'][0]['message']['content'])
                                if action['action'] != 'write_file' or action.get('path') != write_target:
                                    raise ValueError('Response violates owned write profile')
                        owner.records.append({'request': owner.requests, 'state': 'completed',
                            'usage': usage, 'elapsed_seconds': time.monotonic() - started,
                            'finish_reasons': [choice.get('finish_reason') for choice in value.get('choices', [])]})
                    except Exception as error:
                        owner.records.append({'request': owner.requests, 'state': 'failed',
                            'error_type': type(error).__name__,
                            **({'usage': usage} if isinstance(usage, dict) else {})})
                        return self.reply(502, {'error': 'Fixed Inception transport failed'})
                return self.reply(200, value)

        self.server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        self.server.daemon_threads = True
        self.base_url = 'http://127.0.0.1:' + str(self.server.server_port)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *args):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=5)
