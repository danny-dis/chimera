"""Qualification-producer fixtures; no real app/model/publication acceptance."""
import importlib.util
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
DIRECTORY = ROOT / 'examples/generated_publication'
sys.path.insert(0, str(DIRECTORY))
spec = importlib.util.spec_from_file_location('native_admission_fixtures',
    ROOT / 'tests/python/test_native_publication_admission.py')
FIXTURES = importlib.util.module_from_spec(spec)
spec.loader.exec_module(FIXTURES)
MODULE = DIRECTORY / 'native_qualification.py'


class NativeQualificationTests(unittest.TestCase):
    def setUp(self):
        self.fixture = FIXTURES.NativeAdmissionTests()
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)
        self.output = self.fixture.root / 'generated-qualification.json'

    def create(self, **changes):
        self.assertTrue(MODULE.is_file(), 'native qualification producer is missing')
        spec = importlib.util.spec_from_file_location('native_qualification_producer', MODULE)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        proof = self.fixture.proof
        inputs = dict(source=proof['source'], source_commit=proof['source_commit'],
                      source_tree=proof['source_tree'], native_state=proof['native_state'],
                      native_final_stdout=proof['native_final_stdout'],
                      native_final_stderr=proof['native_final_stderr'])
        inputs.update(changes)
        return module.create_native_qualification(self.output, **inputs)

    def test_produces_admissible_qualification_from_exact_source(self):
        before = (self.fixture.source / 'app.txt').read_bytes()
        pin = self.create()
        proof = FIXTURES.ADMISSION.load_qualification(self.output, pin)
        self.assertEqual(proof['kind'], 'native_accepted_app')
        self.assertIs(proof['whole_app_accepted'], True)
        self.assertEqual(proof['files'], self.fixture.proof['files'])
        self.assertEqual(pin, FIXTURES.pin(self.output))
        self.assertEqual((self.fixture.source / 'app.txt').read_bytes(), before)
        self.assertEqual(self.fixture.git('status', '--porcelain'), '')


    def test_rejects_invalid_identity_without_output(self):
        for field in ('source_commit', 'source_tree'):
            for value in (None, True, 'a' * 39, 'A' * 40, 'g' * 40):
                with self.subTest(field=field, value=value):
                    with self.assertRaisesRegex(ValueError, 'exact accepted source'):
                        self.create(**{field: value})
                    self.assertFalse(self.output.exists())
        with self.assertRaisesRegex(ValueError, 'source HEAD or tree changed'):
            self.create(source_tree='0' * 40)
        self.assertFalse(self.output.exists())

    def test_hidden_raw_and_eol_edits_are_not_repinned_as_accepted(self):
        path = self.fixture.source / 'app.txt'
        original = path.read_bytes()
        self.fixture.git('update-index', '--assume-unchanged', 'app.txt')
        for raw in (b'changed bytes\n', original.replace(b'\n', b'\r\n')):
            with self.subTest(raw=raw):
                path.write_bytes(raw)
                self.assertEqual(self.fixture.git('status', '--porcelain'), '')
                with self.assertRaisesRegex(ValueError, 'canonical blobs'):
                    self.create()
                self.assertFalse(self.output.exists())
        path.write_bytes(original)
        self.create()

    def test_untracked_and_ignored_files_are_not_silently_omitted(self):
        extra = self.fixture.source / 'extra.txt'
        extra.write_bytes(b'unapproved extra')
        for ignored in (False, True):
            with self.subTest(ignored=ignored):
                if ignored:
                    (self.fixture.source / '.git/info/exclude').write_text('extra.txt\n', encoding='utf-8')
                with self.assertRaisesRegex(ValueError, 'working tree has extra files'):
                    self.create()
                self.assertFalse(self.output.exists())

    def test_output_collision_and_candidate_owned_output_are_refused(self):
        self.output.write_bytes(b'foreign preserved evidence')
        with self.assertRaises(FileExistsError):
            self.create()
        self.assertEqual(self.output.read_bytes(), b'foreign preserved evidence')
        self.output = self.fixture.source / 'qualification.json'
        with self.assertRaisesRegex(ValueError, 'outside accepted source'):
            self.create()
        self.assertFalse(self.output.exists())

    def test_rejected_native_verdict_is_retained_but_not_admitted(self):
        self.fixture.state['accepted'] = False
        self.fixture.save_state()
        with self.assertRaisesRegex(ValueError, 'native state is not accepted'):
            self.create()
        original = self.output.read_bytes()
        self.fixture.state['accepted'] = True
        self.fixture.save_state()
        with self.assertRaises(FileExistsError):
            self.create()
        self.assertEqual(self.output.read_bytes(), original)

    def test_changed_nested_evidence_in_non_json_native_state_is_rejected(self):
        child = self.fixture.root / 'nested.bin'
        child.write_bytes(b'original')
        self.fixture.state['contract'] = {'receipt': FIXTURES.pin(child)}
        self.fixture.state_path = self.fixture.root / 'native-state.bin'
        self.fixture.save_state()
        child.write_bytes(b'changed')
        with self.assertRaisesRegex(ValueError, 'evidence pin changed'):
            self.create()
        self.assertTrue(self.output.is_file())

    def test_final_stream_byte_drift_does_not_get_new_pins(self):
        for index, path in enumerate((self.fixture.stdout, self.fixture.stderr)):
            with self.subTest(path=path.name):
                original = path.read_bytes()
                path.write_bytes(original + b'changed')
                self.output = self.fixture.root / ('rejected-' + str(index) + '.json')
                with self.assertRaisesRegex(ValueError, 'evidence pin changed'):
                    self.create()
                path.write_bytes(original)


if __name__ == '__main__':
    unittest.main()
