"""Local admission fixtures, not application qualification or publication."""
import copy
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
MODULE = ROOT / 'examples/generated_publication/admission.py'


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def pin(path):
    raw = path.read_bytes()
    return {'path': str(path), 'sha256': 'sha256:' + digest(raw), 'byte_len': len(raw)}


class AdmissionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR'))
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        self.source = self.root / 'source'
        self.source.mkdir()
        self.git('init', '-q')
        self.git('config', 'core.autocrlf', 'false')
        (self.source / 'app.txt').write_bytes(b'fixture\n')
        self.git('add', 'app.txt')
        self.git('-c', 'user.name=Fixture', '-c', 'user.email=fixture@invalid',
                 'commit', '-qm', 'fixture')
        self.evidence = self.root / 'evidence.json'
        self.evidence.write_text('{}', encoding='utf-8')
        self.document = self.root / 'qualification.json'
        raw = (self.source / 'app.txt').read_bytes()
        self.proof = {
            'schema_version': 1, 'passed': True, 'kind': 'verified_foundation_checkpoint',
            'source': str(self.source), 'source_commit': self.git('rev-parse', 'HEAD'),
            'source_tree': self.git('rev-parse', 'HEAD^{tree}'),
            'files': [{'path': 'app.txt', 'mode': '100644',
                       'blob': self.git('rev-parse', 'HEAD:app.txt'), 'bytes': len(raw),
                       'sha256': digest(raw), 'raw_bytes': len(raw),
                       'raw_sha256': digest(raw), 'eol_only_difference': False}],
            'whole_app_accepted': False, 'scope_label': 'Unfinished foundation checkpoint',
            'base_commit': self.git('rev-parse', 'HEAD'), 'delta_paths': [],
            'provenance_pins': [pin(self.evidence)],
        }

    def git(self, *args):
        return subprocess.check_output(['git', '--no-replace-objects', '-C', str(self.source),
                                        *args], stderr=subprocess.PIPE).decode().strip()

    def load_module(self):
        self.assertTrue(MODULE.is_file(), 'qualified-source admission module is missing')
        spec = importlib.util.spec_from_file_location('publication_admission', MODULE)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def admit(self, proof=None, expected=None):
        self.document.write_text(json.dumps(self.proof if proof is None else proof), encoding='utf-8')
        return self.load_module().load_qualification(self.document, expected or pin(self.document))

    def legacy(self):
        proof = copy.deepcopy(self.proof)
        proof.update(kind='legacy_accepted_demo', whole_app_accepted=True,
                     scope_label='Legacy qualification demo; not a new commissioned app',
                     readme_startup_documented=False)
        checks = ['fixture-check-' + str(i) for i in range(17)]
        grade = self.root / 'grade.json'
        grade.write_text(json.dumps({'passed': True, 'status': 'passed',
                                    'failed_check': None, 'checks': checks}), encoding='utf-8')
        proof.update(fresh_grade=pin(grade), fresh_behavior_checks=checks,
                     historical_receipt=pin(self.evidence), historical_state=pin(self.evidence))
        return proof

    def test_legacy_demo_preserves_undocumented_startup_scope(self):
        accepted = self.admit(self.legacy())
        self.assertIs(accepted['whole_app_accepted'], True)
        self.assertIs(accepted['readme_startup_documented'], False)

    def test_wrong_types_unknown_kind_and_scope_inflation_are_refused(self):
        mutations = [('schema_version', True), ('schema_version', 2), ('passed', 1),
                     ('kind', 'new_product'), ('source', 'relative/path'),
                     ('source_commit', 'a' * 39), ('source_tree', 'g' * 40),
                     ('whole_app_accepted', True), ('scope_label', 'Finished app'),
                     ('base_commit', 'a' * 39), ('delta_paths', ['../escape']),
                     ('provenance_pins', []), ('files', []),
                     ('fresh_tests', {'passed': True})]
        for key, value in mutations:
            with self.subTest(key=key, value=value):
                proof = copy.deepcopy(self.proof)
                proof[key] = value
                with self.assertRaises(ValueError):
                    self.admit(proof)
        for key, value in [('whole_app_accepted', False), ('readme_startup_documented', True),
                           ('fresh_behavior_checks', ['too-few']), ('fresh_grade', None),
                           ('historical_receipt', None), ('runtime', None),
                           ('scope_label', 'New commissioned app')]:
            with self.subTest(legacy=key):
                proof = self.legacy()
                proof[key] = value
                with self.assertRaises(ValueError):
                    self.admit(proof)

    def test_malformed_manifest_fields_and_duplicate_paths_are_refused(self):
        for key, value in [('path', '../app.txt'), ('path', '/app.txt'),
                           ('path', 'a\\b'), ('mode', '120000'), ('blob', 'bad'),
                           ('bytes', True), ('sha256', 'sha256:' + 'a' * 64),
                           ('raw_bytes', -1), ('raw_sha256', 'z' * 64),
                           ('eol_only_difference', 0), ('eol_only_difference', True)]:
            with self.subTest(key=key, value=value):
                proof = copy.deepcopy(self.proof)
                proof['files'][0][key] = value
                with self.assertRaises(ValueError):
                    self.admit(proof)
        proof = copy.deepcopy(self.proof)
        proof['files'] *= 2
        with self.assertRaises(ValueError):
            self.admit(proof)

    def test_outer_pin_rejects_wrong_identity_size_digest_and_types(self):
        self.admit()
        expected = pin(self.document)
        for key, value in [('path', str(self.evidence)), ('sha256', 'sha256:' + '0' * 64),
                           ('byte_len', 0), ('byte_len', True), ('sha256', '0' * 64)]:
            with self.subTest(key=key):
                changed = dict(expected, **{key: value})
                with self.assertRaises(ValueError):
                    self.load_module().load_qualification(self.document, changed)

    def test_mutated_missing_and_nested_evidence_are_refused(self):
        self.evidence.write_bytes(b'changed')
        with self.assertRaises(ValueError):
            self.admit()
        self.evidence.unlink()
        with self.assertRaises(ValueError):
            self.admit()
        child = self.root / 'child.bin'
        child.write_bytes(b'child')
        self.evidence.write_text(json.dumps({'pins': [pin(child)]}), encoding='utf-8')
        self.proof['provenance_pins'] = [pin(self.evidence)]
        self.admit()
        child.write_bytes(b'drift')
        with self.assertRaises(ValueError):
            self.admit()

    def test_fresh_legacy_grade_must_actually_report_all_declared_checks_passed(self):
        for key, value in [('passed', False), ('passed', 1), ('status', 'failed'),
                           ('failed_check', 'fixture-check-0'), ('checks', ['too-few'])]:
            with self.subTest(key=key):
                proof = self.legacy()
                grade = Path(proof['fresh_grade']['path'])
                result = json.loads(grade.read_text())
                result[key] = value
                grade.write_text(json.dumps(result), encoding='utf-8')
                proof['fresh_grade'] = pin(grade)
                with self.assertRaises(ValueError):
                    self.admit(proof)

    def test_checkpoint_optional_test_pin_is_verified_without_inventing_a_grade_schema(self):
        self.proof['fresh_tests'] = pin(self.evidence)
        self.admit()
        self.evidence.write_bytes(b'changed')
        with self.assertRaises(ValueError):
            self.admit()

    def test_stale_head_tree_and_delta_claims_are_refused(self):
        for key, value in [('source_commit', '0' * 40), ('source_tree', '0' * 40),
                           ('base_commit', '0' * 40), ('delta_paths', ['app.txt'])]:
            with self.subTest(key=key):
                proof = copy.deepcopy(self.proof)
                proof[key] = value
                with self.assertRaises(ValueError):
                    self.admit(proof)
        self.git('-c', 'user.name=Fixture', '-c', 'user.email=fixture@invalid',
                 'commit', '--allow-empty', '-qm', 'later')
        with self.assertRaises(ValueError):
            self.admit()

    def test_canonical_blob_mode_and_inventory_drift_are_refused(self):
        for key, value in [('blob', '0' * 40), ('mode', '100755'),
                           ('bytes', 999), ('sha256', '0' * 64),
                           ('raw_bytes', 999), ('raw_sha256', '0' * 64)]:
            with self.subTest(key=key):
                proof = copy.deepcopy(self.proof)
                proof['files'][0][key] = value
                with self.assertRaises(ValueError):
                    self.admit(proof)
        proof = copy.deepcopy(self.proof)
        proof['files'].append(dict(proof['files'][0], path='not-in-git.txt'))
        with self.assertRaises(ValueError):
            self.admit(proof)
        (self.source / 'extra.txt').write_bytes(b'extra')
        self.git('add', 'extra.txt')
        self.git('-c', 'user.name=Fixture', '-c', 'user.email=fixture@invalid',
                 'commit', '-qm', 'extra')
        proof = copy.deepcopy(self.proof)
        proof.update(source_commit=self.git('rev-parse', 'HEAD'),
                     source_tree=self.git('rev-parse', 'HEAD^{tree}'), delta_paths=['extra.txt'])
        with self.assertRaises(ValueError):
            self.admit(proof)

    def test_dirty_staged_untracked_and_ignored_source_are_refused(self):
        target = self.source / 'app.txt'
        target.write_bytes(b'dirty\n')
        with self.assertRaises(ValueError):
            self.admit()
        self.git('add', 'app.txt')
        with self.assertRaises(ValueError):
            self.admit()
        self.git('reset', '--hard', '-q', 'HEAD')
        extra = self.source / 'extra.txt'
        extra.write_bytes(b'extra')
        with self.assertRaises(ValueError):
            self.admit()
        (self.source / '.git/info/exclude').write_text('extra.txt\n', encoding='utf-8')
        with self.assertRaises(ValueError):
            self.admit()

    def test_legacy_only_exact_pinned_crlf_difference_is_admitted(self):
        proof = self.legacy()
        target = self.source / 'app.txt'
        raw = b'fixture\r\n'
        target.write_bytes(raw)
        entry = proof['files'][0]
        entry.update(raw_bytes=len(raw), raw_sha256=digest(raw), eol_only_difference=True)
        # Git considers the legacy CRLF checkout clean; admission must still check raw bytes.
        self.git('config', 'core.autocrlf', 'true')
        self.git('add', 'app.txt')
        self.assertEqual(self.admit(proof), proof)
        target.write_bytes(b'fixture\n')
        with self.assertRaises(ValueError):
            self.admit(proof)
        raw = b'changed\r\n'
        target.write_bytes(raw)
        entry.update(raw_bytes=len(raw), raw_sha256=digest(raw))
        self.git('update-index', '--assume-unchanged', 'app.txt')
        with self.assertRaises(ValueError):
            self.admit(proof)

    def test_unmarked_legacy_eol_drift_is_refused_even_if_git_is_clean(self):
        proof = self.legacy()
        self.git('config', 'core.autocrlf', 'true')
        raw = b'fixture\r\n'
        (self.source / 'app.txt').write_bytes(raw)
        proof['files'][0].update(raw_bytes=len(raw), raw_sha256=digest(raw))
        with self.assertRaises(ValueError):
            self.admit(proof)

    def test_source_verification_does_not_invoke_filter_running_git_status(self):
        module = self.load_module()

        def read(source, *args):
            self.assertNotIn(args[0], ('status', 'diff-files'),
                             'cleanliness must not execute configured clean filters')
            return module._git_read(source, *args)

        module.verify_source(self.proof, git_read=read)

    def test_checkpoint_nonempty_delta_and_git_replacements_are_bound_to_real_objects(self):
        original = self.proof['source_commit']
        raw = b'updated fixture\n'
        (self.source / 'app.txt').write_bytes(raw)
        self.git('add', 'app.txt')
        self.git('-c', 'user.name=Fixture', '-c', 'user.email=fixture@invalid',
                 'commit', '-qm', 'delta')
        self.proof.update(source_commit=self.git('rev-parse', 'HEAD'),
                          source_tree=self.git('rev-parse', 'HEAD^{tree}'),
                          base_commit=original, delta_paths=['app.txt'])
        entry = self.proof['files'][0]
        entry.update(blob=self.git('rev-parse', 'HEAD:app.txt'), bytes=len(raw),
                     sha256=digest(raw), raw_bytes=len(raw), raw_sha256=digest(raw))
        self.admit()
        replacement = self.root / 'replacement.txt'
        replacement.write_bytes(b'not the accepted object\n')
        blob = self.git('hash-object', '-w', str(replacement))
        self.git('replace', entry['blob'], blob)
        self.admit()
        self.proof['delta_paths'] = []
        with self.assertRaises(ValueError):
            self.admit()

    def test_checkpoint_is_admitted_without_claiming_whole_app_or_test_execution(self):
        accepted = self.admit()
        self.assertEqual(accepted, self.proof)
        self.assertIs(accepted['whole_app_accepted'], False)
        self.assertNotIn('fresh_tests', accepted)


if __name__ == '__main__':
    unittest.main()
