"""Synthetic builder logs / authored local unit fixtures; never live-provider evidence."""
import copy
import hashlib
import importlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
try:
    q = importlib.import_module('ree_reconstruction_qualification')
except ModuleNotFoundError:
    q = None


class BuilderLogQualification(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.worktree = self.root / 'synthetic-worktree'
        self.worktree.mkdir()
        self.job = '12345678-1234-4234-8234-123456789abc'
        self.log = self.root / (self.job + '.jsonl')
        self.events = [
            {'kind': 'run_created', 'job_id': self.job, 'spec_summary': 'synthetic'},
            {'kind': 'worktree_created', 'path': str(self.worktree), 'base_branch': 'synthetic'},
            {'kind': 'worker_spawned', 'attempt': 1, 'task_id': self.job, 'runtime': 'custom:synthetic'},
            {'kind': 'worker_finished', 'attempt': 1, 'exit_code': 0},
            {'kind': 'diff_captured', 'bytes': 10, 'files_changed': 1},
            {'kind': 'tests_started', 'command': 'synthetic, not executed'},
            {'kind': 'tests_finished', 'verdict': 'pass', 'output_tail': 'synthetic'},
            {'kind': 'run_finished', 'verdict': 'pass', 'pr_url': None},
        ]

    def qualify(self, events=None, **kwargs):
        self.assertIsNotNone(q, 'qualification helper is missing')
        self.log.write_bytes(b''.join(json.dumps(e).encode() + b'\n' for e in (self.events if events is None else events)))
        return q.qualify_builder_log(self.log, expected_job_id=self.job,
                                     expected_worktree=self.worktree, **kwargs)

    def test_completed_synthetic_log_returns_exact_binding(self):
        result = self.qualify()
        self.assertEqual(result['log_sha256'], hashlib.sha256(self.log.read_bytes()).hexdigest())
        self.assertEqual(result['job_id'], self.job)
        self.assertEqual(result['worktree'], str(self.worktree.resolve()))
        self.assertEqual(result['terminal_verdict'], 'pass')
        self.assertEqual(result['test_verdict'], 'pass')
        self.assertEqual(result['final_attempt'], 1)

    def test_rejects_incomplete_failed_duplicate_misbound_and_late_synthetic_events(self):
        mutations = []
        for index in range(len(self.events)):
            mutations.append((f'missing-{index}', self.events[:index] + self.events[index + 1:]))
            mutations.append((f'duplicate-{index}', self.events[:index] + [self.events[index]] + self.events[index:]))
        for index, field, value in [
            (0, 'job_id', 'not-a-uuid'), (0, 'job_id', '22345678-1234-4234-8234-123456789abc'),
            (1, 'path', str(self.root)), (3, 'attempt', 2), (3, 'attempt', True),
            (3, 'exit_code', 1), (3, 'exit_code', False), (4, 'files_changed', 0),
            (4, 'files_changed', True), (4, 'bytes', 0), (6, 'verdict', 'fail'),
            (6, 'verdict', 'pending'), (7, 'verdict', 'fail'), (7, 'verdict', 'PASS')]:
            changed = copy.deepcopy(self.events)
            changed[index][field] = value
            mutations.append((f'{index}-{field}-{value}', changed))
        mutations.extend([('late', self.events + [{'kind': 'worker_finished', 'attempt': 2, 'exit_code': 0}]),
                          ('unknown', self.events[:-1] + [{'kind': 'surprise'}] + self.events[-1:]),
                          ('reordered', self.events[:3] + [self.events[4], self.events[3]] + self.events[5:]),
                          ('inspection', [{'kind': 'investigation_finished', 'state': 'complete'}])])
        for name, events in mutations:
            with self.subTest(name=name), self.assertRaises(RuntimeError):
                self.qualify(events)

    def test_malformed_and_oversize_synthetic_logs_fail_closed(self):
        self.qualify()
        for raw in [b'', b'{}\n', b'null\n', b'\xff', b'{invalid', b'{}\n\n',
                    b'{"kind":"run_created","kind":"run_finished"}\n']:
            self.log.write_bytes(raw)
            with self.subTest(raw=raw), self.assertRaises(RuntimeError):
                q.qualify_builder_log(self.log, expected_job_id=self.job, expected_worktree=self.worktree)
        with self.assertRaises(RuntimeError):
            self.qualify(max_bytes=10)
        self.log.unlink()
        with self.assertRaises(RuntimeError):
            q.qualify_builder_log(self.log, expected_job_id=self.job, expected_worktree=self.worktree)


class BoundedSumQualification(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.node = shutil.which('node')
        self.assertIsNotNone(self.node, 'supplied local Node required for authored fixture unit checks')
        self.original = ROOT / 'examples/ree/reconstruction/original.cjs'
        self.candidate = ROOT / 'examples/ree/reconstruction/equivalent.cjs'

    def test_authored_boundaries_bind_real_programs_and_selected_rejection_semantics(self):
        self.assertTrue(hasattr(q, 'qualify_bounded_sum'), 'boundary helper missing')
        report = q.qualify_bounded_sum(self.node, self.original, self.candidate,
                                      self.root / 'results', trusted_local=True, timeout=5)
        self.assertEqual(report['status'], 'passed')
        self.assertFalse(report['general_equivalence'])
        cases = {case['id']: case for case in report['cases']}
        self.assertEqual(set(cases), {'empty', 'sixteen', 'endpoints', 'signed', 'seventeen',
                         'too-high', 'too-low', 'fraction', 'nonarray', 'missing-values',
                         'null-values', 'malformed-json', 'null-request'})
        self.assertEqual(cases['sixteen']['expected_value'], 16000)
        self.assertEqual(cases['seventeen']['expected_exit'], 2)
        self.assertEqual(cases['null-request']['expected_exit'], 1)
        for row in report['outcomes']:
            self.assertTrue(row['matches'])
            self.assertTrue(Path(row['stderr_path']).is_file())
            if row['case_id'] in ['malformed-json', 'null-request']:
                self.assertTrue(Path(row['stderr_path']).read_bytes())
        self.assertEqual(report['programs']['original']['sha256'], hashlib.sha256(self.original.read_bytes()).hexdigest())
        self.assertEqual(report['programs_before'], report['programs_after'])

    def test_authored_mutants_fail_and_keep_actual_outputs(self):
        self.assertTrue(hasattr(q, 'qualify_bounded_sum'), 'boundary helper missing')
        code = self.candidate.read_text()
        mutants = [code.replace('<= 16', '<= 17'), code.replace('<= 1000', '<= 1001'),
                   code.replace('>= -1000', '>= -1001'), code.replace('Number.isInteger(item)', 'true'),
                   code.replace('accumulator + item', 'accumulator - item')]
        for index, code in enumerate(mutants):
            with self.subTest(index=index):
                candidate = self.root / f'mutant-{index}.cjs'
                candidate.write_text(code)
                report = q.qualify_bounded_sum(self.node, self.original, candidate,
                          self.root / f'out-{index}', trusted_local=True, timeout=5)
                self.assertEqual(report['status'], 'failed')
                self.assertTrue(any(not row['matches'] for row in report['outcomes']))
                self.assertTrue((self.root / f'out-{index}/boundary.json').is_file())

    def test_requires_explicit_trust_fresh_output_and_bounded_timeout(self):
        self.assertTrue(hasattr(q, 'qualify_bounded_sum'), 'boundary helper missing')
        for options in [{'trusted_local': False}, {'trusted_local': True, 'timeout': 0},
                        {'trusted_local': True, 'timeout': 601}]:
            out = self.root / 'must-not-exist'
            with self.assertRaises(RuntimeError):
                q.qualify_bounded_sum(self.node, self.original, self.candidate, out, **options)
            self.assertFalse(out.exists())
        with self.assertRaises(RuntimeError):
            q.qualify_bounded_sum(self.node, self.original, self.candidate, self.root, trusted_local=True)


def test_boundary_runner_uses_minimal_environment_and_heap(tmp_path):
    from unittest import mock
    import os
    node, original, candidate = [tmp_path / name for name in ('node', 'original.cjs', 'candidate.cjs')]
    for path in (node, original, candidate):
        path.write_bytes(b'authored-unit-fixture-not-executed')
    cases = {case['request']: case for case in q.bounded_sum_cases()}
    def fake_capture(command, stdout, stderr, **kwargs):
        expected_env = {'SystemRoot': os.environ['SystemRoot']} if 'SystemRoot' in os.environ else {}
        assert kwargs.get('env') == expected_env, 'inherited or missing minimal Node environment'
        assert command[1:3] == ['--max-old-space-size=128', '--']
        case = cases[command[-1]]
        out = json.dumps(case['expected_value']).encode() if case['expected_exit'] == 0 else b''
        Path(stdout).write_bytes(out)
        Path(stderr).write_bytes(b'synthetic rejection' if case['expected_exit'] else b'')
        return subprocess.CompletedProcess(command, case['expected_exit'], out, Path(stderr).read_bytes())
    with mock.patch.dict(os.environ, {'NODE_OPTIONS': '--require injected', 'PRIVATE_TOKEN': 'synthetic-not-a-secret'}), \
            mock.patch.object(q, 'capture_run', side_effect=fake_capture):
        report = q.qualify_bounded_sum(node, original, candidate, tmp_path / 'output', trusted_local=True)
    assert report['status'] == 'passed'
    assert 'PRIVATE_TOKEN' not in json.dumps(report) and 'NODE_OPTIONS' not in json.dumps(report)


def test_canonical_reconstruction_rejects_optimized_or_invalid_build_before_writes(tmp_path):
    script = ROOT / 'scripts/verify_ree_reconstruction.py'
    assert script.is_file(), 'canonical reconstruction qualifier missing'
    for options, expected in [(['-O'], b'optimized Python'), ([], b'build receipt')]:
        output = tmp_path / ('optimized' if options else 'invalid-build')
        result = subprocess.run([sys.executable, *options, '-B', str(script),
            '--build-receipt', str(tmp_path / 'missing.json'), '--node', str(tmp_path / 'node'),
            '--rea', str(tmp_path / 'rea'), '--output', str(output)], capture_output=True, timeout=30)
        assert result.returncode != 0 and expected in result.stderr
        assert not output.exists()


def test_builder_logs_reject_nonstandard_json_constants(tmp_path):
    import pytest
    worktree = tmp_path / 'worktree'
    worktree.mkdir()
    job = '12345678-1234-4234-8234-123456789abc'
    events = [
        {'kind': 'run_created', 'job_id': job},
        {'kind': 'worktree_created', 'path': str(worktree)},
        {'kind': 'worker_spawned', 'attempt': 1},
        {'kind': 'worker_finished', 'attempt': 1, 'exit_code': 0},
        {'kind': 'diff_captured', 'files_changed': 1, 'bytes': 10},
        {'kind': 'tests_started', 'command': 'synthetic-not-executed'},
        {'kind': 'tests_finished', 'verdict': 'pass'},
        {'kind': 'run_finished', 'verdict': 'pass'}]
    log = tmp_path / 'synthetic.jsonl'
    for value in (float('nan'), float('inf'), -float('inf')):
        events[5]['command'] = value
        # Deliberately produce non-JSON constants in an otherwise passing lifecycle.
        log.write_text(''.join(json.dumps(row) + '\n' for row in events))
        with pytest.raises(RuntimeError, match='nonstandard JSON constant'):
            q.qualify_builder_log(log, expected_job_id=job, expected_worktree=worktree)


if __name__ == '__main__':
    unittest.main()
