import json
import unittest
from test_broker import BrokerTests
from broker import MercuryBroker


class FramingTests(unittest.TestCase):
    def test_pretty_printed_action_is_not_cut_at_blank_line(self):
        original = '{\n"action":"write_file",\n"path":"tiny.go",\n"content":"package tiny\\n"\n\n}'
        seen = []
        def honoring_stop(payload):
            seen.append(payload)
            text = original
            for delimiter in payload.get('stop', []):
                text = text.split(delimiter, 1)[0]
            return {'choices': [{'finish_reason': 'stop', 'message': {'content': text}}],
                    'usage': {'total_tokens': 9}}
        with MercuryBroker(honoring_stop, action_schema=True) as broker:
            code, result = BrokerTests().request(broker, {'model': 'mercury-3', 'messages': []})
            self.assertEqual(code, 200, 'Stop delimiter truncated a complete valid action')
            self.assertEqual(result['choices'][0]['message']['content'], original)
            self.assertNotIn('stop', seen[0])
            self.assertEqual(broker.tokens, 9)


if __name__ == '__main__':
    unittest.main(verbosity=2)
