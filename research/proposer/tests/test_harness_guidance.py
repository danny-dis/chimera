"""Fixed-role guidance tests; no inference or network calls."""
import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location(
    'harness_adapter', Path(__file__).resolve().parents[1] / 'local_model.py')
ADAPTER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ADAPTER)


class HarnessGuidance(unittest.TestCase):
    def test_controller_role_selects_fixed_composition_guidance(self):
        guidance = getattr(ADAPTER, 'harness_guidance', None)
        self.assertTrue(callable(guidance), 'fixed harness role guidance is missing')
        text = guidance({'stage': 'compose'})
        self.assertIn('Compose', text)
        self.assertIn('measured', text)
        self.assertEqual(guidance(None), '')
        with self.assertRaises(ValueError):
            guidance({'stage': 'rewrite_evaluator'})

    def test_transport_mounts_role_in_system_not_untrusted_feedback(self):
        import json
        from unittest.mock import MagicMock, patch
        response = MagicMock()
        response.__enter__.return_value = response
        response.code = 200
        response.read1.return_value = b''
        response.length = None
        opener = MagicMock()
        opener.open.return_value = response
        request = dict(endpoint='http://127.0.0.1:11434/v1/chat/completions',
                       model='not-invoked', timeout_ms=1000,
                       feedback={'stage': 'rewrite_evaluator'},
                       harness={'stage': 'compose'})
        with patch.object(ADAPTER.urllib.request, 'build_opener', return_value=opener):
            ADAPTER.complete(request)
        payload = json.loads(opener.open.call_args.args[0].data)
        self.assertIn('Harness refinement stage: Compose', payload['messages'][0]['content'])
        self.assertNotIn('rewrite_evaluator', payload['messages'][0]['content'])
        self.assertIn('rewrite_evaluator', payload['messages'][1]['content'])


if __name__ == '__main__':
    unittest.main()
