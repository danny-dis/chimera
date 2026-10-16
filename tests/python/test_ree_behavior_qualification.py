"""Synthetic build-binding and admission tests, not a real Cargo receipt."""
import importlib
import json
import os
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))


class DiscoveryQualificationTests(unittest.TestCase):
    def load(self):
        self.assertTrue((ROOT / 'scripts/verify_ree_behavior_discovery.py').is_file(), 'discovery qualifier missing')
        return importlib.import_module('verify_ree_behavior_discovery')

    def test_explicit_trusted_execution_required(self):
        module = self.load()
        for value in [False, None, 1, 'yes']:
            with self.subTest(value=value), self.assertRaises(RuntimeError):
                module.preflight(value)
        module.preflight(True)

    def test_build_binding_requires_successful_exact_local_observer_artifact(self):
        module = self.load()
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary).resolve()
            source = root / 'crates/ghost-ree/src/bin/ghost-ree-observe.rs'
            binary = root / ('target/debug/ghost-ree-observe.exe' if os.name == 'nt' else 'target/debug/ghost-ree-observe')
            source.parent.mkdir(parents=True)
            binary.parent.mkdir(parents=True)
            source.write_text('// Synthetic test source, not compiled.')
            binary.write_bytes(b'not-a-real-executable')
            artifact = {'reason': 'compiler-artifact', 'target': {'name': 'ghost-ree-observe', 'kind': ['bin'],
                        'src_path': str(source)}, 'executable': str(binary)}
            finished = {'reason': 'build-finished', 'success': True}
            raw = b'\n'.join(json.dumps(row).encode() for row in [artifact, finished])
            self.assertEqual(module.validate_observer_artifact(root, raw), binary)
            for rows in [[artifact], [artifact, dict(finished, success=False)], [artifact, artifact, finished],
                         [dict(artifact, executable=str(source)), finished],
                         [dict(artifact, target=dict(artifact['target'], src_path=str(binary))), finished]]:
                with self.subTest(rows=rows), self.assertRaises(RuntimeError):
                    module.validate_observer_artifact(root, b'\n'.join(json.dumps(row).encode() for row in rows))
