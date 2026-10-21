"""Fail-closed terminal acceptance at the native-component boundary."""
import importlib
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / 'research/factory-bridge'))
sys.path.insert(0, str(ROOT / 'research/system'))
from bridge_common import BridgeError, canonical, sha256


class TerminalAcceptanceTests(unittest.TestCase):
    def test_failed_final_readback_cannot_return_or_persist_acceptance(self):
        pipeline = importlib.import_module('system_pipeline')
        with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR')) as folder:
            root = Path(folder).resolve()
            session = root / 'session'
            session.mkdir()
            repo = root / 'repo'
            repo.mkdir()
            comparison = session / 'comparison'
            comparison.mkdir()
            (comparison / 'comparison.json').write_bytes(b'{}')
            template = {field: False for field in pipeline.CONSENT_FIELDS}
            template['operator'] = ''
            (session / 'factory-template.json').write_bytes(canonical(template))
            approval = {field: True for field in pipeline.CONSENT_FIELDS}
            approval['operator'] = 'declared-fixture'
            approval_path = root / 'approval.json'
            approval_path.write_bytes(canonical(approval))
            (session / 'prepared.json').write_bytes(b'{}')
            prepared = {'research': {}, 'case_count': 1}
            config = {'factory': {'repo': str(repo)}}
            factory = {'passed': True, 'unknown_effect': False,
                       'candidate': {'worktree': str(root / 'candidate')}}
            compared = {'state': 'passed', 'integrity_verified': True,
                        'general_equivalence': False, 'cases': [{'matches': True}]}
            with patch('system_readback.verify_prepared', return_value=(config, prepared)), \
                 patch('system_pipeline.execute_handoff', return_value=factory), \
                 patch('system_pipeline.invoke_ree', return_value=compared), \
                 patch('system_readback.verify_system', side_effect=BridgeError('candidate identity mismatch')):
                result = pipeline.execute_system(session, approval_path,
                                                 sha256(approval_path.read_bytes()), True)
            self.assertFalse(result['accepted'])
            self.assertEqual(result['state'], 'failed')
            self.assertTrue(result['unknown_effect'])
            import json
            saved = json.loads((session / 'result.json').read_text())
            self.assertEqual(saved, result)
            self.assertIn('candidate identity mismatch', saved['error'])


if __name__ == '__main__':
    unittest.main()
