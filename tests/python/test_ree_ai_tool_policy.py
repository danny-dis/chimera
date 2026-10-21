"""Synthetic worker invocation: assert advertised tools match admitted trace surface."""
import contextlib
import io
import json
from pathlib import Path
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
import ree_ai_worker as worker
from test_ree_ai_worker import synthetic_events, jsonl


class QualifiedToolPolicy(unittest.TestCase):
    def test_worker_denies_unqualified_discovery_tools_in_both_permission_layers(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            workspace, receipts = root/'workspace', root/'receipts'
            workspace.mkdir()
            receipts.mkdir()
            request = {'workspace': str(workspace), 'prompt': 'SYNTHETIC public approved contract'}
            def capture(command, cwd, output, environment, **kwargs):
                (output/'opencode.stdout').write_bytes(jsonl(synthetic_events()))
                (output/'opencode.stderr').write_bytes(b'')
                return {'state':'complete','returncode':0}
            argv = ['ree_ai_worker.py','--opencode',str(Path(sys.executable).resolve()),
                    '--model','opencode/space-bunny-free','--receipt-dir',str(receipts),
                    '--allow-authored-external-model']
            with patch.object(sys, 'argv', argv), \
                 patch.object(sys, 'stdin', SimpleNamespace(buffer=io.BytesIO(json.dumps(request).encode()))), \
                 patch.object(Path, 'cwd', return_value=workspace), \
                 patch.object(worker, 'capture_child', side_effect=capture) as child, \
                 contextlib.redirect_stdout(io.StringIO()):
                worker.main()
            child.assert_called_once()
            report = json.loads((receipts/'attempt/worker.json').read_bytes())
            for permissions in [report['config']['permission'],report['config']['agent']['ree-build']['permission']]:
                with self.subTest(permissions=permissions):
                    self.assertEqual(permissions['read'], 'allow')
                    self.assertEqual(permissions['edit'], 'allow')
                    self.assertEqual(permissions['glob'], 'deny')
                    self.assertEqual(permissions['grep'], 'deny')
                    self.assertEqual(permissions['bash'], 'deny')


if __name__ == '__main__':
    unittest.main()
