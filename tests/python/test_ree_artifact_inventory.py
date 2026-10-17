"""Synthetic native-inventory acceptance guard; no real provider qualification."""
import copy
import hashlib
import importlib
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
q = importlib.import_module('verify_ree_artifact')


class NativeInventoryChecks(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.target = Path(self.tmp.name) / 'fixture.exe'
        self.target.write_bytes(b'MZ synthetic non-executed inventory')
        digest = q.digest(self.target)
        subject = {'manifest_id': 'manifest', 'root_artifact_id': 'node',
                   'root_sha256': digest, 'root_format': 'pe'}
        inv = {'manifest': {**subject, 'node_count': 1, 'occurrence_count': 1, 'edge_count': 0},
               'integrity_contradictions': [], 'nodes': [{'artifact_id': 'node', 'sha256': digest, 'format': 'pe'}],
               'occurrences': [{'artifact_id': 'node', 'occurrence_id': 'occ',
                                'logical_path': '.', 'parent_occurrence_id': None}], 'edges': []}
        nested = {'evidence_id': 'nested', 'operation': 'inventory_artifact',
                  'subject': {'local_path': str(self.target), 'digest': {'sha256': digest}},
                  'normalized_result': inv}
        coverage = {'status': 'complete-within-substeps', 'substeps_completed': 1}
        n = {'subject': subject, 'contradictions': [],
             'limitations': [], 'substeps': [{'evidence_id': 'nested', 'operation': 'inventory_artifact',
                          'status': 'completed', 'evidence': nested}], 'coverage': coverage}
        for field in ('observations', 'hypotheses', 'unexplored_branches', 'next_probes'):
            n[field] = []
            coverage[field + '_retained'] = 0
            coverage[field + '_omitted'] = 0
        provider = {'id': 'rea-artifact-graph', 'version': '1'}
        self.raw = {'evidence_id': 'top', 'operation': 'inspect_artifact', 'provider': provider,
                    'predicate_type': 'rea.analysis', 'confidence': 'observed', 'authority': 'shipped-artifact',
                    'analysis_profile': None, 'raw_result': None, 'parameters': {'integrity_policy': 'fail'},
                    'subject': {'local_path': str(self.target), 'digest': {'sha256': digest}, 'format': 'pe'},
                    'evidence_links': ['nested'], 'normalized_result': n, 'limitations': []}
        self.report = {'schema': 'ghost-ree-artifact-report-v1', 'operation': 'inspect_artifact',
                       'provider': provider, 'format': 'pe', 'artifact_sha256': digest, 'evidence_id': 'top',
                       'coverage': coverage, 'counts': {'nodes': 1, 'occurrences': 1, 'edges': 0,
                                                      **{k: 0 for k in ('observations', 'hypotheses', 'unexplored_branches', 'next_probes')}},
                       'runtime_verified': False, 'reconstruction_authorized': False,
                       'limitations': [], 'projection_limited': False,
                       'samples': {'paths': ['.'], 'formats': ['pe'], 'next_operations': [],
                                   'hypotheses': [], 'unexplored_branches': []}}

    def validate(self, raw=None, report=None):
        raw = self.raw if raw is None else raw
        report = copy.deepcopy(self.report if report is None else report)
        data = json.dumps(raw).encode()
        report['raw_sha256'] = hashlib.sha256(data).hexdigest()
        return q.validate_evidence(data, report, self.target, 'inventory')

    def test_native_uses_full_common_validator(self):
        result = self.validate()
        self.assertEqual(result['facts']['root_format'], 'pe')
        for key, value in [('operation', 'wrong'), ('evidence_id', 'wrong'),
                           ('runtime_verified', True), ('counts', {'nodes': 1}), ('coverage', {})]:
            report = copy.deepcopy(self.report)
            report[key] = value
            with self.subTest(key=key), self.assertRaises((RuntimeError, KeyError)):
                self.validate(report=report)

    def test_rehashed_nested_identity_and_manifest_count_mutations_fail(self):
        for field in ('digest', 'count', 'node', 'contradictions', 'coverage', 'evidence'):
            raw = copy.deepcopy(self.raw)
            n = raw['normalized_result']
            inv = n['substeps'][0]['evidence']['normalized_result']
            if field == 'digest': inv['manifest']['root_sha256'] = '0' * 64
            elif field == 'count': inv['manifest']['node_count'] = 2
            elif field == 'node': inv['nodes'][0]['sha256'] = '0' * 64
            elif field == 'contradictions': inv['integrity_contradictions'] = ['bad']
            elif field == 'coverage': n['coverage']['status'] = 'partial'
            else: n['substeps'][0]['evidence_id'] = 'wrong'
            with self.subTest(field=field), self.assertRaises((RuntimeError, KeyError)):
                self.validate(raw)


if __name__ == '__main__':
    unittest.main()
