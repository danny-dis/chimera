"""SYNTHETIC orchestration tests. No real provider/model/build acceptance evidence."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
import verify_ree_ai_reconstruction as lane
from ree_ai_profiles import select_profile


class BuilderReached(Exception):
    pass


class SeedBeforeModel(unittest.TestCase):
    def exercise(self, defect):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            fixture, out, evidence = [root / name for name in ['fixture', 'output', 'evidence']]
            for path in [fixture, out, evidence]:
                path.mkdir()
            (fixture / 'original.cjs').write_text('// SYNTHETIC hidden reference; never a real program\n')
            public = {'input': {'intervals': [[1, 4]]}, 'expected': {'ok': True, 'merged': [[1, 4]], 'covered': 3}}
            (fixture / 'public.json').write_text(json.dumps(public))
            data = {'schema': 'ghost-ree-scenarios-v1', 'scenarios': [
                {'id': 'PRIVATE_HOLDOUT_DO_NOT_FORWARD', 'obligation_id': 'interval-union-v1',
                 'input': {'intervals': [[37, 89]]}, 'expected': {'ok': True, 'merged': [[37, 89]], 'covered': 52}}]}
            (fixture / 'scenarios.json').write_text(json.dumps(data))
            raw_evidence = {'evidence_id': 'ev_SYNTHETIC', 'normalized_result': {'graph': {'nodes': [
                {'observations': [{'properties': {'semantic_role': 'source-module'}}]}]}}}
            (evidence / 'analysis.stdout').write_text(json.dumps(raw_evidence))
            inspected = {'state': 'complete', 'runtime_verified': False, 'investigation_id': 'SYNTHETIC',
                         'evidence_dir': str(evidence), 'report': {'artifact_sha256': 'a'*64}}
            profile = select_profile(ROOT, 'intervals', True)
            profile['fixture'] = fixture
            calls, model_statements = [], []
            node = root / 'SYNTHETIC-node.exe'
            node.write_bytes(b'SYNTHETIC NOT EXECUTABLE')
            def result(value, code=0):
                return subprocess.CompletedProcess([], code, json.dumps(value).encode(), b'')
            def run(name, command, **kwargs):
                calls.append(name)
                if name == 'public-original':
                    return result(public['expected'])
                if name == 'public-seed':
                    return result({'ok': True, 'merged': [], 'covered': 0})
                if name in {'inspect', 'inspection-readback'}:
                    return result(inspected)
                if name == 'handoff':
                    manifest = out / 'synthetic-handoff.json'
                    manifest.write_text(json.dumps({'state': 'ready', 'builder_executed': False}))
                    return result({'manifest_path': str(manifest), 'spec_path': str(out / 'synthetic-spec.json')})
                if name == 'comparison-seed':
                    original, seed, protected = out / 'original', out / 'faulty-seed', out / 'protected'
                    identity = {'original_root': str(original), 'candidate_root': str(seed), 'protected_root': str(protected),
                        'original_entry': str(original/'main.cjs'), 'candidate_entry': str(seed/'main.cjs'),
                        'obligations': str(protected/'approved.json'), 'evaluator': str(protected/'scenarios.json'),
                        'evidence': str(protected/'evidence.json'), 'node': str(node)}
                    receipt = {'state': 'failed', 'integrity_verified': True, 'general_equivalence': False,
                        'run_identity': identity, 'scenarios': [dict(data['scenarios'][0], original_matches=True, candidate_matches=False)]}
                    if defect == 'count':
                        receipt['scenarios'] *= 2
                    elif defect == 'identity':
                        receipt['run_identity']['candidate_root'] = str(original)
                    elif defect == 'equivalence':
                        receipt['general_equivalence'] = True
                    elif defect == 'scenario':
                        receipt['scenarios'][0]['input'] = {'substituted': True}
                    directory = out / 'compare-seed'
                    directory.mkdir()
                    disk = json.loads(json.dumps(receipt))
                    if defect == 'persisted-type':
                        disk['integrity_verified'] = 1
                    (directory / 'receipt.json').write_text(json.dumps(disk))
                    return result(receipt, 1)
                if name.startswith('git-'):
                    return result({})
                if name == 'ai-builder':
                    statement = json.loads((out/'protected/approved.json').read_bytes())['obligations'][0]['statement']
                    model_statements.append(statement)
                    raise BuilderReached('SYNTHETIC stop before actual model invocation')
                raise AssertionError('unexpected synthetic stage: ' + name)
            args = type('Args', (), {'model': 'opencode/space-bunny-free', 'build_receipt': root/'not-used'})()
            try:
                lane.execute_qualification(args, root/'SYNTHETIC-cli', node, root/'SYNTHETIC-rea',
                    root/'SYNTHETIC-opencode', out, fixture, 'APPROVED PUBLIC CONTRACT', data,
                    {}, {}, [], run, [], profile)
            except BuilderReached:
                if defect is not None:
                    self.fail('malformed seed receipt reached the model: ' + defect)
            except RuntimeError:
                if defect is None:
                    raise
            else:
                self.fail('synthetic orchestrator did not stop at expected boundary')
            if defect is None:
                self.assertEqual(calls.count('ai-builder'), 1)
                self.assertLess(calls.index('comparison-seed'), calls.index('ai-builder'))
                self.assertEqual(len(model_statements), 1)
                self.assertIn('APPROVED PUBLIC CONTRACT', model_statements[0])
                self.assertIn('observed faulty seed', model_statements[0])
                self.assertNotIn('PRIVATE_HOLDOUT_DO_NOT_FORWARD', model_statements[0])
                self.assertNotIn('37,89', model_statements[0])
                self.assertNotIn('SYNTHETIC hidden reference', model_statements[0])
            else:
                self.assertNotIn('ai-builder', calls)

    def test_full_orchestration_compares_seed_then_calls_one_model_with_public_feedback_only(self):
        self.exercise(None)

    def test_malformed_seed_never_reaches_model_invocation(self):
        for defect in ['count', 'identity', 'equivalence', 'scenario', 'persisted-type']:
            with self.subTest(defect=defect):
                self.exercise(defect)


if __name__ == '__main__':
    unittest.main()
