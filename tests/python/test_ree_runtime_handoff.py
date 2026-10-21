"""Runtime approval/handoff guards; synthetic records are not live execution proof."""
import copy
import hashlib
import importlib
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
import test_ree_behavior_proposals as fixtures
from test_ree_behavior_proposals import encoded, hashed


class RuntimeHandoffTests(unittest.TestCase):
    retain = fixtures.BehaviorProposalTests.retain

    def setUp(self):
        fixtures.BehaviorProposalTests.setUp(self)
        self.pin = self.retain()
        self.approval = self.root / 'approval.json'
        self.source = self.root / 'source'
        self.source.mkdir()
        (self.source / 'main.cjs').write_text('// synthetic source\n', encoding='utf-8')
        self.node = self.root / 'node.exe'
        self.node.write_bytes(b'synthetic node identity; never executed')
        self.manifest_path = self.root / 'public.json'
        self.manifest_path.write_bytes(encoded(self.manifest))

    def bridge(self):
        return importlib.import_module('ree_runtime_handoff')

    def authorize(self, external=False):
        module = self.bridge()
        draft = module.approval_template(self.evidence, self.pin)
        draft['approved_by'] = 'explicit-synthetic-test-operator'
        draft['selected_proposal_ids'] = ['observed-overlap']
        draft['external_model_disclosure'] = external
        raw = encoded(draft)
        self.approval.write_bytes(raw)
        return hashed(raw)

    def args(self, **changes):
        result = dict(observations=self.evidence, receipt_sha256=self.pin,
                      approval=self.approval, approval_sha256=self.authorize(),
                      source_root=self.source, node=self.node, probes=self.manifest_path,
                      output=self.root / 'handoff', operator_approved=True)
        result.update(changes)
        return result

    def valid_identity(self):
        module = importlib.import_module('verify_ree_reconstruction')
        self.receipt['source_sha256'] = module.source_digest(self.source)
        self.receipt['node_sha256'] = hashed(self.node.read_bytes())
        self.pin = self.retain()

    def test_template_does_not_approve_or_select_observations(self):
        draft = self.bridge().approval_template(self.evidence, self.pin)
        self.assertEqual(draft['approved_by'], '')
        self.assertEqual(draft['selected_proposal_ids'], [])
        self.assertIs(draft['external_model_disclosure'], False)
        self.assertEqual(draft['receipt_sha256'], self.pin)
        self.assertEqual(len(draft['proposals_sha256']), 64)

    def test_missing_explicit_approval_rejected_before_write(self):
        kwargs = self.args(operator_approved=False)
        with self.assertRaisesRegex(RuntimeError, 'approval'):
            self.bridge().export_handoff(**kwargs)
        self.assertFalse(kwargs['output'].exists())

    def test_declared_source_and_node_must_match_current_inputs(self):
        kwargs = self.args()
        with self.assertRaises(RuntimeError):
            self.bridge().export_handoff(**kwargs)
        self.assertFalse(kwargs['output'].exists())

    def test_export_keeps_runtime_authority_and_exact_input_scope(self):
        self.valid_identity()
        kwargs = self.args()
        result = self.bridge().export_handoff(**kwargs)
        manifest = json.loads(Path(result['manifest_path']).read_bytes())
        spec = Path(result['spec_path']).read_text(encoding='utf-8')
        self.assertEqual(manifest['schema'], 'ghost-ree-runtime-handoff-v1')
        self.assertEqual(manifest['state'], 'ready')
        self.assertIs(manifest['builder_executed'], False)
        self.assertIs(manifest['general_equivalence'], False)
        self.assertIn('recorded-input-only', spec)
        self.assertIn('base64', spec)
        self.assertNotIn('normalized_result', spec)
        self.assertNotIn(str(self.source), spec)
        self.assertNotIn(str(self.approval), spec)
        self.assertNotIn('synthetic source', spec)
        self.assertEqual(self.bridge().verify_handoff(**kwargs), result)

    def test_external_disclosure_requires_document_and_invocation_permission(self):
        self.valid_identity()
        kwargs = self.args(for_external_model=True, allow_external_model=True)
        with self.assertRaisesRegex(RuntimeError, 'disclosure'):
            self.bridge().export_handoff(**kwargs)
        self.assertFalse(kwargs['output'].exists())
        kwargs['approval_sha256'] = self.authorize(external=True)
        kwargs['allow_external_model'] = False
        with self.assertRaisesRegex(RuntimeError, 'disclosure'):
            self.bridge().export_handoff(**kwargs)
        kwargs['allow_external_model'] = True
        self.bridge().export_handoff(**kwargs)

    def test_approval_mutations_rejected_before_write(self):
        self.valid_identity()
        mutations = [lambda d: d.update(approved_by=''),
                     lambda d: d.update(selected_proposal_ids=[]),
                     lambda d: d.update(selected_proposal_ids=['unknown']),
                     lambda d: d.update(selected_proposal_ids=['observed-overlap'] * 2),
                     lambda d: d.update(proposals_sha256='0' * 64),
                     lambda d: d.update(receipt_sha256='0' * 64),
                     lambda d: d.update(external_model_disclosure=1),
                     lambda d: d.update(operator_approved=True)]
        for index, mutate in enumerate(mutations):
            with self.subTest(index=index):
                kwargs = self.args(output=self.root / f'rejected-{index}')
                document = json.loads(self.approval.read_bytes())
                mutate(document)
                raw = encoded(document)
                self.approval.write_bytes(raw)
                kwargs['approval_sha256'] = hashed(raw)
                with self.assertRaises(RuntimeError):
                    self.bridge().export_handoff(**kwargs)
                self.assertFalse(kwargs['output'].exists())

    def test_changed_capture_rejected_even_with_unchanged_approval(self):
        self.valid_identity()
        kwargs = self.args()
        (self.evidence / '0-0.stdout').write_bytes(b'corrupt')
        with self.assertRaises(RuntimeError):
            self.bridge().export_handoff(**kwargs)
        self.assertFalse(kwargs['output'].exists())

    def test_output_collision_and_overlap_rejected_without_mutation(self):
        self.valid_identity()
        kwargs = self.args(output=self.source / 'handoff')
        with self.assertRaises(RuntimeError):
            self.bridge().export_handoff(**kwargs)
        self.assertFalse(kwargs['output'].exists())
        existing = self.root / 'existing'
        existing.mkdir()
        (existing / 'keep').write_bytes(b'untouched')
        kwargs = self.args(output=existing)
        with self.assertRaises(RuntimeError):
            self.bridge().export_handoff(**kwargs)
        self.assertEqual((existing / 'keep').read_bytes(), b'untouched')

    def test_recheck_rejects_modified_spec_and_manifest(self):
        self.valid_identity()
        kwargs = self.args()
        result = self.bridge().export_handoff(**kwargs)
        path = Path(result['spec_path'])
        original = path.read_bytes()
        path.write_bytes(original + b'\nchanged')
        with self.assertRaises(RuntimeError):
            self.bridge().verify_handoff(**kwargs)
        path.write_bytes(original)
        manifest_path = Path(result['manifest_path'])
        document = json.loads(manifest_path.read_bytes())
        document['external_model_disclosure'] = True
        manifest_path.write_bytes(encoded(document))
        with self.assertRaises(RuntimeError):
            self.bridge().verify_handoff(**kwargs)

    def test_stale_approval_pin_and_empty_template_do_not_authorize_export(self):
        self.valid_identity()
        kwargs = self.args()
        self.approval.write_bytes(self.approval.read_bytes() + b' ')
        with self.assertRaisesRegex(RuntimeError, 'pin'):
            self.bridge().export_handoff(**kwargs)
        raw = encoded(self.bridge().approval_template(self.evidence, self.pin))
        self.approval.write_bytes(raw)
        kwargs['approval_sha256'] = hashed(raw)
        with self.assertRaisesRegex(RuntimeError, 'operator'):
            self.bridge().export_handoff(**kwargs)
        self.assertFalse(kwargs['output'].exists())

    def test_source_or_node_changes_after_approval_are_rejected(self):
        for target in ['source', 'node']:
            with self.subTest(target=target):
                self.valid_identity()
                kwargs = self.args()
                path = self.source / 'main.cjs' if target == 'source' else self.node
                original = path.read_bytes()
                path.write_bytes(original + b'changed')
                with self.assertRaises(RuntimeError):
                    self.bridge().export_handoff(**kwargs)
                self.assertFalse(kwargs['output'].exists())
                path.write_bytes(original)

    def add_observation(self, identifier, stdout=b'PRIVATE-UNSELECTED-ANSWER\n', stderr=b'', exit_code=0):
        index = len(self.receipt['probes'])
        probe = {'id': identifier, 'input': {'case': identifier}}
        self.manifest['probes'].append(probe)
        raw_manifest = encoded(self.manifest)
        (self.evidence / 'probe-manifest.json').write_bytes(raw_manifest)
        self.manifest_path.write_bytes(raw_manifest)
        self.receipt['probes_sha256'] = hashed(raw_manifest)
        runs = []
        for repeat in range(2):
            row = {'exit_code': exit_code}
            for stream, blob in [('stdout', stdout), ('stderr', stderr)]:
                name = f'{index}-{repeat}.{stream}'
                (self.evidence / name).write_bytes(blob)
                row[stream + '_file'] = name
                row[stream + '_sha256'] = hashed(blob)
            runs.append(row)
        self.receipt['probes'].append(dict(probe, runs=runs, stable=True))
        self.pin = self.retain()

    def test_selected_subset_never_exports_unselected_answers_or_inputs(self):
        self.add_observation('unselected-secret-marker')
        self.valid_identity()
        kwargs = self.args()
        result = self.bridge().export_handoff(**kwargs)
        spec = Path(result['spec_path']).read_bytes()
        self.assertNotIn(b'unselected-secret-marker', spec)
        self.assertNotIn(b'PRIVATE-UNSELECTED-ANSWER', spec)
        public = json.loads(Path(result['probes_path']).read_bytes())
        self.assertEqual(public['probes'], self.manifest['probes'][:1])

    def test_changing_observations_cannot_be_selected(self):
        run = self.receipt['probes'][0]['runs'][1]
        (self.evidence / run['stdout_file']).write_bytes(b'different')
        run['stdout_sha256'] = hashed(b'different')
        self.receipt['probes'][0]['stable'] = False
        self.valid_identity()
        kwargs = self.args()
        with self.assertRaisesRegex(RuntimeError, 'unavailable'):
            self.bridge().export_handoff(**kwargs)
        self.assertFalse(kwargs['output'].exists())

    def compare_args(self):
        self.valid_identity()
        kwargs = self.args()
        candidate = self.root / 'candidate'
        candidate.mkdir()
        (candidate / 'main.cjs').write_bytes(b'// synthetic; never executed\n')
        observer = self.root / 'observer.exe'
        observer.write_bytes(b'synthetic observer; never executed')
        kwargs.update(candidate_root=candidate, observer=observer,
                      observer_sha256=hashed(observer.read_bytes()),
                      output=self.root / 'comparison', trusted_local_execution=True)
        return kwargs

    def fake_observer(self, kwargs, *, stdout=None, stderr=None, exit_code=None, mutate=None):
        """A boundary double, explicitly NOT real observer qualification."""
        import types
        from verify_ree_reconstruction import source_digest
        def capture(command, stdout_path, stderr_path, **unused):
            output = Path(command[command.index('--output') + 1])
            manifest = Path(command[command.index('--probes') + 1])
            candidate = kwargs['candidate_root']
            output.mkdir()
            (output / 'probe-manifest.json').write_bytes(manifest.read_bytes())
            receipt = copy.deepcopy(self.receipt)
            receipt.update(source_root=str(candidate), entry=str(candidate / 'main.cjs'),
                           source_sha256=source_digest(candidate), probe_manifest=str(manifest),
                           probes_sha256=hashed(manifest.read_bytes()))
            for i, row in enumerate(receipt['probes']):
                for repeat, run in enumerate(row['runs']):
                    if exit_code is not None:
                        run['exit_code'] = exit_code
                    for stream, override in [('stdout', stdout), ('stderr', stderr)]:
                        name = f'{i}-{repeat}.{stream}'
                        blob = override if override is not None else (self.evidence / name).read_bytes()
                        (output / name).write_bytes(blob)
                        run[stream + '_sha256'] = hashed(blob)
            if mutate:
                mutate(receipt, output)
            raw = encoded(receipt)
            (output / 'receipt.json').write_bytes(raw)
            stdout_path.write_bytes(raw)
            stderr_path.write_bytes(b'')
            return types.SimpleNamespace(stdout=raw, stderr=b'', returncode=0)
        return capture

    def test_independent_comparison_accepts_only_exact_repeated_streams_and_exit(self):
        kwargs = self.compare_args()
        with patch('ree_runtime_handoff.capture_run', self.fake_observer(kwargs)):
            receipt = self.bridge().compare_candidate(**kwargs)
        self.assertEqual(receipt['state'], 'passed')
        self.assertIs(receipt['integrity_verified'], True)
        self.assertIs(receipt['general_equivalence'], False)
        self.assertEqual(receipt['cases'], [{'id': 'observed-overlap', 'probe_id': 'overlap', 'matches': True}])
        self.assertEqual(json.loads((kwargs['output'] / 'comparison.json').read_bytes()), receipt)

    def test_semantically_equal_json_wrong_stderr_and_wrong_exit_are_mismatches(self):
        kwargs = self.compare_args()
        for index, override in enumerate([{'stdout': b'{ "ok":true,"merged":[[2,7]],"covered":5}\n'},
                                          {'stderr': b'unexpected'}, {'exit_code': 7}]):
            with self.subTest(override=override):
                kwargs['output'] = self.root / f'comparison-{index}'
                with patch('ree_runtime_handoff.capture_run', self.fake_observer(kwargs, **override)):
                    result = self.bridge().compare_candidate(**kwargs)
                self.assertEqual(result['state'], 'failed')
                self.assertIs(result['integrity_verified'], True)
                self.assertEqual(result['cases'][0]['matches'], False)

    def test_observed_nonzero_exit_is_valid_matching_behavior_not_zero_success(self):
        for run in self.receipt['probes'][0]['runs']:
            run['exit_code'] = 7
        kwargs = self.compare_args()
        with patch('ree_runtime_handoff.capture_run', self.fake_observer(kwargs)):
            result = self.bridge().compare_candidate(**kwargs)
        self.assertEqual(result['state'], 'passed')

    def test_forged_candidate_source_identity_is_inconclusive(self):
        kwargs = self.compare_args()
        def forge(receipt, output):
            receipt['source_sha256'] = '0' * 64
        with patch('ree_runtime_handoff.capture_run', self.fake_observer(kwargs, mutate=forge)):
            with self.assertRaisesRegex(RuntimeError, 'digest mismatch'):
                self.bridge().compare_candidate(**kwargs)
        result = json.loads((kwargs['output'] / 'comparison.json').read_bytes())
        self.assertEqual(result['state'], 'inconclusive')
        self.assertIs(result['integrity_verified'], False)

    def test_late_original_capture_and_candidate_capture_corruption_cannot_pass(self):
        kwargs = self.compare_args()
        module = self.bridge()
        real_load, real_derive = module.load_contract, module.derive_proposals
        calls = []
        def corrupt_original(**arguments):
            calls.append(1)
            if len(calls) == 2:
                (self.evidence / '0-0.stdout').write_bytes(b'late corruption')
            return real_load(**arguments)
        with patch('ree_runtime_handoff.capture_run', self.fake_observer(kwargs)), \
                patch('ree_runtime_handoff.load_contract', side_effect=corrupt_original):
            with self.assertRaises(RuntimeError):
                module.compare_candidate(**kwargs)
        self.assertEqual(json.loads((kwargs['output'] / 'comparison.json').read_bytes())['state'], 'inconclusive')
        # Restore original and pin approval for the independently late candidate mutation.
        (self.evidence / '0-0.stdout').write_bytes(b'{"ok":true,"merged":[[2,7]],"covered":5}\n')
        kwargs['output'] = self.root / 'late-candidate'
        candidate_calls = []
        def corrupt_candidate(directory, pin):
            if Path(directory).name == 'candidate-observations':
                candidate_calls.append(1)
                if len(candidate_calls) == 2:
                    (Path(directory) / '0-0.stdout').write_bytes(b'late candidate corruption')
            return real_derive(directory, pin)
        with patch('ree_runtime_handoff.capture_run', self.fake_observer(kwargs)), \
                patch('ree_runtime_handoff.derive_proposals', side_effect=corrupt_candidate):
            with self.assertRaises(RuntimeError):
                module.compare_candidate(**kwargs)
        self.assertEqual(json.loads((kwargs['output'] / 'comparison.json').read_bytes())['state'], 'inconclusive')

    def test_duplicate_approval_keys_and_non_json_constants_rejected(self):
        self.valid_identity()
        for index, invalid in enumerate([b'{"schema":1,"schema":2}', b'{"value":NaN}', b'{"value":Infinity}']):
            with self.subTest(index=index):
                kwargs = self.args(output=self.root / f'invalid-json-{index}')
                self.approval.write_bytes(invalid)
                kwargs['approval_sha256'] = hashed(invalid)
                with self.assertRaises(RuntimeError):
                    self.bridge().export_handoff(**kwargs)
                self.assertFalse(kwargs['output'].exists())

    def test_spec_quota_rejected_before_publication_without_truncation(self):
        self.add_observation('large-one', stdout=b'a' * 65536)
        self.add_observation('large-two', stdout=b'b' * 65536)
        self.valid_identity()
        kwargs = self.args()
        approval = json.loads(self.approval.read_bytes())
        approval['selected_proposal_ids'] += ['observed-large-one', 'observed-large-two']
        raw = encoded(approval)
        self.approval.write_bytes(raw)
        kwargs['approval_sha256'] = hashed(raw)
        with self.assertRaisesRegex(RuntimeError, 'quota'):
            self.bridge().export_handoff(**kwargs)
        self.assertFalse(kwargs['output'].exists())

    def test_late_export_corruption_leaves_failed_manifest_never_ready(self):
        self.valid_identity()
        kwargs = self.args()
        module = self.bridge()
        real_load = module.load_contract
        calls = []
        def corrupt(**arguments):
            calls.append(1)
            if len(calls) == 2:
                (self.source / 'main.cjs').write_bytes(b'changed during publication')
            return real_load(**arguments)
        with patch('ree_runtime_handoff.load_contract', side_effect=corrupt):
            with self.assertRaises(RuntimeError):
                module.export_handoff(**kwargs)
        manifest = json.loads((kwargs['output'] / 'manifest.json').read_bytes())
        self.assertEqual(manifest['state'], 'failed')

    def test_real_cli_requires_permissions_before_reading_inputs_or_writing(self):
        import subprocess
        script = ROOT / 'scripts/ree_runtime_handoff.py'
        output = self.root / 'cli-rejected'
        absent = self.root / 'absent'
        command = [sys.executable, str(script), 'export', '--observations', str(absent),
                   '--receipt-sha256', '0' * 64, '--approval', str(absent), '--approval-sha256', '0' * 64,
                   '--source-root', str(absent), '--node', str(absent), '--probes', str(absent),
                   '--output', str(output)]
        result = subprocess.run(command, capture_output=True, timeout=30)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(b'explicit operator approval', result.stderr)
        self.assertFalse(output.exists())
        optimized = subprocess.run([sys.executable, '-O', str(script), 'template',
                                    '--observations', str(absent), '--receipt-sha256', '0' * 64],
                                   capture_output=True, timeout=30)
        self.assertNotEqual(optimized.returncode, 0)
        self.assertIn(b'optimized Python execution is unsupported', optimized.stderr)

    def test_real_cli_utf8_export_under_cp1252_environment(self):
        import os
        import subprocess
        self.manifest['probes'][0]['input']['label'] = '雪'
        raw = encoded(self.manifest)
        self.manifest_path.write_bytes(raw)
        (self.evidence / 'probe-manifest.json').write_bytes(raw)
        self.receipt['probes'][0]['input'] = self.manifest['probes'][0]['input']
        self.receipt['probes_sha256'] = hashed(raw)
        self.valid_identity()
        kwargs = self.args()
        approval = json.loads(self.approval.read_bytes())
        approval['approved_by'] = '操作者'
        raw = json.dumps(approval, ensure_ascii=False).encode('utf-8')
        self.approval.write_bytes(raw)
        kwargs['approval_sha256'] = hashed(raw)
        command = [sys.executable, str(ROOT / 'scripts/ree_runtime_handoff.py'), 'export', '--operator-approved']
        for key in ['observations', 'receipt_sha256', 'approval', 'approval_sha256',
                    'source_root', 'node', 'probes', 'output']:
            command += ['--' + key.replace('_', '-'), str(kwargs[key])]
        environment = dict(os.environ, PYTHONUTF8='0', PYTHONIOENCODING='cp1252')
        result = subprocess.run(command, capture_output=True, env=environment, timeout=30)
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors='replace'))
        paths = json.loads(result.stdout)
        self.assertIn('雪', Path(paths['spec_path']).read_text(encoding='utf-8'))
        self.assertEqual(json.loads(Path(paths['manifest_path']).read_bytes())['approved_by'], '操作者')

    def test_observer_pin_and_candidate_overlap_fail_before_spawn_or_write(self):
        kwargs = self.compare_args()
        module = self.bridge()
        with patch('ree_runtime_handoff.capture_run', side_effect=AssertionError('premature spawn')):
            kwargs['observer_sha256'] = '0' * 64
            with self.assertRaisesRegex(RuntimeError, 'observer'):
                module.compare_candidate(**kwargs)
            self.assertFalse(kwargs['output'].exists())
            kwargs['observer_sha256'] = hashed(kwargs['observer'].read_bytes())
            kwargs['candidate_root'] = self.source
            with self.assertRaisesRegex(RuntimeError, 'overlaps'):
                module.compare_candidate(**kwargs)
            self.assertFalse(kwargs['output'].exists())

    def test_unstable_candidate_is_failed_not_equivalent(self):
        kwargs = self.compare_args()
        def vary(receipt, output):
            row = receipt['probes'][0]
            row['stable'] = False
            run = row['runs'][1]
            (output / run['stdout_file']).write_bytes(b'changing')
            run['stdout_sha256'] = hashed(b'changing')
        with patch('ree_runtime_handoff.capture_run', self.fake_observer(kwargs, mutate=vary)):
            result = self.bridge().compare_candidate(**kwargs)
        self.assertEqual(result['state'], 'failed')
        self.assertIs(result['integrity_verified'], True)
        self.assertIs(result['general_equivalence'], False)

    def test_timeout_is_inconclusive_and_never_a_matching_result(self):
        import subprocess
        kwargs = self.compare_args()
        with patch('ree_runtime_handoff.capture_run', side_effect=subprocess.TimeoutExpired('synthetic', 300)):
            with self.assertRaises(subprocess.TimeoutExpired):
                self.bridge().compare_candidate(**kwargs)
        result = json.loads((kwargs['output'] / 'comparison.json').read_bytes())
        self.assertEqual(result['state'], 'inconclusive')
        self.assertIs(result['integrity_verified'], False)

    def test_examples_are_inside_supported_factory_context_not_unknown_section(self):
        self.valid_identity()
        kwargs = self.args()
        result = self.bridge().export_handoff(**kwargs)
        spec = Path(result['spec_path']).read_text(encoding='utf-8')
        context = spec.split('## Context\n', 1)[1].split('## Acceptance Criteria\n', 1)[0]
        lines = [line.removeprefix('Approved runtime examples JSON: ') for line in context.splitlines()
                 if line.startswith('Approved runtime examples JSON: ')]
        self.assertEqual(len(lines), 1, 'Factory discards unknown sections before building the worker prompt')
        self.assertEqual([case['id'] for case in json.loads(lines[0])], ['observed-overlap'])
        self.assertNotIn('## Selected examples', spec)

    def test_compare_requires_authorization_before_spawning_or_writing(self):
        module = self.bridge()
        with patch('subprocess.run', side_effect=AssertionError('premature spawn')):
            with self.assertRaisesRegex(RuntimeError, 'trusted-local'):
                module.compare_candidate(trusted_local_execution=False)


if __name__ == '__main__':
    unittest.main()
