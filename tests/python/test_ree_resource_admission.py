"""Resource checks must run before actual engine dispatch, not just print advice."""
from pathlib import Path
import os
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / 'research/investigation'), str(ROOT / 'research/investigation/tests')]
from investigation_runner import run
from bridge_common import file_pin, new_json
from synthetic_protocol import make_request, SyntheticCapture


class ResourceAdmissionTests(unittest.TestCase):
    def setUp(self):
        scratch = Path('C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch') if os.name == 'nt' else Path(tempfile.gettempdir())
        scratch.mkdir(parents=True, exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(dir=scratch)
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()
        self.value = make_request(self.root)
        self.request = self.root / 'evidence/request.json'
        new_json(self.request, self.value)

    def test_real_dispatch_requires_resource_policy_without_creating_session(self):
        with patch('subprocess.Popen', side_effect=AssertionError('must not dispatch')):
            with self.assertRaisesRegex(ValueError, 'resource policy required'):
                run(self.request, True, True, True)
        self.assertFalse(Path(self.value['output']).exists())

    def test_actual_low_resources_block_before_capture_or_output(self):
        policy = {'schema_version': 1, 'purpose': 'ree-native',
                  'required_available_memory_bytes': 1 << 60,
                  'required_free_disk_bytes': 1, 'workspace': str(self.root),
                  'assets': [{'role': 'runtime', 'path': self.value['binary']['path']}],
                  'qualification': None}
        path = self.root / 'evidence/resources.json'
        new_json(path, policy)
        capture = SyntheticCapture(self.value)
        with self.assertRaisesRegex(ValueError, 'prerequisites blocked'):
            run(self.request, True, True, True, capture,
                resource_policy_path=path, resource_policy_sha256=file_pin(path)['sha256'])
        self.assertFalse(capture.calls)
        self.assertFalse(Path(self.value['output']).exists())


    def test_nonobject_pinned_policy_is_structured_refusal_before_dispatch(self):
        import contextlib
        import importlib.util
        import io
        import json
        from bridge_common import BridgeError
        spec = importlib.util.spec_from_file_location('resource_cli_control', ROOT / 'scripts/ree_investigate.py')
        cli = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cli)
        for index, value in enumerate((None, [], 1, 'policy', True)):
            with self.subTest(policy=value):
                path = self.root / ('evidence/nonobject-' + str(index) + '.json')
                new_json(path, value)
                with patch('subprocess.Popen', side_effect=AssertionError('must not dispatch')):
                    with self.assertRaisesRegex(BridgeError, 'resource policy must be an object'):
                        run(self.request, True, True, True, resource_policy_path=path,
                            resource_policy_sha256=file_pin(path)['sha256'])
                    stderr = io.StringIO()
                    with contextlib.redirect_stderr(stderr):
                        code = cli.main(['run', '--request', str(self.request),
                                         '--resource-policy', str(path),
                                         '--resource-policy-sha256', file_pin(path)['sha256'],
                                         '--trusted-local', '--allow-engine-execution', '--allow-loopback-ipc'])
                    self.assertEqual(code, 2)
                    self.assertEqual(json.loads(stderr.getvalue()),
                                     {'status': 'rejected', 'error': 'resource policy must be an object'})
                self.assertFalse(Path(self.value['output']).exists())


if __name__ == '__main__':
    unittest.main()
