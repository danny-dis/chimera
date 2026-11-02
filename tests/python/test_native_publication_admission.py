"""Synthetic admission fixtures: NOT native app/model acceptance or publication."""
import copy
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
MODULE = ROOT / 'examples/generated_publication/admission.py'
sys.path.insert(0, str(MODULE.parent))  # Explicit trusted module path under isolated Python.
SPEC = importlib.util.spec_from_file_location('native_publication_admission', MODULE)
ADMISSION = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ADMISSION)


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def pin(path):
    raw = path.read_bytes()
    return {'path': str(path), 'sha256': 'sha256:' + digest(raw), 'byte_len': len(raw)}


class NativeAdmissionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR'))
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        self.source = self.root / 'source'
        self.source.mkdir()
        self.git('init', '-q')
        self.git('config', 'core.autocrlf', 'false')
        raw = b'synthetic admission fixture only\n'
        (self.source / 'app.txt').write_bytes(raw)
        self.git('add', 'app.txt')
        self.git('-c', 'user.name=Fixture', '-c', 'user.email=fixture@invalid',
                 '-c', 'commit.gpgsign=false', 'commit', '-qm', 'synthetic fixture')
        commit = self.git('rev-parse', 'HEAD')
        self.stdout = self.root / 'final.stdout'
        self.stderr = self.root / 'final.stderr'
        self.stdout.write_bytes(b'synthetic stdout, not model evidence\n')
        self.stderr.write_bytes(b'')
        self.state_path = self.root / 'native-state.json'
        self.state = {
            'schema_version': 1, 'accepted': True, 'aborted': None,
            'nodes': {'fixture': {'status': 'accepted'}}, 'contract': {},
            'current_repo': str(self.source), 'current_commit': commit,
            'final_state': {'status': 'accepted', 'repo': str(self.source),
                            'commit': commit, 'run_log': str(self.stdout)},
        }
        self.proof = {
            'schema_version': 1, 'passed': True, 'kind': 'native_accepted_app',
            'source': str(self.source), 'source_commit': commit,
            'source_tree': self.git('rev-parse', 'HEAD^{tree}'),
            'whole_app_accepted': True, 'scope_label': 'Native accepted app (synthetic fixture)',
            'files': [{'path': 'app.txt', 'mode': '100644',
                       'blob': self.git('rev-parse', 'HEAD:app.txt'), 'bytes': len(raw),
                       'sha256': digest(raw), 'raw_bytes': len(raw),
                       'raw_sha256': digest(raw), 'eol_only_difference': False}],
            'native_final_stdout': pin(self.stdout), 'native_final_stderr': pin(self.stderr),
        }
        self.save_state()
        self.document = self.root / 'qualification.json'

    def git(self, *args):
        return subprocess.check_output(['git', '--no-replace-objects', '-C', str(self.source),
                                        *args], stderr=subprocess.PIPE).decode().strip()

    def save_state(self, state=...):
        self.state_path.write_text(json.dumps(self.state if state is ... else state), encoding='utf-8')
        self.proof['native_state'] = pin(self.state_path)

    def admit(self, proof=None):
        proof = self.proof if proof is None else proof
        self.document.write_text(json.dumps(proof), encoding='utf-8')
        return ADMISSION.load_qualification(self.document, pin(self.document))

    def test_native_fixture_is_admitted_without_legacy_grader_or_publication_claim(self):
        self.assertEqual(self.admit(), self.proof)
        for key in ('fresh_grade', 'fresh_behavior_checks', 'historical_receipt',
                    'publication_accepted', 'model_authenticity'):
            self.assertNotIn(key, self.proof)

    def test_native_state_schema_and_acceptance_verdict_are_strict(self):
        for value in (None, [], True, 1, 'accepted'):
            with self.subTest(state=value):
                self.save_state(value)
                with self.assertRaisesRegex(ValueError, 'invalid native state schema'):
                    self.admit()
        cases = [('schema_version', True, 'invalid native state schema'),
                 ('schema_version', 2, 'invalid native state schema'),
                 ('schema_version', '1', 'invalid native state schema'),
                 ('accepted', False, 'native state is not accepted'),
                 ('accepted', 1, 'native state is not accepted'),
                 ('accepted', None, 'native state is not accepted'),
                 ('aborted', False, 'native state is not accepted'),
                 ('aborted', 'reason', 'native state is not accepted'),
                 ('contract', None, 'native state requires contract object'),
                 ('contract', [], 'native state requires contract object')]
        for key, value, message in cases:
            with self.subTest(key=key, value=value):
                state = dict(self.state, **{key: value})
                self.save_state(state)
                with self.assertRaisesRegex(ValueError, message):
                    self.admit()

    def test_every_node_and_final_state_must_be_accepted_objects(self):
        for value in (None, [], {}, {'fixture': None}, {'fixture': True},
                      {'fixture': {}}, {'fixture': {'status': 'failed'}},
                      {'fixture': {'status': 'accepted'}, 'pending': {'status': 'pending'}}):
            with self.subTest(nodes=value):
                self.save_state(dict(self.state, nodes=value))
                with self.assertRaisesRegex(ValueError, 'native nodes are not all accepted'):
                    self.admit()
        for value in (None, [], {}, True, {'status': 'pending'}, {'status': 'failed'}):
            with self.subTest(final_state=value):
                self.save_state(dict(self.state, final_state=value))
                with self.assertRaisesRegex(ValueError, 'native final state is not accepted'):
                    self.admit()

    def test_native_state_source_and_commit_bindings_are_required(self):
        for key, values in (('current_repo', [None, True, 'relative', str(self.root)]),
                            ('current_commit', [None, True, '0' * 40]),
                            ('repo', [None, True, 'relative', str(self.root)]),
                            ('commit', [None, True, '0' * 40])):
            for value in values:
                with self.subTest(key=key, value=value):
                    state = copy.deepcopy(self.state)
                    target = state if key.startswith('current_') else state['final_state']
                    target[key] = value
                    self.save_state(state)
                    with self.assertRaisesRegex(ValueError, 'native state source mismatch'):
                        self.admit()

    def test_native_final_stream_paths_are_bound_to_the_state(self):
        for value in (None, True, 'final.stdout', str(self.stderr)):
            with self.subTest(run_log=value):
                state = copy.deepcopy(self.state)
                state['final_state']['run_log'] = value
                self.save_state(state)
                with self.assertRaisesRegex(ValueError, 'native final stdout path mismatch'):
                    self.admit()
        self.save_state()
        other = self.root / 'other.stderr'
        other.write_bytes(self.stderr.read_bytes())
        proof = dict(self.proof, native_final_stderr=pin(other))
        with self.assertRaisesRegex(ValueError, 'native final stderr path mismatch'):
            self.admit(proof)
        proof = dict(self.proof, native_final_stdout=pin(self.stderr))
        with self.assertRaisesRegex(ValueError, 'native final stdout path mismatch'):
            self.admit(proof)

    @unittest.skipUnless(os.name == 'nt', 'native Windows path representation')
    def test_windows_native_verbatim_locations_preserve_pinned_evidence(self):
        prefix = '//?/'
        fields = ('current_repo', 'repo', 'run_log')
        for selected in (('run_log',), ('current_repo',), ('repo',), fields):
            with self.subTest(native_verbatim_fields=selected):
                state = copy.deepcopy(self.state)
                for key in selected:
                    target = state if key == 'current_repo' else state['final_state']
                    target[key] = str(Path(prefix + Path(target[key]).as_posix()))
                self.save_state(state)
                before, expected = self.state_path.read_bytes(), copy.deepcopy(self.proof)
                try:
                    admitted = self.admit()
                except ValueError as error:
                    self.fail('valid native Windows location rejected: ' + str(error))
                self.assertEqual(admitted, expected)
                self.assertEqual(self.state_path.read_bytes(), before)
                self.assertEqual(self.proof, expected)
        alias = self.root / 'other.stdout'
        os.link(self.stdout, alias)
        for key in fields:
            with self.subTest(wrong_verbatim_location=key):
                state = copy.deepcopy(self.state)
                target = state if key == 'current_repo' else state['final_state']
                wrong = alias if key == 'run_log' else self.root
                target[key] = str(Path(prefix + wrong.as_posix()))
                self.save_state(state)
                message = 'native final stdout path mismatch' if key == 'run_log' else 'native state source mismatch'
                with self.assertRaisesRegex(ValueError, message):
                    self.admit()

    def test_native_required_state_fields_do_not_default_to_acceptance(self):
        errors = {'schema_version': 'invalid native state schema',
                  'accepted': 'native state is not accepted', 'aborted': 'native state is not accepted',
                  'nodes': 'native nodes are not all accepted',
                  'final_state': 'native final state is not accepted',
                  'contract': 'native state requires contract object',
                  'current_repo': 'native state source mismatch',
                  'current_commit': 'native state source mismatch'}
        for key, message in errors.items():
            with self.subTest(missing=key):
                state = copy.deepcopy(self.state)
                del state[key]
                self.save_state(state)
                with self.assertRaisesRegex(ValueError, message):
                    self.admit()

    def test_native_structure_keeps_strict_identity_scope_and_manifest_types(self):
        cases = [('schema_version', True, 'invalid qualification schema or verdict'),
                 ('passed', 1, 'invalid qualification schema or verdict'),
                 ('source', 'relative', 'invalid source identity'),
                 ('source_commit', 'a' * 39, 'invalid source identity'),
                 ('source_tree', True, 'invalid source identity'),
                 ('whole_app_accepted', False, 'whole-app scope mismatch'),
                 ('whole_app_accepted', 1, 'whole-app scope mismatch'),
                 ('scope_label', '', 'missing scope label'),
                 ('scope_label', 'Accepted app', 'native scope mismatch'),
                 ('scope_label', 'Native app', 'native scope mismatch'),
                 ('scope_label', 'Native unaccepted app', 'native scope mismatch'),
                 ('scope_label', 'Native accepted legacy demo', 'native scope mismatch'),
                 ('scope_label', 'Native accepted checkpoint', 'native scope mismatch'),
                 ('files', [], 'missing source manifest')]
        for key, value, message in cases:
            with self.subTest(key=key, value=value):
                with self.assertRaisesRegex(ValueError, message):
                    self.admit(dict(self.proof, **{key: value}))
        for key, value, message in [('bytes', True, 'invalid source digest'),
                                    ('raw_bytes', True, 'invalid source digest'),
                                    ('eol_only_difference', True, 'invalid source entry')]:
            with self.subTest(entry=key):
                proof = copy.deepcopy(self.proof)
                proof['files'][0][key] = value
                with self.assertRaisesRegex(ValueError, message):
                    self.admit(proof)

    def test_all_three_native_pins_are_required_and_type_checked(self):
        for key in ('native_state', 'native_final_stdout', 'native_final_stderr'):
            proof = dict(self.proof)
            del proof[key]
            with self.subTest(missing=key), self.assertRaisesRegex(ValueError, 'invalid evidence pin'):
                self.admit(proof)
            for value in (None, {}, dict(self.proof[key], path='relative'),
                          dict(self.proof[key], byte_len=True),
                          dict(self.proof[key], sha256='sha256:' + 'g' * 64)):
                with self.subTest(pin=key, value=value):
                    with self.assertRaisesRegex(ValueError, 'invalid evidence pin'):
                        self.admit(dict(self.proof, **{key: value}))

    def test_native_state_and_stream_pins_detect_byte_size_hash_and_missing_file_drift(self):
        for key in ('native_state', 'native_final_stdout', 'native_final_stderr'):
            path = Path(self.proof[key]['path'])
            original = path.read_bytes()
            for value in (dict(self.proof[key], byte_len=len(original) + 1),
                          dict(self.proof[key], sha256='sha256:' + '0' * 64)):
                with self.subTest(pin=key, value=value):
                    with self.assertRaisesRegex(ValueError, 'evidence pin changed'):
                        self.admit(dict(self.proof, **{key: value}))
            path.write_bytes(original + b'drift')
            with self.subTest(edited=key), self.assertRaisesRegex(ValueError, 'evidence pin changed'):
                self.admit()
            path.unlink()
            with self.subTest(missing=key), self.assertRaisesRegex(ValueError, 'qualification unavailable'):
                self.admit()
            path.write_bytes(original)

    def test_nested_contract_evidence_is_recursively_verified(self):
        child = self.root / 'nested.bin'
        for suffix in ('.json', '.bin'):
            with self.subTest(state_suffix=suffix):
                child.write_bytes(b'synthetic child')
                self.state_path = self.root / ('native-state' + suffix)
                self.state['contract'] = {'nested': [{'receipt': pin(child)}]}
                self.save_state()
                self.admit()
                child.write_bytes(b'edited child')
                with self.assertRaisesRegex(ValueError, 'evidence pin changed'):
                    self.admit()

    def test_state_json_is_required_even_without_a_json_file_extension(self):
        self.state_path = self.root / 'state.bin'
        self.save_state()
        self.admit()
        self.state_path.write_bytes(b'not JSON')
        self.proof['native_state'] = pin(self.state_path)
        with self.assertRaises(json.JSONDecodeError):
            self.admit()

    def test_native_source_tree_and_complete_manifest_are_verified(self):
        proof = dict(self.proof, source_tree='0' * 40)
        with self.assertRaisesRegex(ValueError, 'source HEAD or tree changed'):
            self.admit(proof)
        proof = copy.deepcopy(self.proof)
        proof['files'].append(dict(proof['files'][0], path='not-in-git.txt'))
        with self.assertRaisesRegex(ValueError, 'canonical source manifest changed'):
            self.admit(proof)
        extra = self.source / 'extra.txt'
        extra.write_bytes(b'extra')
        with self.assertRaisesRegex(ValueError, 'source index changed or working tree has extra files'):
            self.admit()
        (self.source / '.git/info/exclude').write_text('extra.txt\n', encoding='utf-8')
        with self.assertRaisesRegex(ValueError, 'source index changed or working tree has extra files'):
            self.admit()
        self.git('add', '-f', 'extra.txt')
        with self.assertRaisesRegex(ValueError, 'source index changed or working tree has extra files'):
            self.admit()

    def test_assume_unchanged_cannot_hide_source_edits(self):
        self.git('update-index', '--assume-unchanged', 'app.txt')
        (self.source / 'app.txt').write_bytes(b'changed\n')
        self.assertEqual(self.git('status', '--porcelain'), '')
        with self.assertRaisesRegex(ValueError, 'source bytes changed'):
            self.admit()

    def test_native_raw_bytes_must_equal_canonical_bytes_even_when_repinned(self):
        raw = b'synthetic admission fixture only\r\n'
        (self.source / 'app.txt').write_bytes(raw)
        self.proof['files'][0].update(raw_bytes=len(raw), raw_sha256=digest(raw))
        with self.assertRaisesRegex(ValueError, 'source contains unapproved non-EOL drift'):
            self.admit()


if __name__ == '__main__':
    unittest.main()
