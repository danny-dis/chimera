"""Offline CLI and public-only feedback integration guards, not model evidence."""
import importlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))


class ProfileCLI(unittest.TestCase):
    def test_help_exposes_named_fixture_and_explicit_seeded_repair(self):
        result = subprocess.run([sys.executable, str(ROOT / 'scripts/verify_ree_ai_reconstruction.py'), '--help'],
                                capture_output=True, timeout=20)
        self.assertEqual(result.returncode, 0)
        self.assertIn(b'--fixture {inventory,intervals}', result.stdout)
        self.assertIn(b'--repair-seeded-candidate', result.stdout)

    def test_public_seed_runs_only_public_input_and_rejects_a_wrong_original(self):
        import shutil
        module = importlib.import_module('ree_ai_profiles')
        self.assertTrue(hasattr(module, 'prepare_seeded_repair'), 'public seed execution gate missing')
        node = shutil.which('node')
        self.assertIsNotNone(node)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            fixture, original, seed = [root / name for name in ['fixture', 'original', 'seed']]
            for path in [fixture, original, seed]:
                path.mkdir()
            public = {'input': {'SYNTHETIC_PUBLIC': True}, 'expected': {'ok': True}}
            (fixture / 'public.json').write_text(json.dumps(public))
            (fixture / 'scenarios.json').write_text('PRIVATE_HOLDOUT_NEVER_READ')
            (original / 'main.cjs').write_text('process.stdout.write(JSON.stringify({ok:true}));')
            (seed / 'main.cjs').write_text('process.stdout.write(JSON.stringify({ok:false}));')
            calls = []
            def run(name, command, **kwargs):
                calls.append((name, command))
                return subprocess.run(list(map(str, command)), capture_output=True, timeout=kwargs['timeout'])
            profile = {'fixture': fixture, 'repair': True}
            text, binding = module.prepare_seeded_repair(profile, node, original, seed, run)
            self.assertEqual(len(calls), 2)
            self.assertTrue(all(json.loads(command[-1]) == public['input'] for _, command in calls))
            self.assertNotIn('PRIVATE_HOLDOUT', text)
            self.assertEqual(binding['public_feedback_only'], True)
            self.assertEqual(len(binding['seed_sha256']), 64)
            (original / 'main.cjs').write_text('process.stdout.write(JSON.stringify({ok:false}));')
            with self.assertRaisesRegex(RuntimeError, 'public oracle'):
                module.prepare_seeded_repair(profile, node, original, seed, run)


if __name__ == '__main__':
    unittest.main()
