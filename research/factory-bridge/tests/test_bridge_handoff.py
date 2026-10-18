"""Trusted-local handoff boundary tests; native qualification is separate."""
import importlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))


def git(repo, *args):
    result = subprocess.run(['git', '-C', str(repo), *args], capture_output=True,
                            check=True, timeout=30)
    return result.stdout.decode('utf-8').strip()


class HandoffTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR'))
        self.addCleanup(self.temp.cleanup)
        self.base = Path(self.temp.name).resolve()
        self.root = self.base / 'bridge'
        self.root.mkdir()
        (self.root / 'store').mkdir()
        self.repo = self.base / 'repo'
        self.repo.mkdir()
        git(self.repo, 'init', '-q')
        git(self.repo, 'config', 'user.name', 'test')
        git(self.repo, 'config', 'user.email', 'test@example.invalid')
        git(self.repo, 'config', 'commit.gpgsign', 'false')
        (self.repo / 'source.txt').write_text('base\n')
        git(self.repo, 'add', 'source.txt')
        git(self.repo, 'commit', '-qm', 'base')
        self.collection = self.base / 'collection'
        self.collection.mkdir()
        self.binding = {'finding': {'report_status': 'completed',
                        'finding': {'decision': 'defer', 'adoption_eligible': False},
                        'selected_candidate': None, 'production_adoption_allowed': False}}
        (self.collection / 'finding.json').write_text(json.dumps(self.binding))
        (self.collection / 'report.json').write_text('{}')
        self.spec = self.base / 'spec.md'
        self.spec.write_text('# Spec: Engineering exercise\n## Goal\nWrite result.txt.\n'
                             '## Acceptance Criteria\n- [ ] result.txt exists\n')
        self.checks = Path(str(self.spec) + '.checks.json')
        self.checks.write_text(json.dumps({'schema_version': 1, 'policy_id': 'test', 'checks': [
            {'criterion_id': 'criterion-1', 'criterion_text': 'result.txt exists',
             'evaluator_id': 'shell', 'command': '[ -f result.txt ]'}]}))
        self.worker = self.base / 'worker.py'
        self.worker.write_text('# operator worker\n')
        self.output = self.base / 'approval.json'

    def module(self):
        try:
            return importlib.import_module('bridge_handoff')
        except ImportError as error:
            self.fail('Handoff API not implemented: ' + str(error))

    def template(self, **overrides):
        h = self.module()
        from bridge_common import file_pin
        values = dict(root=self.root, collection=self.collection, spec=self.spec,
                      factory_pin=file_pin(sys.executable), repo=self.repo,
                      worker_pin=file_pin(sys.executable), worker_args=[str(self.worker)],
                      test_command='[ -f result.txt ]', worker_files=[self.worker],
                      allowed_paths=['result.txt'], output=self.output)
        values.update(overrides)
        with patch.object(h, 'verify_collected_finding', return_value=self.binding):
            return h.handoff_template(**values)

    def test_template_is_explicitly_unapproved_and_pins_inputs(self):
        value = self.template()
        self.assertIs(value['approved'], False)
        self.assertIsNone(value['operator'])
        self.assertIs(value['disclosure_approved'], False)
        self.assertEqual(value['purpose'], 'engineering_exercise')
        self.assertIs(value['operator_authored_task'], False)
        self.assertIs(value['engineering_exercise_acknowledged'], False)
        self.assertEqual(value['repo']['head'], git(self.repo, 'rev-parse', 'HEAD'))
        self.assertEqual(value['spec']['path'], str(self.spec))
        self.assertEqual(value['checks']['path'], str(self.checks))
        self.assertEqual(len(value['worker_files']), 1)
        self.assertEqual(json.loads(self.output.read_text()), value)
    def test_template_rejects_unsafe_or_private_paths(self):
        from bridge_common import BridgeError
        cases = [dict(allowed_paths=['../source.txt']), dict(allowed_paths=['.git/config']),
                 dict(allowed_paths=['.ghost/runs']), dict(allowed_paths=['a', 'a/b']),
                 dict(allowed_paths=['RESULT.txt', 'result.txt']),
                 dict(worker_args=[str(self.root / 'store' / 'private.json')]),
                 dict(worker_files=[self.collection / 'report.json']),
                 dict(spec=self.repo / 'source.txt'), dict(repo=self.root)]
        for index, change in enumerate(cases):
            with self.subTest(change=change):
                with self.assertRaises(BridgeError):
                    self.template(output=self.base / ('unsafe-%s.json' % index), **change)

    def test_template_rejects_dirty_repo(self):
        from bridge_common import BridgeError
        (self.repo / 'source.txt').write_text('changed')
        with self.assertRaises(BridgeError):
            self.template()
    def approve(self):
        from bridge_common import canonical, sha256
        approval = self.template()
        approval.update(approved=True, operator='test operator', disclosure_approved=True,
                        operator_authored_task=True, engineering_exercise_acknowledged=True)
        self.output.write_bytes(canonical(approval))
        return sha256(self.output.read_bytes())

    def execute(self, digest, consent=True):
        h = self.module()
        with patch.object(h, 'verify_collected_finding', return_value=self.binding):
            return h.execute_handoff(self.root, self.output, digest, consent)

    def test_execute_requires_invocation_consent_and_retains_failure(self):
        digest = self.approve()
        h = self.module()
        self.assertTrue(hasattr(h, 'execute_handoff'), 'execute_handoff missing')
        receipt = self.execute(digest, consent=False)
        self.assertIs(receipt['passed'], False)
        self.assertIn('consent', receipt['error'])
        self.assertEqual(json.loads(Path(receipt['receipt_path']).read_text()), receipt)
        self.assertFalse(list((self.root / 'dispatch').glob('*')))
    def factory_fixture(self, command, output, timeout):
        from bridge_common import new_bytes
        repo = Path(command[command.index('--repo') + 1])
        job = '12345678-1234-4234-8234-123456789abc'
        worktree = repo.parent / ('ghost-run-' + job)
        head = git(repo, 'rev-parse', 'HEAD')
        git(repo, 'worktree', 'add', '-b', 'ghost/' + job, str(worktree), head)
        (worktree / 'result.txt').write_text('engineering exercise\n')
        git(worktree, 'add', 'result.txt')
        git(worktree, 'commit', '-qm', 'engineering candidate')
        runs = repo / '.ghost' / 'runs'
        runs.mkdir(parents=True)
        log = runs / (job + '.jsonl')
        events = [dict(kind='run_created', job_id=job, spec_summary='Engineering exercise'),
                  dict(kind='worktree_created', path=str(worktree), base_branch=head),
                  dict(kind='worker_spawned', task_id='aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee',
                       runtime='custom:research-handoff', attempt=1),
                  dict(kind='worker_finished', attempt=1, exit_code=0),
                  dict(kind='diff_captured', bytes=20, files_changed=1),
                  dict(kind='tests_started', command='[ -f result.txt ]'),
                  dict(kind='tests_finished', verdict='pass', output_tail='ok'),
                  dict(kind='run_finished', verdict='pass', pr_url=None)]
        log.write_text(''.join(json.dumps(e) + '\n' for e in events))
        spec = dict(description='Engineering exercise\n\nWrite result.txt.', target_language=None,
                    target_platform=None, constraints=[], acceptance_criteria=['result.txt exists'],
                    references=[])
        contract = dict(schema_version=1, spec=spec, base_commit=head, policy_id='test',
                        criteria=[dict(id='criterion-1', text='result.txt exists')])
        log.with_suffix('.contract.json').write_text(json.dumps(contract))
        output_ref = log.with_suffix('.attempt-1.criterion-1.output.txt')
        output_ref.write_text('[stdout]\npassed\n[stderr]\n')
        evidence = dict(schema_version=1, contract=contract,
                        candidate_tree=git(worktree, 'rev-parse', 'HEAD^{tree}'),
                        results=[dict(criterion_id='criterion-1', status='passed',
                                      evaluator_id='shell', evidence_refs=[str(output_ref)])])
        acceptance = dict(status='passed', reason='checks passed', evidence=evidence,
                          checks=[dict(criterion_id='criterion-1', command='[ -f result.txt ]',
                                       exit_code=0, output_ref=str(output_ref))], attempt=1)
        for suffix in ('.acceptance.json', '.attempt-1.acceptance.json'):
            log.with_suffix(suffix).write_text(json.dumps(acceptance))
        log.with_suffix('.evidence.md').write_text('Retained local engineering candidate')
        output.mkdir()
        new_bytes(output / 'stdout.bin', b'')
        new_bytes(output / 'stderr.bin', b'Verdict: pass\n')
        self.log, self.worktree, self.events = log, worktree, events
        return dict(exit_code=0, stdout=b'', stderr=b'Verdict: pass\n',
                    unknown_effect=False, timed_out=False)

    def test_execute_binds_retained_local_candidate_and_is_one_use(self):
        digest = self.approve()
        h = self.module()
        self.assertTrue(hasattr(h, 'capture'), 'Factory capture missing')
        with patch.object(h, 'capture', side_effect=self.factory_fixture) as spawn:
            receipt = self.execute(digest)
            self.assertTrue(receipt['passed'], receipt)
            self.assertEqual(receipt['candidate']['worktree'], str(self.worktree))
            self.assertEqual(receipt['candidate']['commit'], git(self.worktree, 'rev-parse', 'HEAD'))
            self.assertEqual(receipt['runlog']['path'], str(self.log))
            self.assertIn('--allow-trusted-local', spawn.call_args.args[0])
            self.assertIn('--worker-arg=' + str(self.worker), spawn.call_args.args[0])
            second = self.execute(digest)
            self.assertFalse(second['passed'])
            self.assertEqual(spawn.call_count, 1)
        self.assertEqual(json.loads(Path(receipt['receipt_path']).read_text()), receipt)
    def test_zero_exit_without_new_runlog_is_failure_and_not_replayed(self):
        from bridge_common import new_bytes
        digest = self.approve()
        h = self.module()
        def fake_zero(command, output, timeout):
            self.assertTrue(list((self.root / 'dispatch').glob('handoff-*.json')))
            output.mkdir()
            new_bytes(output / 'stdout.bin', b'Verdict: pass')
            new_bytes(output / 'stderr.bin', b'')
            return dict(exit_code=0, unknown_effect=False, timed_out=False, stdout=b'pass', stderr=b'')
        with patch.object(h, 'capture', side_effect=fake_zero) as spawn:
            receipt = self.execute(digest)
            self.assertFalse(receipt['passed'])
            self.assertTrue(receipt['unknown_effect'])
            self.assertTrue(Path(receipt['receipt_path']).is_file())
            self.assertFalse(self.execute(digest)['passed'])
            self.assertEqual(spawn.call_count, 1)

    def test_approval_schema_and_all_consent_fields_fail_closed(self):
        from bridge_common import canonical, sha256
        digest = self.approve()
        original = json.loads(self.output.read_text())
        mutations = [('approved', 1), ('operator', '  '), ('disclosure_approved', False),
                     ('operator_authored_task', False), ('engineering_exercise_acknowledged', False),
                     ('purpose', 'adoption'), ('production_adoption_allowed', True),
                     ('schema_version', True), ('worker_timeout_secs', True), ('extra', 'claim')]
        h = self.module()
        with patch.object(h, 'capture') as spawn:
            for key, value in mutations:
                with self.subTest(key=key):
                    approval = dict(original, **{key: value})
                    self.output.write_bytes(canonical(approval))
                    receipt = self.execute(sha256(self.output.read_bytes()))
                    self.assertFalse(receipt['passed'])
                    self.assertTrue(Path(receipt['receipt_path']).is_file())
            self.assertEqual(spawn.call_count, 0)
        self.output.write_bytes(canonical(original) + b' ')
        self.assertIn('approval bytes', self.execute(digest)['error'])

    def test_spec_checks_worker_collection_and_repo_drift_block_spawn(self):
        digest = self.approve()
        h = self.module()
        paths = [self.spec, self.checks, self.worker, self.collection / 'finding.json',
                 self.collection / 'report.json', self.repo / 'source.txt']
        with patch.object(h, 'capture') as spawn:
            for path in paths:
                with self.subTest(path=path.name):
                    raw = path.read_bytes()
                    path.write_bytes(raw + b' ')
                    receipt = self.execute(digest)
                    self.assertFalse(receipt['passed'])
                    path.write_bytes(raw)
            self.assertEqual(spawn.call_count, 0)

    def test_parser_rejects_malformed_duplicate_mismatched_and_failed_events(self):
        from bridge_common import BridgeError
        from bridge_factory_receipt import verify_factory_receipt
        approval = self.template()
        command = ['fake', '--repo', str(self.repo)]
        self.factory_fixture(command, self.base / 'fixture-output', 30)
        original = self.log.read_bytes()
        changes = [('job', 0, 'job_id', 'aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee'),
                   ('worktree', 1, 'path', str(self.repo)), ('base', 1, 'base_branch', '0' * 40),
                   ('worker', 3, 'exit_code', 1), ('worker-bool', 3, 'exit_code', False),
                   ('test', 6, 'verdict', 'fail'), ('command', 5, 'command', 'true'),
                   ('final', 7, 'verdict', 'fail'), ('published', 7, 'pr_url', 'https://example.invalid')]
        for name, index, key, value in changes:
            with self.subTest(name=name):
                events = json.loads(json.dumps(self.events))
                events[index][key] = value
                self.log.write_text(''.join(json.dumps(e) + '\n' for e in events))
                with self.assertRaises(BridgeError):
                    verify_factory_receipt(approval, {})
        for raw in [original + original.splitlines()[-1] + b'\n', b'not-json\n',
                    original.replace(b'"kind": "run_created"', b'"kind":"run_created","kind":"run_created"'),
                    original.rstrip(b'\n')]:
            with self.subTest(raw=raw[:30]):
                self.log.write_bytes(raw)
                with self.assertRaises(BridgeError):
                    verify_factory_receipt(approval, {})

    def test_parser_rejects_acceptance_contract_result_and_candidate_tampering(self):
        from bridge_common import BridgeError
        from bridge_factory_receipt import verify_factory_receipt
        approval = self.template()
        self.factory_fixture(['fake', '--repo', str(self.repo)], self.base / 'fixture-output', 30)
        final_path = self.log.with_suffix('.acceptance.json')
        raw = final_path.read_bytes()
        cases = [('tree', lambda a: a['evidence'].update(candidate_tree='0' * 40)),
                 ('evaluator', lambda a: a['evidence']['results'][0].update(evaluator_id='invented')),
                 ('ids', lambda a: a['evidence']['results'][0].update(criterion_id='other')),
                 ('failed', lambda a: a.update(status='failed')),
                 ('output', lambda a: a['checks'][0].update(output_ref=str(self.spec))),
                 ('contract', lambda a: a['evidence']['contract'].update(policy_id='wrong'))]
        for name, mutate in cases:
            with self.subTest(name=name):
                value = json.loads(raw)
                mutate(value)
                final_path.write_text(json.dumps(value))
                with self.assertRaises(BridgeError):
                    verify_factory_receipt(approval, {})
        final_path.write_bytes(raw)
        output = self.log.with_suffix('.attempt-1.criterion-1.output.txt')
        output.unlink()
        with self.assertRaises(BridgeError):
            verify_factory_receipt(approval, {})
        output.write_text('restored')
        (self.worktree / 'result.txt').write_text('drift')
        with self.assertRaises(BridgeError):
            verify_factory_receipt(approval, {})

    def test_parser_rejects_out_of_scope_committed_candidate(self):
        from bridge_common import BridgeError
        from bridge_factory_receipt import verify_factory_receipt
        approval = self.template()
        approval['allowed_paths'] = ['unrelated.txt']
        self.factory_fixture(['fake', '--repo', str(self.repo)], self.base / 'fixture-output', 30)
        with self.assertRaises(BridgeError):
            verify_factory_receipt(approval, {})

    def test_unknown_native_or_failed_report_is_never_dispatched(self):
        from bridge_common import BridgeError
        digest = self.approve()
        h = self.module()
        with patch.object(h, 'capture') as spawn:
            self.binding['finding']['report_status'] = 'failed'
            self.assertFalse(self.execute(digest)['passed'])
            with patch.object(h, 'verify_collected_finding', side_effect=BridgeError('raw artifact tampered')):
                receipt = h.execute_handoff(self.root, self.output, digest, True)
                self.assertFalse(receipt['passed'])
                self.assertIn('raw artifact tampered', receipt['error'])
            self.assertEqual(spawn.call_count, 0)

    def test_final_recheck_rejects_spec_mutation_after_factory_pass(self):
        digest = self.approve()
        h = self.module()
        def tamper(command, output, timeout):
            result = self.factory_fixture(command, output, timeout)
            self.spec.write_text('tampered')
            return result
        with patch.object(h, 'capture', side_effect=tamper):
            self.assertFalse(self.execute(digest)['passed'])
    def test_final_verifier_cannot_hide_late_worker_file_drift(self):
        digest = self.approve()
        h = self.module()
        verifier = h.verify_factory_receipt
        calls = []
        def late_drift(*args):
            value = verifier(*args)
            calls.append(1)
            if len(calls) == 2:
                self.worker.write_text('# changed after final verification\n')
            return value
        with patch.object(h, 'capture', side_effect=self.factory_fixture), \
             patch.object(h, 'verify_factory_receipt', side_effect=late_drift):
            self.assertFalse(self.execute(digest)['passed'])

    def test_invalid_event_types_retain_failure_receipt(self):
        digest = self.approve()
        h = self.module()
        def malformed(command, output, timeout):
            result = self.factory_fixture(command, output, timeout)
            self.events[2]['task_id'] = 7
            self.log.write_text(''.join(json.dumps(e) + '\n' for e in self.events))
            return result
        with patch.object(h, 'capture', side_effect=malformed):
            receipt = self.execute(digest)
            self.assertFalse(receipt['passed'])
            self.assertTrue(Path(receipt['receipt_path']).is_file())

    def test_template_rejects_check_or_approval_paths_within_target_or_store(self):
        from bridge_common import BridgeError
        for output in (self.repo / 'approval.json', self.root / 'store' / 'approval.json'):
            with self.subTest(output=output), self.assertRaises(BridgeError):
                self.template(output=output)
    @unittest.skipUnless(os.name == 'nt', 'Factory canonicalize uses extended paths on Windows')
    def test_factory_extended_output_reference_is_exactly_bound_not_traversed(self):
        from bridge_factory_receipt import verify_factory_receipt
        approval = self.template()
        self.factory_fixture(['fake', '--repo', str(self.repo)], self.base / 'fixture-output', 30)
        for suffix in ('.acceptance.json', '.attempt-1.acceptance.json'):
            path = self.log.with_suffix(suffix)
            value = json.loads(path.read_text())
            ref = '\\\\?\\' + value['checks'][0]['output_ref']
            value['checks'][0]['output_ref'] = ref
            value['evidence']['results'][0]['evidence_refs'] = [ref]
            path.write_text(json.dumps(value))
        receipt = verify_factory_receipt(approval, {})
        self.assertEqual(receipt['candidate']['worktree'], str(self.worktree))
    def test_original_tracked_source_cannot_hide_behind_index_flags(self):
        digest = self.approve()
        h = self.module()
        def hidden_drift(command, output, timeout):
            value = self.factory_fixture(command, output, timeout)
            git(self.repo, 'update-index', '--assume-unchanged', 'source.txt')
            (self.repo / 'source.txt').write_text('hidden changed source\n')
            return value
        with patch.object(h, 'capture', side_effect=hidden_drift):
            self.assertFalse(self.execute(digest)['passed'])
    def test_capture_exception_retains_unknown_receipt_and_consumes_approval(self):
        digest = self.approve()
        h = self.module()
        with patch.object(h, 'capture', side_effect=RuntimeError('injected capture crash')) as spawn:
            receipt = self.execute(digest)
            self.assertFalse(receipt['passed'])
            self.assertTrue(receipt['unknown_effect'])
            self.assertIn('injected capture crash', receipt['error'])
            self.assertTrue(Path(receipt['receipt_path']).is_file())
            self.assertFalse(self.execute(digest)['passed'])
            self.assertEqual(spawn.call_count, 1)


if __name__ == '__main__':
    unittest.main()
