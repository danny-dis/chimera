"""System integration guards; native three-component acceptance is separate."""
import base64
import copy
import importlib
import os
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / 'research/factory-bridge'))
sys.path.insert(0, str(ROOT / 'research/system'))
from bridge_common import BridgeError, canonical, file_pin, sha256


def case(identity='observed-one'):
    return {'id': identity, 'probe_id': identity, 'scope': 'recorded-input-only',
            'input': {'x': 1}, 'exit_code': 0, 'stdout_base64': base64.b64encode(b'1\n').decode(),
            'stderr_base64': ''}


class ContextTests(unittest.TestCase):
    def module(self):
        return importlib.import_module('system_context')

    def exported(self, cases=None):
        raw = b'# Spec: Test\n## Context\nApproved runtime examples JSON: ' + canonical(cases or [case()]) + b'\n'
        return raw, {'spec_sha256': sha256(raw)[7:], 'schema': 'ghost-ree-runtime-handoff-v1',
                     'state': 'ready', 'scope': 'recorded-input-only', 'general_equivalence': False,
                     'builder_executed': False, 'evidence_kind': 'runtime-observation'}

    def test_parses_only_pinned_ready_finite_examples(self):
        raw, binding = self.exported()
        self.assertEqual(self.module().public_cases(raw, binding), [case()])
        for field, value in [('spec_sha256', '0' * 64), ('state', 'started'),
                             ('general_equivalence', True), ('scope', 'all-programs'),
                             ('builder_executed', True), ('evidence_kind', 'static')]:
            with self.subTest(field=field), self.assertRaises(BridgeError):
                self.module().public_cases(raw, dict(binding, **{field: value}))

    def test_rejects_duplicate_or_multiple_example_declarations(self):
        raw, binding = self.exported([case(), case()])
        with self.assertRaises(BridgeError):
            self.module().public_cases(raw, binding)
        raw, binding = self.exported()
        raw += b'Approved runtime examples JSON: []\n'
        binding['spec_sha256'] = sha256(raw)[7:]
        with self.assertRaises(BridgeError):
            self.module().public_cases(raw, binding)

    def test_rejects_invalid_base64_exit_boolean_and_extra_fields(self):
        for row in [dict(case(), stdout_base64='...'), dict(case(), exit_code=True),
                    dict(case(), scope='equivalent'), dict(case(), surprise=True)]:
            with self.subTest(row=row):
                raw, binding = self.exported([row])
                with self.assertRaises(BridgeError):
                    self.module().public_cases(raw, binding)

    def test_benchmark_is_derived_from_exact_public_cases(self):
        rows = [case(), case('observed-two')]
        result = self.module().make_benchmark(rows)
        self.assertEqual(len(result['sources']), 2)
        self.assertEqual(len(result['queries']), 3)
        self.assertEqual(result['queries'][-1]['obligations'], [])
        for source, query, row in zip(result['sources'], result['queries'], rows):
            self.assertIn(canonical(row).decode(), source['text'])
            self.assertEqual(source['digest'], sha256(source['text'].encode()))
            self.assertEqual(query['obligations'][0]['end_byte'], len(source['text'].encode()))

    def test_refuses_example_larger_than_context_instead_of_truncating(self):
        row = dict(case(), stdout_base64=base64.b64encode(b'x' * 600).decode())
        with self.assertRaises(BridgeError):
            self.module().make_benchmark([row])


class SessionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR'))
        self.addCleanup(self.temp.cleanup)
        self.base = Path(self.temp.name).resolve()

    def test_status_never_calls_missing_result_running_or_passed(self):
        module = importlib.import_module('system_pipeline')
        self.assertEqual(module.status_system(self.base)['state'], 'incomplete_preparation')
        (self.base / 'dispatch.json').write_bytes(b'{}')
        self.assertEqual(module.status_system(self.base)['state'], 'unknown_effect')
        self.assertIs(module.status_system(self.base)['accepted'], False)

    def test_invalid_manifest_schema_is_refused_before_dispatch(self):
        module = importlib.import_module('system_contract')
        for value in [{}, {'schema_version': True}, {'schema_version': 2}]:
            with self.subTest(value=value), self.assertRaises(BridgeError):
                module.validate_manifest(value)

    def test_digest_format_is_validated_without_repair(self):
        module = importlib.import_module('system_contract')
        p = self.base / 'input.json'
        p.write_bytes(b'{}')
        for digest in [sha256(b'{}')[7:], sha256(b'{}').upper(), 'sha256:' + 'g' * 64]:
            with self.subTest(digest=digest), self.assertRaises(BridgeError):
                module.pinned_document(p, digest)
        self.assertEqual(module.pinned_document(p, sha256(b'{}'))[0], {})

    def test_input_tree_overlap_is_refused(self):
        module = importlib.import_module('system_contract')
        for a, b in [(self.base, self.base / 'child'), (self.base, self.base)]:
            with self.subTest(a=a, b=b), self.assertRaises(BridgeError):
                module.require_disjoint(a, b)
        module.require_disjoint(self.base / 'a', self.base / 'b')


if __name__ == '__main__':
    unittest.main()
