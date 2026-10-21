"""Synthetic refusal/independent-evidence guards, not live execution evidence."""
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))


class QualificationGuards(unittest.TestCase):
    def invoke(self, output, *flags, optimize=False):
        command = [sys.executable, *(['-O'] if optimize else []),
                   str(ROOT / 'scripts/verify_ree_runtime_handoff.py'),
                   '--node', sys.executable, '--build-receipt', str(output.parent / 'missing.json'),
                   '--output', str(output), *flags]
        return subprocess.run(command, capture_output=True)

    def test_optimized_refused_before_writes(self):
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / 'new'
            result = self.invoke(output, '--trusted-local-execution', '--allow-fixture-approval', optimize=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(b'optimized Python execution is unsupported', result.stderr)
            self.assertFalse(output.exists())

    def test_trust_refused_before_writes(self):
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / 'new'
            result = self.invoke(output, '--allow-fixture-approval')
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(b'explicit trusted-local execution approval required', result.stderr)
            self.assertFalse(output.exists())

    def test_fixture_approval_refused_before_writes(self):
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / 'new'
            result = self.invoke(output, '--trusted-local-execution')
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(b'explicit synthetic fixture approval permission required', result.stderr)
            self.assertFalse(output.exists())

    def test_nonignored_output_refused_before_writes(self):
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / 'new'
            result = self.invoke(output, '--trusted-local-execution', '--allow-fixture-approval')
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(b'qualification output must be below .agent-work/ree', result.stderr)
            self.assertFalse(output.exists())

    def test_handoff_binding_must_match_requested_contract_before_capture_reads(self):
        import verify_ree_runtime_handoff as qualifier
        receipt = {'state': 'passed', 'integrity_verified': True, 'general_equivalence': False,
                   'observer_sha256': 'a' * 64, 'handoff_binding': {'approval_sha256': 'wrong'}}
        raw = qualifier.canonical(receipt).encode('utf-8')
        with patch.object(qualifier, 'read_bounded', return_value=raw):
            with self.assertRaisesRegex(RuntimeError, 'handoff.*binding'):
                qualifier.reconcile_comparison(Path('unused'), receipt,
                    {'approval_sha256': 'b' * 64, 'cases': []}, Path('unused-target'),
                    Path('unused-node'), 'a' * 64, 'passed')

    def test_final_reconciliation_rederives_protected_evidence(self):
        import verify_ree_runtime_handoff as qualifier
        with patch.object(qualifier, 'derive_proposals', side_effect=RuntimeError('late protected corruption')) as derive:
            with self.assertRaisesRegex(RuntimeError, 'late protected corruption'):
                qualifier.reconcile_original(Path('unused'), 'a' * 64, {})
            derive.assert_called_once()


if __name__ == '__main__':
    unittest.main()
