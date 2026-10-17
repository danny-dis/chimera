"""Synthetic acceptance-helper regressions, not live-provider qualification."""
import importlib.util
import copy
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


def load_qualifier():
    path = ROOT / 'scripts/verify_ree_artifact.py'
    if not path.is_file():
        raise RuntimeError('artifact qualifier implementation missing')
    spec = importlib.util.spec_from_file_location('verify_ree_artifact', path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class StrictJsonTests(unittest.TestCase):
    def test_strict_json_rejects_duplicate_keys_and_nonfinite_values(self):
        q = load_qualifier()
        for raw in (b'{"a":1,"a":2}', b'{"a":NaN}', b'{"a":Infinity}',
                    b'{"a":-Infinity}', b'{"a":{"b":1,"b":2}}'):
            with self.subTest(raw=raw), self.assertRaises((ValueError, RuntimeError)):
                q.strict_json(raw)
        self.assertEqual(q.strict_json(b'{"a":1}'), {'a': 1})


def encoded(value):
    return json.dumps(value, separators=(',', ':')).encode()


def sha(data):
    return hashlib.sha256(data).hexdigest()


def managed_fixture(target):
    data = target.read_bytes()
    digest = sha(data)
    n = {'artifact': {'path': str(target), 'sha256': digest,
                      'byte_length': len(data), 'format': 'pe'},
         'classification': {'status': 'managed', 'implementation': 'cil'},
         'assembly': {'name': 'ManagedFixture', 'version': '1.2.3.4'},
         'metadata': {'status': 'complete'}, 'references': [], 'resources': [],
         'attributes': [], 'target_frameworks': [],
         'coverage': {'state': 'complete', 'issues': []},
         'limitations': ['Static only.']}
    raw = {'evidence_id': 'ev_' + '1' * 64, 'operation': 'inspect_managed_artifact',
           'subject': {'digest': {'sha256': digest}, 'format': 'pe',
                       'local_path': str(target)},
           'provider': {'id': 'rea-dotnet-static', 'name': 'managed', 'version': '1'},
           'parameters': {}, 'normalized_result': n, 'limitations': n['limitations'],
           'predicate_type': 'rea.analysis', 'confidence': 'observed',
           'authority': 'shipped-artifact', 'analysis_profile': None, 'raw_result': None}
    report = {'schema': 'ghost-ree-artifact-report-v1', 'operation': raw['operation'],
              'evidence_id': raw['evidence_id'], 'artifact_sha256': digest,
              'format': 'pe', 'provider': raw['provider'], 'coverage': n['coverage'],
              'counts': {'references': 0, 'resources': 0, 'attributes': 0},
              'samples': {k: n.get(k) for k in ('classification', 'assembly', 'module', 'references')},
              'limitations': n['limitations'], 'projection_limited': False,
              'runtime_verified': False, 'reconstruction_authorized': False,
              'raw_sha256': sha(encoded(raw))}
    return raw, report


class ArtifactBindingTests(unittest.TestCase):
    def setUp(self):
        self.q = load_qualifier()
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.target = self.root / 'ManagedFixture.exe'
        self.target.write_bytes(b'MZ synthetic nonexecuted fixture')
        self.raw, self.report = managed_fixture(self.target)

    def validate(self, raw=None, report=None, target=None):
        return self.q.validate_evidence(encoded(raw or self.raw), report or self.report,
                                        target or self.target, 'managed-artifact')

    def test_positive_managed_assembly_facts_are_independently_derived(self):
        result = self.validate()
        self.assertEqual(result['facts']['assembly_version'], '1.2.3.4')
        self.assertEqual(result['counts']['references'], 0)

    def test_tampered_raw_bytes_or_report_counts_are_rejected(self):
        changed = copy.deepcopy(self.raw)
        changed['normalized_result']['assembly']['version'] = '9.9.9.9'
        with self.assertRaises(RuntimeError):
            self.validate(raw=changed)
        changed = copy.deepcopy(self.report)
        changed['counts']['references'] = 1
        with self.assertRaises(RuntimeError):
            self.validate(report=changed)

    def test_rehashed_wrong_fixture_fact_is_rejected(self):
        changed = copy.deepcopy(self.raw)
        changed['normalized_result']['assembly']['name'] = 'Wrong'
        report = copy.deepcopy(self.report)
        report['raw_sha256'] = sha(encoded(changed))
        with self.assertRaises(RuntimeError):
            self.validate(changed, report)

    def test_same_bytes_different_target_path_is_not_identity(self):
        other = self.root / 'other.exe'
        other.write_bytes(self.target.read_bytes())
        with self.assertRaises(RuntimeError):
            self.validate(target=other)

    def test_samefile_alias_is_accepted(self):
        alias = self.root / 'alias.exe'
        os.link(self.target, alias)
        self.validate(target=alias)

    def test_bool_is_not_a_report_count(self):
        changed = copy.deepcopy(self.report)
        changed['counts']['resources'] = False
        with self.assertRaises(RuntimeError):
            self.validate(report=changed)

    def test_runtime_or_reconstruction_promotions_are_rejected(self):
        for key in ('runtime_verified', 'reconstruction_authorized'):
            changed = copy.deepcopy(self.report)
            changed[key] = True
            with self.subTest(key=key), self.assertRaises(RuntimeError):
                self.validate(report=changed)

    def test_managed_members_require_clamp_describe_and_cil_binding(self):
        raw = copy.deepcopy(self.raw)
        raw['operation'] = 'inspect_managed_members'
        n = raw['normalized_result']
        n.pop('classification')
        n['identity_scope'] = {'requires_artifact_sha256': sha(self.target.read_bytes())}
        n.update(types=[], fields=[], member_refs=[], call_edges=[], field_accesses=[])
        n['methods'] = [{'name': name, 'declaring_type': 'GhostReeFixture.Calculator',
                         'body': {'status': 'present', 'il_size': 1, 'il_sha256': sha(b'Z'),
                                  'file_offset': 1, 'header_format': 'tiny'}}
                        for name in ('Clamp', 'Describe')]
        report = copy.deepcopy(self.report)
        report.update(operation=raw['operation'], raw_sha256=sha(encoded(raw)),
                      counts={k: len(n[k]) for k in ('types', 'fields', 'methods',
                                                     'member_refs', 'call_edges', 'field_accesses')})
        # The claimed CIL does not occur at the claimed tiny-header range.
        with self.assertRaises(RuntimeError):
            self.q.validate_evidence(encoded(raw), report, self.target, 'managed-members')
        n['methods'] = []
        report.update(raw_sha256=sha(encoded(raw)))
        report['counts']['methods'] = 0
        with self.assertRaises(RuntimeError):
            self.q.validate_evidence(encoded(raw), report, self.target, 'managed-members')

    def test_saved_receipt_corruption_is_rejected_on_readback(self):
        record = self.root / 'record'
        record.mkdir()
        config = {'node': str(self.target), 'dispatcher': str(self.target)}
        manifest = {'schema': 'ghost-ree-artifact-investigation-v1', 'state': 'complete',
                    'target': str(self.target), 'config': config, 'input_unchanged': True,
                    'report_sha256': sha(encoded(self.report)),
                    'analysis_sha256': sha(encoded(self.raw)),
                    'dispatcher_sha256': sha(self.target.read_bytes()),
                    'node_bytes': self.target.stat().st_size, 'node_version': 'v26.0.0'}
        for name, value in (('manifest.json', manifest), ('report.json', self.report)):
            (record / name).write_bytes(encoded(value))
        (record / 'analysis.stdout').write_bytes(encoded(self.raw))
        (record / 'analysis.stderr').write_bytes(b'')
        receipt = self.q.pin_record(record)
        self.q.require_pinned(record, receipt)
        (record / 'analysis.stdout').write_bytes(encoded({'tampered': True}))
        with self.assertRaises(RuntimeError):
            self.q.require_pinned(record, receipt)

    def test_directory_inventory_detects_new_empty_directory(self):
        before = self.q.snapshot_tree(self.root)
        (self.root / 'empty').mkdir()
        self.assertNotEqual(before, self.q.snapshot_tree(self.root))


class AdmissionTests(unittest.TestCase):
    def test_optimized_python_is_rejected_before_writes(self):
        script = ROOT / 'scripts/verify_ree_artifact.py'
        with tempfile.TemporaryDirectory() as tmp:
            output = Path(tmp) / 'must-not-exist'
            result = subprocess.run([sys.executable, '-O', str(script), '--output', str(output)],
                                    capture_output=True, timeout=30)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(b'optimized Python', result.stderr)
            self.assertFalse(output.exists())

    def test_missing_trust_does_not_create_output(self):
        script = ROOT / 'scripts/verify_ree_artifact.py'
        with tempfile.TemporaryDirectory() as tmp:
            output = Path(tmp) / 'must-not-exist'
            result = subprocess.run([sys.executable, str(script), '--output', str(output)],
                                    capture_output=True, timeout=30)
            self.assertNotEqual(result.returncode, 0)
            self.assertFalse(output.exists())


if __name__ == '__main__':
    unittest.main()
