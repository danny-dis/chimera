import json
import unittest
import urllib.request
import urllib.error
from broker import MercuryBroker


class BrokerTests(unittest.TestCase):
    def request(self, broker, payload, token=None, path='/v1/chat/completions'):
        request = urllib.request.Request(broker.base_url + path,
            data=json.dumps(payload).encode(),
            headers={'Authorization': 'Bearer ' + (token or broker.token),
                     'Content-Type': 'application/json'})
        try:
            with urllib.request.urlopen(request, timeout=5) as response:
                return response.status, json.load(response)
        except urllib.error.HTTPError as error:
            return error.code, json.load(error)

    def test_invalid_authorization_never_dispatches(self):
        with MercuryBroker(lambda payload: self.fail('must not dispatch')) as broker:
            self.assertEqual(self.request(broker, {}, token='wrong')[0], 401)
            self.assertEqual(broker.requests, 0)

    def test_wrong_path_never_dispatches(self):
        with MercuryBroker(lambda payload: self.fail('must not dispatch')) as broker:
            self.assertEqual(self.request(broker, {}, path='/proxy')[0], 404)

    def test_wrong_model_never_dispatches(self):
        with MercuryBroker(lambda payload: self.fail('must not dispatch')) as broker:
            self.assertEqual(self.request(broker, {'model': 'other', 'messages': []})[0], 400)

    def test_streaming_is_not_silently_misrepresented(self):
        with MercuryBroker(lambda payload: self.fail('must not dispatch')) as broker:
            self.assertEqual(self.request(broker, {'model': 'mercury-3', 'messages': [], 'stream': True})[0], 400)

    def test_success_preserves_content_and_accounts_usage(self):
        seen = []
        def transport(payload):
            seen.append(payload)
            return {'choices': [{'message': {'content': 'authored fixture'}}],
                    'usage': {'total_tokens': 7}}
        with MercuryBroker(transport) as broker:
            code, value = self.request(broker, {'model': 'mercury-3', 'messages': [], 'max_tokens': 999999})
            self.assertEqual(code, 200)
            self.assertEqual(value['choices'][0]['message']['content'], 'authored fixture')
            self.assertEqual(broker.tokens, 7)
            self.assertEqual(broker.requests, 1)
            self.assertNotIn('max_tokens', seen[0])
            self.assertEqual(seen[0]['max_completion_tokens'], 12288)

    def test_request_limit_refuses_without_another_dispatch(self):
        with MercuryBroker(lambda payload: {'usage': {'total_tokens': 2}}, max_requests=1) as broker:
            data = {'model': 'mercury-3', 'messages': []}
            self.assertEqual(self.request(broker, data)[0], 200)
            self.assertEqual(self.request(broker, data)[0], 429)
            self.assertEqual(broker.requests, 1)

    def test_token_limit_refuses_further_dispatch(self):
        with MercuryBroker(lambda payload: {'usage': {'total_tokens': 10}}, max_tokens=8) as broker:
            data = {'model': 'mercury-3', 'messages': []}
            self.assertEqual(self.request(broker, data)[0], 200)
            self.assertEqual(self.request(broker, data)[0], 429)

    def test_larger_coding_completion_budget_is_explicit(self):
        seen = []
        def transport(payload):
            seen.append(payload)
            return {'usage': {'total_tokens': 1}}
        with MercuryBroker(transport, completion_tokens=32768) as broker:
            self.assertEqual(self.request(broker, {'model': 'mercury-3', 'messages': []})[0], 200)
            self.assertEqual(seen[0]['max_completion_tokens'], 32768)

    def test_reasoning_effort_is_explicit_and_validated(self):
        seen = []
        def transport(payload):
            seen.append(payload)
            return {'usage': {'total_tokens': 1}}
        with MercuryBroker(transport, reasoning_effort='instant') as broker:
            self.assertEqual(self.request(broker, {'model': 'mercury-3', 'messages': []})[0], 200)
            self.assertEqual(seen[0]['reasoning_effort'], 'instant')
        with self.assertRaises(ValueError):
            MercuryBroker(transport, reasoning_effort='invented')

    def test_native_text_action_mode_without_synthesizing_content(self):
        seen = []
        def transport(payload):
            seen.append(payload)
            return {'choices': [{'finish_reason': 'stop', 'message': {'content': '{"action":"complete","summary":"fixture"}'}}],
                    'usage': {'total_tokens': 1}}
        with MercuryBroker(transport, action_schema=True) as broker:
            code, value = self.request(broker, {'model': 'mercury-3', 'messages': []})
            self.assertEqual(code, 200)
            self.assertEqual(value['choices'][0]['message']['content'], '{"action":"complete","summary":"fixture"}')
            self.assertNotIn('response_format', seen[0])
            self.assertNotIn('stop', seen[0])

    def test_malformed_real_response_shapes_refused_and_usage_retained(self):
        cases = [
            '{"action":"write_file","path":"x.go","content":"partial","err":"remaining source"}',
            '{"action":"read_file","path":""}',
            '{"action":"write_file","path":"x","content":"a","content":"b"}',
            '{"action":"read_file","path":"x"}\n\n{"action":"complete","summary":"batch"}',
        ]
        for text in cases:
            with self.subTest(text=text):
                def transport(payload):
                    return {'choices': [{'finish_reason': 'stop', 'message': {'content': text}}],
                            'usage': {'prompt_tokens': 4, 'completion_tokens': 3, 'total_tokens': 7}}
                with MercuryBroker(transport, action_schema=True) as broker:
                    code, _ = self.request(broker, {'model': 'mercury-3', 'messages': []})
                    self.assertEqual(code, 502)
                    self.assertEqual(broker.tokens, 7)
                    self.assertEqual(broker.records[0]['usage']['total_tokens'], 7)
                    self.assertEqual(broker.records[0]['state'], 'failed')


if __name__ == '__main__':
    unittest.main(verbosity=2)
