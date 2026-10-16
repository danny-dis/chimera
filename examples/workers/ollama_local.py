"""Bounded native Ollama transport. Cooperative loopback service, not attestation."""
import ipaddress
import json
import re

import urllib.parse
import urllib.request

LIMIT = 1024 * 1024


def endpoint_url(value):
    parsed = urllib.parse.urlsplit(value)
    if (parsed.scheme != 'http' or parsed.username is not None
            or parsed.password is not None or parsed.path not in ('', '/')
            or parsed.query or parsed.fragment or not parsed.port):
        raise ValueError('Expected an explicit http numeric-loopback endpoint and port')
    if parsed.hostname not in ('127.0.0.1', '::1'):
        raise ValueError('Only literal 127.0.0.1 or ::1 endpoints are supported')
    if not ipaddress.ip_address(parsed.hostname).is_loopback:
        raise ValueError('Endpoint must be loopback')
    return value.rstrip('/')


def decode_json(value):
    def unique(pairs):
        result = {}
        for key, item in pairs:
            if key in result:
                raise ValueError('Duplicate JSON key')
            result[key] = item
        return result
    return json.loads(value, object_pairs_hook=unique)


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        raise ValueError('Redirects are forbidden')


class LocalOllama:
    def __init__(self, endpoint, timeout=60):
        self.endpoint = endpoint_url(endpoint)
        if type(timeout) not in (int, float) or not 0 < timeout <= 300:
            raise ValueError('Timeout must be within 0..300 seconds')
        self.timeout = timeout
        self.opener = urllib.request.build_opener(
            urllib.request.ProxyHandler({}), NoRedirect())

    def request(self, path, body=None):
        data = None if body is None else json.dumps(body).encode('utf-8')
        if data is not None and len(data) > LIMIT:
            raise ValueError('Request exceeds limit')
        request = urllib.request.Request(self.endpoint + path, data=data,
                                         headers={'Content-Type': 'application/json'})
        with self.opener.open(request, timeout=self.timeout) as response:
            lengths = response.headers.get_all('Content-Length', [])
            if (len(lengths) > 1 or (lengths and not lengths[0].isdigit())
                    or (lengths and int(lengths[0]) > LIMIT)):
                raise ValueError('Invalid or excessive response length')
            content = response.read(LIMIT + 1)
            if lengths and len(content) != int(lengths[0]):
                raise ValueError('Truncated response')
        if len(content) > LIMIT:
            raise ValueError('Response exceeds limit')
        result = decode_json(content)
        if not isinstance(result, dict) or 'error' in result:
            raise ValueError('Invalid Ollama response')
        return result

    def identity(self, model, expected_digest=None):
        if (not isinstance(model, str) or not model or len(model) > 256
                or not re.fullmatch(r'[A-Za-z0-9_.:/-]+', model)
                or 'cloud' in model.lower().split(':')[-1]):
            raise ValueError('An explicit non-cloud installed model ID is required')
        models = self.request('/api/tags').get('models')
        if not isinstance(models, list) or len(models) > 4096:
            raise ValueError('Invalid installed model inventory')
        matches = [item for item in models if isinstance(item, dict)
                   and item.get('name') == model]
        if len(matches) != 1:
            raise ValueError('Model ID must match exactly one installed entry')
        item = matches[0]
        info = self.request('/api/show', {'model': model})
        for metadata in (item, info):
            if metadata.get('remote_model') or metadata.get('remote_host'):
                raise ValueError('Cloud or remote-backed models are forbidden')
        digest = item.get('digest')
        if not isinstance(digest, str) or not re.fullmatch(r'[a-f0-9]{64}', digest):
            raise ValueError('Installed model requires a SHA-256 digest')
        if expected_digest is not None and digest != expected_digest:
            raise ValueError('Installed model digest changed')
        if type(item.get('size')) is not int or item['size'] <= 0:
            raise ValueError('Local model bytes are required')
        details = info.get('details')
        if not isinstance(details, dict) or details.get('format') != 'gguf':
            raise ValueError('Only locally installed GGUF models are supported')
        capabilities = info.get('capabilities')
        if (not isinstance(capabilities, list)
                or any(not isinstance(capability, str) for capability in capabilities)
                or 'completion' not in capabilities):
            raise ValueError('Model does not declare completion support')
        return {'model': model, 'digest': digest, 'size': item['size']}
