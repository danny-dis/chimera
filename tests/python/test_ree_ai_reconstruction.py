"""Synthetic qualification guards, not live REA/model evidence."""
import importlib.util
import json
from pathlib import Path
import sys
import subprocess
import shutil
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))


class AIReconstructionGuards(unittest.TestCase):
    def load(self):
        path = ROOT / 'scripts/verify_ree_ai_reconstruction.py'
        self.assertTrue(path.is_file(), 'AI qualification entry point is missing')
        spec = importlib.util.spec_from_file_location('ai_qualification', path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def test_external_model_requires_explicit_approval_before_writes(self):
        module = self.load()
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / 'not-created'
            with self.assertRaisesRegex(RuntimeError, 'external model approval'):
                module.preflight(external_approved=False, trusted_local=True, model='opencode/space-bunny-free')
            self.assertFalse(out.exists())

    def test_nonfree_and_nonopencode_models_rejected(self):
        module = self.load()
        for model in ['openai/gpt-4', 'opencode/paid', 'opencode/x-free;rm', '', 'opencode/-free']:
            with self.subTest(model=model), self.assertRaises(RuntimeError):
                module.preflight(external_approved=True, trusted_local=True, model=model)
        module.preflight(external_approved=True, trusted_local=True, model='opencode/space-bunny-free')

    def test_execution_requires_trusted_local_permission(self):
        module = self.load()
        with self.assertRaisesRegex(RuntimeError, 'trusted-local'):
            module.preflight(external_approved=True, trusted_local=False, model='opencode/space-bunny-free')

    def test_qualification_requires_positive_and_negative_receipts(self):
        module = self.load()
        good = {'state': 'passed', 'integrity_verified': True, 'general_equivalence': False,
                'scenarios': [{'original_matches': True, 'candidate_matches': True}]}
        bad = {'state': 'failed', 'integrity_verified': True, 'general_equivalence': False,
               'scenarios': [{'original_matches': True, 'candidate_matches': False}]}
        module.validate_comparisons(good, bad, 1)
        for role, changed in [('good', dict(good, general_equivalence=True)),
                              ('good', dict(good, scenarios=[])),
                              ('bad', dict(bad, state='passed')),
                              ('bad', dict(bad, integrity_verified=False)),
                              ('bad', dict(bad, scenarios=[{'original_matches': False, 'candidate_matches': False}]))]:
            with self.subTest(role=role, changed=changed), self.assertRaises(RuntimeError):
                module.validate_comparisons(changed if role == 'good' else good,
                                            changed if role == 'bad' else bad, 1)

    def test_fixture_contract_is_bounded_and_not_source(self):
        module = self.load()
        self.assertEqual(module.contract_statement(' A requirement.\n Second line. '), 'A requirement. Second line.')
        for text in ['', 'x' * 4097, 'a\x00b']:
            with self.subTest(text=text[:10]), self.assertRaises(RuntimeError):
                module.contract_statement(text)


class AuthoredInventoryOracle(unittest.TestCase):
    def test_original_matches_all_independently_authored_cases(self):
        fixture = ROOT / 'examples/ree/ai-reconstruction'
        program = fixture / 'original.cjs'
        self.assertTrue(program.is_file(), 'authored original missing')
        cases = json.loads((fixture / 'scenarios.json').read_text())['scenarios']
        self.assertEqual(len(cases), 30)
        self.assertEqual(len({row['id'] for row in cases}), 30)
        node = shutil.which('node')
        self.assertIsNotNone(node)
        for case in cases:
            with self.subTest(case=case['id']):
                result = subprocess.run([node, str(program), json.dumps(case['input'])],
                                        capture_output=True, timeout=30)
                self.assertEqual(result.returncode, 0)
                self.assertEqual(result.stderr, b'')
                self.assertEqual(json.loads(result.stdout), case['expected'])


class QualificationCLI(unittest.TestCase):
    def test_missing_opt_in_is_nonzero_even_with_nonexistent_paths(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / 'new'
            result = subprocess.run([sys.executable, str(ROOT / 'scripts/verify_ree_ai_reconstruction.py'),
                '--build-receipt', str(out / 'missing'), '--node', str(out / 'node'), '--rea', str(out / 'rea'),
                '--opencode', str(out / 'opencode'), '--model', 'opencode/space-bunny-free', '--output', str(out)],
                capture_output=True, timeout=15)
            self.assertNotEqual(result.returncode, 0)
            self.assertFalse(out.exists())


class ReceiptIntegrityGuards(unittest.TestCase):
    def load(self):
        path = ROOT / 'scripts/ree_ai_qualification.py'
        self.assertTrue(path.is_file(), 'independent AI receipt checks missing')
        spec = importlib.util.spec_from_file_location('ree_ai_qualification', path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def test_case_identity_binding_rejects_same_count_substitution(self):
        module = self.load()
        cases = [{'id': 'one', 'obligation_id': 'inventory-ledger-v1', 'input': {'initial': [], 'ops': []}, 'expected': {'ok': True}}]
        good = {'scenarios': [dict(cases[0], original_matches=True, candidate_matches=True)]}
        module.bind_scenarios(good, cases)
        for key, value in [('id', 'other'), ('obligation_id', 'unapproved'), ('input', {}), ('expected', None), ('expected', {'ok': 1})]:
            changed = json.loads(json.dumps(good))
            changed['scenarios'][0][key] = value
            with self.subTest(key=key), self.assertRaises(RuntimeError):
                module.bind_scenarios(changed, cases)

    def test_fixture_ids_must_match_explicit_obligation(self):
        module = self.load()
        fixture = json.loads((ROOT / 'examples/ree/ai-reconstruction/scenarios.json').read_bytes())
        module.validate_scenario_inventory(fixture)
        fixture['scenarios'][0]['obligation_id'] = 'inventory-ledger'
        with self.assertRaises(RuntimeError):
            module.validate_scenario_inventory(fixture)

    def test_disk_receipt_must_match_stdout_and_expected_run_identity(self):
        module = self.load()
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            identity = {'candidate_root': str(work)}
            receipt = {'run_identity': identity, 'scenarios': []}
            path = work / 'receipt.json'
            path.write_text(json.dumps(receipt))
            module.bind_comparison(receipt, path, identity, [])
            if sys.platform == 'win32':
                prefixed = {'run_identity': {'candidate_root': '\\\\?\\' + str(work)}, 'scenarios': []}
                path.write_text(json.dumps(prefixed))
                module.bind_comparison(prefixed, path, identity, [])
                path.write_text(json.dumps(receipt))
            with self.assertRaises(RuntimeError):
                module.bind_comparison(receipt, path, {'candidate_root': str(work / 'wrong')}, [])
            path.write_text(json.dumps(dict(receipt, error='changed')))
            with self.assertRaises(RuntimeError):
                module.bind_comparison(receipt, path, identity, [])


class ModelReceiptBinding(unittest.TestCase):
    def test_exact_stream_request_write_and_report_binding(self):
        from test_ree_ai_worker import synthetic_events, jsonl
        from ree_ai_worker import strict_json
        import hashlib
        path = ROOT / 'scripts/ree_ai_qualification.py'
        spec = importlib.util.spec_from_file_location('ai_binding', path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        self.assertTrue(hasattr(module, 'qualify_ai_receipt'), 'model trace independent readback missing')
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            candidate, logs = root / 'candidate', root / 'logs'
            candidate.mkdir()
            logs.mkdir()
            code = '// SYNTHETIC, not a model build\n'
            (candidate / 'main.cjs').write_bytes(code.encode())
            events = synthetic_events()
            events[1]['part']['state']['input'] = {'filePath': str(candidate / 'main.cjs'), 'content': code}
            raw = jsonl(events)
            request = json.dumps({'workspace': str(candidate), 'prompt': 'APPROVED CONTRACT', 'permissions': {}}).encode()
            report = {'status': 'completed_not_accepted', 'model': 'opencode/space-bunny-free', 'workspace': str(candidate),
                'program_sha256': '1' * 64, 'prompt_sha256': hashlib.sha256(b'APPROVED CONTRACT').hexdigest(),
                'request_sha256': hashlib.sha256(request).hexdigest(), 'capture': {'state': 'complete', 'returncode': 0},
                'opencode.stdout_sha256': hashlib.sha256(raw).hexdigest(),
                'opencode.stderr_sha256': hashlib.sha256(b'').hexdigest(), 'events': module.validate_events(raw)}
            (logs / 'opencode.stdout').write_bytes(raw)
            (logs / 'opencode.stderr').write_bytes(b'')
            (logs / 'request.json').write_bytes(request)
            (logs / 'worker.json').write_text(json.dumps(report))
            call = lambda: module.qualify_ai_receipt(logs, candidate, 'opencode/space-bunny-free', '1' * 64, 'APPROVED CONTRACT')
            call()
            for name in ['opencode.stdout', 'opencode.stderr', 'request.json', 'worker.json']:
                target = logs / name
                before = target.read_bytes()
                target.write_bytes(before + b'changed')
                with self.subTest(name=name), self.assertRaises((RuntimeError, ValueError)):
                    call()
                target.write_bytes(before)
            (candidate / 'main.cjs').write_text('// substituted')
            with self.assertRaises(RuntimeError):
                call()


if __name__ == '__main__':
    unittest.main()
