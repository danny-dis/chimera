"""A Factory-only checkout must qualify against explicit standalone Research sources."""
import importlib.util
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

SCRIPT = Path(__file__).resolve().parents[3] / 'scripts/verify_research_factory_bridge.py'


class StandaloneResearchDistributionTests(unittest.TestCase):
    def setUp(self):
        spec = importlib.util.spec_from_file_location('standalone_bridge_qualification', SCRIPT)
        self.module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.module)

    def test_parser_accepts_explicit_standalone_research_source_root(self):
        parser = self.module.qualification_parser()
        self.assertIn('--research-source-root', parser._option_string_actions)
        arguments = ['--research', 'C:/research.exe', '--research-sha256', 'sha256:' + '0' * 64,
                     '--factory', 'C:/factory.exe', '--factory-sha256', 'sha256:' + '1' * 64,
                     '--factory-source-root', 'C:/factory', '--factory-qualification', 'C:/proof.json',
                     '--output', 'C:/new-output', '--research-source-root', 'C:/standalone-research']
        args = parser.parse_args(arguments)
        self.assertEqual(args.research_source_root, Path('C:/standalone-research'))

    def test_explicit_root_does_not_require_research_sources_in_factory_checkout(self):
        self.assertTrue(hasattr(self.module, 'qualification_research_root'))
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary).resolve()
            factory, research = root / 'factory', root / 'standalone'
            factory.mkdir()
            manifest = research / 'docs/validation/ghost-research-adaptive/source-manifest.txt'
            manifest.parent.mkdir(parents=True)
            manifest.write_bytes(b'{"source_files":{}}')
            (research / 'research/context-selection').mkdir(parents=True)
            with patch.object(self.module, 'ROOT', factory):
                self.assertEqual(self.module.qualification_research_root(research), research)
            with patch.object(self.module, 'ROOT', research):
                self.assertEqual(self.module.qualification_research_root(), research)

    def test_missing_standalone_root_is_an_actionable_refusal(self):
        self.assertTrue(hasattr(self.module, 'qualification_research_root'))
        with tempfile.TemporaryDirectory() as temporary:
            factory = Path(temporary).resolve()
            with patch.object(self.module, 'ROOT', factory):
                with self.assertRaisesRegex(ValueError, 'research-source-root'):
                    self.module.qualification_research_root()
            self.assertEqual(list(factory.iterdir()), [])


if __name__ == '__main__':
    unittest.main()
