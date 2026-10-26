"""Consuming final-command acceptance tests, never model qualification."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
sys.path.insert(0, str(ROOT / 'research/factory-bridge'))
from bridge_common import file_pin, canonical
import factory_artifact_acceptance as acceptance


class FinalAcceptanceTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()
        self.repo = self.root / 'source'
        self.repo.mkdir()
        self.git('init', '-q')
        self.git('config', 'user.name', 'Fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        self.git('config', 'commit.gpgsign', 'false')
        (self.repo / 'main.py').write_bytes(b"print('actual-artifact')\n")
        self.git('add', 'main.py')
        self.git('commit', '-qm', 'fixture')
        self.checker = self.root / 'check.py'
        self.checker.write_text("from pathlib import Path\nimport subprocess,sys\np=Path(sys.argv[1])\nr=subprocess.run([sys.executable,'-I','-B',str(p/'main.py')],capture_output=True,text=True)\nassert r.returncode==0 and r.stdout=='actual-artifact\\n'\nprint('runtime verified')\n", encoding='utf-8')
        self.config = self.root / 'checks.json'

    def git(self, *args):
        return subprocess.check_output(['git', '--no-replace-objects', '-C', str(self.repo), *args], stderr=subprocess.PIPE).decode().strip()

    def freeze(self, code=None):
        if code is not None:
            self.checker.write_text(code, encoding='utf-8')
        data = {'schema_version': 1, 'allow_eol': [], 'checks': [
            {'id': 'runtime', 'argv': [sys.executable, '-I', '-B', str(self.checker), '{artifact}'],
             'pins': [file_pin(sys.executable), file_pin(self.checker)], 'timeout_secs': 30}]}
        self.config.write_bytes(canonical(data))
        return file_pin(self.config)['sha256']

    def invoke(self, digest=None, name='delivery', consent=True):
        return acceptance.run(self.config, digest or self.freeze(), self.root / name,
                              allow_trusted_local=consent, source=self.repo)

    def test_real_export_and_independent_runtime_then_readonly_verification(self):
        report = self.invoke()
        self.assertTrue(report['passed'])
        self.assertTrue(report['runtime_qualified'])
        self.assertEqual(report['commit'], self.git('rev-parse', 'HEAD'))
        self.assertEqual((Path(report['artifact']) / 'main.py').read_bytes(), (self.repo / 'main.py').read_bytes())
        before = {str(p): p.read_bytes() for p in (self.root / 'delivery').rglob('*') if p.is_file() and '.git' not in p.parts}
        self.assertTrue(acceptance.verify(self.root / 'delivery')['passed'])
        self.assertEqual(before, {str(p): p.read_bytes() for p in (self.root / 'delivery').rglob('*') if p.is_file() and '.git' not in p.parts})

    def test_runtime_failure_does_not_accept_correct_identity(self):
        digest = self.freeze("raise SystemExit(7)\n")
        report = self.invoke(digest)
        self.assertFalse(report['passed'])
        self.assertFalse(report['runtime_qualified'])
        self.assertEqual(report['checks'][0]['exit_code'], 7)

    def test_checker_mutation_rejected_after_successful_exit(self):
        digest = self.freeze("from pathlib import Path\nimport sys\n(Path(sys.argv[1])/'main.py').write_text('corrupt')\n")
        report = self.invoke(digest)
        self.assertFalse(report['passed'])
        self.assertFalse(report['runtime_qualified'])

    def test_hidden_tracked_source_corruption_never_passes(self):
        digest = self.freeze()
        self.git('update-index', '--assume-unchanged', 'main.py')
        (self.repo / 'main.py').write_bytes(b'corrupt\n')
        report = self.invoke(digest)
        self.assertFalse(report['passed'])

    def test_edited_checker_refused_before_output(self):
        digest = self.freeze()
        self.checker.write_text('raise SystemExit(0)\n')
        with self.assertRaises(ValueError):
            self.invoke(digest)
        self.assertFalse((self.root / 'delivery').exists())

    def test_no_consent_does_not_create_output(self):
        digest = self.freeze()
        with self.assertRaises(ValueError):
            self.invoke(digest, consent=False)
        self.assertFalse((self.root / 'delivery').exists())

    def test_existing_output_preserved_and_not_replayed(self):
        digest = self.freeze()
        self.invoke(digest)
        receipt = (self.root / 'delivery/result.json').read_bytes()
        with self.assertRaises((OSError, ValueError)):
            self.invoke(digest)
        self.assertEqual(receipt, (self.root / 'delivery/result.json').read_bytes())

    def test_changed_export_refused_on_readback(self):
        result = self.invoke()
        (Path(result['artifact']) / 'main.py').write_bytes(b'corrupt\n')
        with self.assertRaises(ValueError):
            acceptance.verify(self.root / 'delivery')

    def test_missing_process_evidence_refused_on_readback(self):
        self.invoke()
        (self.root / 'delivery/check-00/process.json').unlink()
        with self.assertRaises((OSError, ValueError)):
            acceptance.verify(self.root / 'delivery')

    def test_invalid_config_fields_refused_before_export(self):
        self.freeze()
        value = json.loads(self.config.read_bytes())
        value['checks'][0]['timeout_secs'] = True
        self.config.write_bytes(canonical(value))
        with self.assertRaises(ValueError):
            self.invoke(file_pin(self.config)['sha256'])
        self.assertFalse((self.root / 'delivery').exists())


if __name__ == '__main__':
    unittest.main()
