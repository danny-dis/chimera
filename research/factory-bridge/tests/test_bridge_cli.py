"""Real entrypoint argument handling; no inference or native dispatch."""
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[3] / 'scripts' / 'research_factory_bridge.py'


class BridgeCLITests(unittest.TestCase):
    def test_malformed_collected_finding_refuses_without_native_dispatch(self):
        import json
        sys.path.insert(0, str(SCRIPT.parents[1] / 'research' / 'factory-bridge'))
        from bridge_common import file_pin, sha256
        from bridge_lifecycle import bridge_configure
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary).resolve()
            root, collection = directory / 'bridge', directory / 'collection'
            config = bridge_configure(root, file_pin(Path(sys.executable).resolve()))
            collection.mkdir()
            raw = b'{}'
            (collection / 'report.json').write_bytes(raw)
            binding = {'schema_version': 1, 'bridge_root': str(root), 'research': config['research'],
                       'finding': None, 'report_digest': sha256(raw)}
            (collection / 'finding.json').write_text(json.dumps(binding))
            process = subprocess.run([sys.executable, '-B', str(SCRIPT), 'verify',
                                      '--root', str(root), '--collection', str(collection)],
                                     capture_output=True, timeout=30)
            self.assertEqual(process.returncode, 2, process.stderr)
            self.assertNotIn(b'Traceback', process.stderr)
            self.assertEqual(list((root / 'operations').iterdir()), [])

    def test_refused_factory_execution_has_nonzero_cli_exit(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary).resolve()
            process = subprocess.run([
                sys.executable, '-B', str(SCRIPT), 'execute', '--root', str(root),
                '--approval', str(root / 'absent.json'), '--approval-sha256', 'sha256:' + '0' * 64],
                capture_output=True, timeout=30)
            self.assertNotEqual(process.returncode, 0,
                                'failed Factory receipt must not be CLI success: ' + repr(process.stdout))

    def test_help_exposes_only_explicit_bridge_operations(self):
        self.assertTrue(SCRIPT.is_file(), 'operator bridge entrypoint is not implemented')
        process = subprocess.run([sys.executable, '-B', str(SCRIPT), '--help'],
                                 capture_output=True, timeout=30)
        self.assertEqual(process.returncode, 0, process.stderr)
        for command in (b'configure', b'submit', b'status', b'cancel', b'collect', b'template'):
            self.assertIn(command, process.stdout)
        self.assertNotIn(b'proposer-config', process.stdout)


class QualificationCLITests(unittest.TestCase):
    def test_source_inventory_binds_nested_fixture_helpers_and_detects_drift(self):
        import importlib.util
        spec = importlib.util.spec_from_file_location('bridge_qualification', SCRIPT.with_name('verify_research_factory_bridge.py'))
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        self.assertTrue(hasattr(module, 'bridge_qualification_sources'),
                        'qualification needs a tested complete source inventory')
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary).resolve()
            paths = ['scripts/research_factory_bridge.py', 'scripts/verify_research_factory_bridge.py',
                     'research/factory-bridge/bridge_common.py',
                     'research/factory-bridge/tests/_bridge_native_fixture.py',
                     'research/factory-bridge/tests/nested/fixture.py']
            for name in paths:
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(b'# explicit synthetic code fixture\n')
            frozen = module.bridge_qualification_sources(root)
            helper = root / paths[3]
            self.assertIn(helper, frozen)
            self.assertIn(root / paths[4], frozen)
            module.verify_bridge_qualification_sources(root, frozen)
            helper.write_bytes(b'# same-size changed code fixture!\n')
            with self.assertRaises(ValueError):
                module.verify_bridge_qualification_sources(root, frozen)

    def test_qualification_help_requires_explicit_local_fixture_consent(self):
        script = SCRIPT.with_name('verify_research_factory_bridge.py')
        self.assertTrue(script.is_file(), 'combined qualifier is not implemented')
        process = subprocess.run([sys.executable, '-B', str(script), '--help'],
                                 capture_output=True, timeout=30)
        self.assertEqual(process.returncode, 0, process.stderr)
        self.assertIn(b'--allow-trusted-local-fixtures', process.stdout)
        self.assertIn(b'--research-sha256', process.stdout)
        self.assertIn(b'--factory-sha256', process.stdout)


if __name__ == '__main__':
    unittest.main()
