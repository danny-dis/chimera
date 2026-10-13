"""Acceptance harness options must reach the real worker boundary."""
import ast
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock


SCRIPTS = Path(__file__).resolve().parents[2] / 'scripts'
sys.path.insert(0, str(SCRIPTS))
import verify_model_run as harness


class ModelAcceptanceCliTests(unittest.TestCase):
    def test_native_program_can_be_selected(self):
        script = Path(__file__).resolve().parents[2] / 'scripts/verify_model_run.py'
        result = subprocess.run([sys.executable, str(script), '--help'],
                                capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('--program', result.stdout)

    def test_native_program_reaches_factory_as_a_literal_argument(self):
        real_run = subprocess.run
        commands = []
        def observe(command, *args, **kwargs):
            if Path(command[0]).name == 'fixture-cli.exe':
                commands.append(command)
                raise RuntimeError('factory boundary reached')
            return real_run(command, *args, **kwargs)

        with tempfile.TemporaryDirectory() as temporary:
            output = str(Path(temporary) / 'acceptance')
            program = 'C:/Program Files/OpenCode/opencode.exe'
            argv = ['verify_model_run.py', '--cli', 'fixture-cli.exe',
                    '--output', output, '--program', program]
            with mock.patch.object(sys, 'argv', argv):
                with mock.patch.object(harness.subprocess, 'run', side_effect=observe):
                    with self.assertRaisesRegex(RuntimeError, 'factory boundary reached'):
                        harness.main()
            command = commands[0]
            index = command.index('--worker-arg=--program')
            self.assertEqual(command[index + 1], '--worker-arg=' + program)


class ModelAcceptanceReceiptTests(unittest.TestCase):
    def report(self):
        assignment = next(node for node in ast.parse(harness.HELDOUT).body
                          if isinstance(node, ast.Assign)
                          and any(isinstance(target, ast.Name) and target.id == 'cases'
                                  for target in node.targets))
        checks = [{'input': value, 'expected': expected, 'actual': expected, 'pass': True}
                  for value, expected in ast.literal_eval(assignment.value)]
        checks.extend({'input_type': name, 'pass': True}
                      for name in ['NoneType', 'int', 'list', 'bytes'])
        return dict(factory_exit=0, heldout_exit=0, primary_unchanged=True,
                    changed_files=['slug.py'], verification_inputs_unchanged=True,
                    candidate_committed=True, evidence_retained=True, run_pass=True,
                    heldout={'checks': checks, 'passed': len(checks), 'total': len(checks)})

    def test_complete_receipt_passes(self):
        self.assertTrue(harness.acceptance_pass(self.report()))

    def test_verifier_tampering_fails_even_with_passing_outputs(self):
        report = self.report()
        report['verification_inputs_unchanged'] = False
        self.assertFalse(harness.acceptance_pass(report))

    def test_missing_acceptance_evidence_fails(self):
        for field in ['candidate_committed', 'evidence_retained', 'run_pass', 'primary_unchanged']:
            with self.subTest(field=field):
                report = self.report()
                report[field] = False
                self.assertFalse(harness.acceptance_pass(report))

    def test_declared_counts_cannot_hide_failed_checks(self):
        report = self.report()
        report['heldout']['checks'].append({'pass': False})
        self.assertFalse(harness.acceptance_pass(report))

    def test_no_checks_is_not_acceptance(self):
        report = self.report()
        report['heldout'] = {'checks': [], 'passed': 0, 'total': 0}
        self.assertFalse(harness.acceptance_pass(report))

    def test_consistently_truncated_receipt_fails(self):
        report = self.report()
        report['heldout']['checks'] = report['heldout']['checks'][:1]
        report['heldout'].update(passed=1, total=1)
        self.assertFalse(harness.acceptance_pass(report))

    def test_duplicate_case_cannot_replace_missing_case(self):
        report = self.report()
        report['heldout']['checks'][1] = report['heldout']['checks'][0].copy()
        self.assertFalse(harness.acceptance_pass(report))

    def test_wrong_actual_cannot_claim_pass(self):
        report = self.report()
        report['heldout']['checks'][0]['actual'] = 'wrong'
        self.assertFalse(harness.acceptance_pass(report))

    def test_float_counts_are_not_integer_counts(self):
        report = self.report()
        report['heldout']['total'] = float(report['heldout']['total'])
        self.assertFalse(harness.acceptance_pass(report))


if __name__ == '__main__':
    unittest.main()
