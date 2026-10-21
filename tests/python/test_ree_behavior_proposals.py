"""Synthetic retained-observation guards; not live-provider evidence."""
import hashlib
import importlib
import json
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))


def encoded(value):
    return json.dumps(value, separators=(',', ':'), allow_nan=False).encode()


def hashed(raw):
    return hashlib.sha256(raw).hexdigest()


class BehaviorProposalTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()
        self.evidence = self.root / 'observations'
        self.evidence.mkdir()
        self.manifest = {'schema': 'ghost-ree-public-probes-v1', 'visibility': 'public-discovery',
                         'probes': [{'id': 'overlap', 'input': {'intervals': [[2, 5], [4, 7]]}}]}
        (self.evidence / 'probe-manifest.json').write_bytes(encoded(self.manifest))
        runs = []
        for repeat in range(2):
            stdout, stderr = b'{"ok":true,"merged":[[2,7]],"covered":5}\n', b''
            files = {'stdout_file': f'0-{repeat}.stdout', 'stderr_file': f'0-{repeat}.stderr'}
            (self.evidence / files['stdout_file']).write_bytes(stdout)
            (self.evidence / files['stderr_file']).write_bytes(stderr)
            runs.append(dict(files, exit_code=0, stdout_sha256=hashed(stdout), stderr_sha256=hashed(stderr)))
        self.receipt = {'schema': 'ghost-ree-observations-v1', 'state': 'complete',
            'trusted_local_execution': True, 'integrity_verified': True, 'error': None,
            'source_root': str(self.root / 'source'), 'entry': str(self.root / 'source/main.cjs'),
            'node': str(self.root / 'node.exe'), 'source_sha256': '1' * 64, 'node_sha256': '2' * 64,
            'probe_manifest': str(self.root / 'public.json'),
            'probes_sha256': hashed(encoded(self.manifest)), 'builder_executed': False,
            'operator_approved': False, 'general_equivalence': False,
            'limits': {'stdout_bytes': 65536, 'stderr_bytes': 8192},
            'probes': [{'id': 'overlap', 'input': self.manifest['probes'][0]['input'],
                        'runs': runs, 'stable': True}]}

    def load(self):
        self.assertTrue((ROOT / 'scripts/ree_behavior_proposals.py').is_file(), 'proposal generator missing')
        return importlib.import_module('ree_behavior_proposals')

    def retain(self):
        raw = encoded(self.receipt)
        (self.evidence / 'receipt.json').write_bytes(raw)
        return hashed(raw)

    def test_stable_observation_becomes_unapproved_input_specific_proposal(self):
        module = self.load()
        report = module.derive_proposals(self.evidence, self.retain())
        self.assertEqual(report['schema'], 'ghost-ree-behavior-proposals-v1')
        self.assertFalse(report['operator_approved'])
        self.assertFalse(report['builder_executed'])
        self.assertFalse(report['general_equivalence'])
        self.assertEqual(report['inferences'], [])
        self.assertTrue(report['unknowns'])
        self.assertEqual(len(report['proposals']), 1)
        proposal = report['proposals'][0]
        self.assertEqual(proposal['basis'], 'repeated-runtime-observation')
        self.assertEqual(proposal['scope'], 'recorded-input-only')
        self.assertEqual(proposal['input'], self.manifest['probes'][0]['input'])
        self.assertEqual(proposal['observed_json'], {'ok': True, 'merged': [[2, 7]], 'covered': 5})
        self.assertEqual(proposal['observed_exit_code'], 0)
        self.assertIn('recorded input', proposal['statement'])
        self.assertEqual(proposal['observation_runs'], [0, 1])
        self.assertNotIn('approved_by', report)
        self.assertNotIn('obligations', report)
