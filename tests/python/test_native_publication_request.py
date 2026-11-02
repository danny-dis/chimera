"""Synthetic real-Git request fixtures; NOT app/model/GitHub acceptance."""
import hashlib
import importlib.util
import json
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
DIRECTORY = ROOT / 'examples/generated_publication'
sys.path.insert(0, str(DIRECTORY))
spec = importlib.util.spec_from_file_location('request_fixtures',
    ROOT / 'tests/python/test_native_publication_admission.py')
FIXTURES = importlib.util.module_from_spec(spec)
spec.loader.exec_module(FIXTURES)
MODULE = DIRECTORY / 'native_publication_request.py'
KEYS = ('native_state', 'native_final_stdout', 'native_final_stderr')


def bare(pin):
    return dict(pin, sha256=pin['sha256'].removeprefix('sha256:'))


class NativePublicationRequestTests(unittest.TestCase):
    def setUp(self):
        self.fixture = FIXTURES.NativeAdmissionTests()
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)
        self.attempt = self.fixture.root / 'attempt'
        self.attempt.mkdir()
        self.readback = self.attempt / 'readback.json'
        self.readback.write_bytes(b'synthetic retained publication readback; not live proof')
        from native_qualification import create_native_qualification
        proof = self.fixture.proof
        self.qpin = bare(create_native_qualification(self.attempt / 'qualification.json',
            source=proof['source'], source_commit=proof['source_commit'],
            source_tree=proof['source_tree'], **{k: proof[k] for k in KEYS}))
        self.request = dict(schema_version=1,
            source=dict(repo=proof['source'].replace('\\', '/'),
                        commit=proof['source_commit'], tree=proof['source_tree']),
            target='zoey-bots/synthetic-request-fixture', ref_name='refs/heads/main',
            attempt_dir=str(self.attempt), readback_path=str(self.readback).replace('\\', '/'),
            **{k: bare(proof[k]) for k in KEYS})
        self.path = self.fixture.root / 'request.json'
        self.save()

    def save(self, raw=None):
        self.path.write_bytes(json.dumps(self.request).encode() if raw is None else raw)
        return hashlib.sha256(self.path.read_bytes()).hexdigest()

    def adapter(self):
        self.assertTrue(MODULE.is_file(), 'native publication request adapter is missing')
        spec = importlib.util.spec_from_file_location('request_adapter', MODULE)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def test_local_verify_consumes_native_qualification_without_writes(self):
        module = self.adapter()
        paths = [self.path, self.readback, Path(self.qpin['path']),
                 self.fixture.source / 'app.txt']
        before = {p: p.read_bytes() for p in paths}
        admitted = module.read_request(self.path, self.save())
        self.assertEqual(admitted, self.request)
        self.assertEqual(module.verify_request(admitted, self.qpin),
            dict(schema_version=1, passed=True, operation='verify',
                 source=self.request['source'], qualification=self.qpin))
        self.assertEqual(before, {p: p.read_bytes() for p in paths})

    def test_request_digest_format_and_bytes_are_checked_before_json(self):
        module = self.adapter()
        for value in (None, True, 1, 'A' * 64, 'sha256:' + 'a' * 64, 'a' * 63):
            with self.subTest(digest=value), self.assertRaisesRegex(ValueError, 'request digest'):
                module.read_request(self.path, value)
        self.save(b'not JSON: sensitive-body-marker')
        with self.assertRaisesRegex(ValueError, 'request digest'):
            module.read_request(self.path, '0' * 64)

    def test_request_schema_target_ref_and_exact_leaf_types_are_strict(self):
        import copy
        module = self.adapter()
        cases = [('schema_version', True), ('schema_version', 1.0), ('schema_version', 2),
                 ('source', []), ('target', 'other/synthetic'), ('target', 'zoey-bots/-bad'),
                 ('target', 'zoey-bots/' + 'x' * 101), ('ref_name', 'refs/heads/other'),
                 ('attempt_dir', None), ('readback_path', True), ('unknown', 1)]
        original = copy.deepcopy(self.request)
        for key, value in cases:
            with self.subTest(field=key, value=value):
                self.request = dict(original, **{key: value})
                with self.assertRaises(ValueError):
                    module.read_request(self.path, self.save())
        for key in original:
            with self.subTest(missing=key):
                self.request = dict(original)
                del self.request[key]
                with self.assertRaises(ValueError):
                    module.read_request(self.path, self.save())
        for field, values in [('repo', ['relative', True]), ('commit', ['A' * 40, True]),
                              ('tree', ['0' * 39, None]), ('extra', [1])]:
            for value in values:
                with self.subTest(source_field=field, value=value):
                    self.request = copy.deepcopy(original)
                    self.request['source'][field] = value
                    with self.assertRaises(ValueError):
                        module.read_request(self.path, self.save())

    def test_request_json_duplicates_nonfinite_and_size_are_refused(self):
        module = self.adapter()
        raw = self.path.read_bytes()
        cases = [b'null', b'[]', raw + b' {}', b'{"schema_version":1,"schema_version":1}',
                 raw.replace(b'"schema_version": 1', b'"schema_version": NaN'),
                 raw.replace(b'"schema_version": 1', b'"schema_version": Infinity'),
                 b' ' * (64 * 1024 + 1)]
        for data in cases:
            with self.subTest(raw_prefix=data[:40]), self.assertRaises(ValueError):
                module.read_request(self.path, self.save(data))

    def test_request_pins_require_exact_native_types_and_original_bytes(self):
        import copy
        module = self.adapter()
        original = copy.deepcopy(self.request)
        for key in KEYS:
            for field, value in [('byte_len', True), ('byte_len', 0.0), ('byte_len', -1),
                                 ('byte_len', 512 * 1024 * 1024 + 1),
                                 ('sha256', 'sha256:' + 'a' * 64), ('sha256', 'A' * 64),
                                 ('path', 'relative'), ('extra', 1), ('sha256', '0' * 64)]:
                with self.subTest(pin=key, field=field, value=value):
                    self.request = copy.deepcopy(original)
                    self.request[key][field] = value
                    with self.assertRaises(ValueError):
                        module.read_request(self.path, self.save())
        self.request = original
        for key in KEYS:
            target = Path(original[key]['path'])
            data = target.read_bytes()
            target.write_bytes(data + b'drift')
            with self.subTest(drift=key), self.assertRaises(ValueError):
                module.read_request(self.path, self.save())
            target.write_bytes(data)

    def test_candidate_owned_metadata_and_nonfixed_readback_are_refused(self):
        module = self.adapter()
        original = dict(self.request)
        for key, value in [('attempt_dir', str(self.fixture.source)),
                           ('attempt_dir', str(self.attempt / 'missing')),
                           ('attempt_dir', str(self.path)),
                           ('readback_path', str(self.fixture.source / 'readback.json')),
                           ('readback_path', str(self.attempt / 'other.json')),
                           ('readback_path', str(self.attempt / 'nested/readback.json')),
                           ('attempt_dir', str(self.attempt) + '/./')]:
            with self.subTest(field=key, value=value):
                self.request = dict(original, **{key: value})
                with self.assertRaises(ValueError):
                    module.read_request(self.path, self.save())
        self.request = original
        self.path = self.fixture.source / 'request.json'
        with self.assertRaises(ValueError):
            module.read_request(self.path, self.save())

    def refused(self, module, request=None, pin=None):
        paths = [self.path, self.readback, Path(self.qpin['path']),
                 self.fixture.source / 'app.txt']
        before = {p: p.read_bytes() for p in paths}
        names = set(self.fixture.root.rglob('*'))
        with self.assertRaises(ValueError):
            module.verify_request(self.request if request is None else request,
                                  self.qpin if pin is None else pin)
        self.assertEqual(before, {p: p.read_bytes() for p in paths})
        self.assertEqual(names, set(self.fixture.root.rglob('*')))

    def test_verify_requires_fixed_exact_external_native_qualification_pin(self):
        module = self.adapter()
        for change in [dict(byte_len=True), dict(byte_len=1.0), dict(byte_len=-1),
                       dict(byte_len=512 * 1024 * 1024 + 1), dict(extra=1),
                       dict(sha256='sha256:' + self.qpin['sha256']), dict(sha256='A' * 64)]:
            with self.subTest(change=change):
                self.refused(module, pin=dict(self.qpin, **change))
        other = self.fixture.root / 'other-qualification.json'
        other.write_bytes(Path(self.qpin['path']).read_bytes())
        self.refused(module, pin=bare(FIXTURES.pin(other)))
        path = Path(self.qpin['path'])
        path.write_bytes(path.read_bytes() + b' ')
        self.refused(module)

    def test_verify_binds_request_identity_and_original_three_evidence_pins(self):
        import copy
        module = self.adapter()
        for key, value in [('repo', str(self.fixture.root)), ('commit', '0' * 40),
                           ('tree', '0' * 40)]:
            request = copy.deepcopy(self.request)
            request['source'][key] = value
            with self.subTest(identity=key):
                self.refused(module, request=request)
        for key in KEYS:
            other = self.fixture.root / ('copy-' + key)
            other.write_bytes(Path(self.request[key]['path']).read_bytes())
            request = copy.deepcopy(self.request)
            request[key] = bare(FIXTURES.pin(other))
            with self.subTest(evidence=key):
                self.refused(module, request=request)
        self.refused(module, request=dict(self.request, ref_name='refs/heads/unsupported'))

    def test_verify_detects_state_stream_nested_and_hidden_source_drift_without_repins(self):
        module = self.adapter()
        for key in KEYS:
            path = Path(self.request[key]['path'])
            original = path.read_bytes()
            path.write_bytes(original + b'drift')
            with self.subTest(drift=key):
                self.refused(module)
            path.write_bytes(original)
        self.fixture.git('update-index', '--assume-unchanged', 'app.txt')
        app = self.fixture.source / 'app.txt'
        original = app.read_bytes()
        app.write_bytes(b'hidden changed synthetic app\n')
        self.assertEqual(self.fixture.git('status', '--porcelain'), '')
        self.refused(module)
        app.write_bytes(original)
        child = self.fixture.root / 'nested.bin'
        child.write_bytes(b'synthetic nested evidence')
        self.fixture.state['contract'] = {'nested': FIXTURES.pin(child)}
        self.fixture.state_path = self.fixture.root / 'native-state.bin'
        self.fixture.save_state()
        self.request['native_state'] = bare(self.fixture.proof['native_state'])
        proof = dict(json.loads(Path(self.qpin['path']).read_bytes()),
                     native_state=self.fixture.proof['native_state'])
        Path(self.qpin['path']).write_text(json.dumps(proof), encoding='utf-8')
        self.qpin = bare(FIXTURES.pin(Path(self.qpin['path'])))
        module.verify_request(self.request, self.qpin)
        child.write_bytes(b'changed nested evidence')
        self.refused(module)

    def test_verify_detects_index_and_ignored_extra_files(self):
        module = self.adapter()
        extra = self.fixture.source / 'extra.txt'
        extra.write_bytes(b'synthetic unapproved extra')
        self.refused(module)
        (self.fixture.source / '.git/info/exclude').write_text('extra.txt\n', encoding='utf-8')
        self.refused(module)
        self.fixture.git('add', '-f', 'extra.txt')
        extra.unlink()
        self.refused(module)

    def test_verify_refuses_malformed_and_non_native_qualification_scope(self):
        module = self.adapter()
        path = Path(self.qpin['path'])
        proof = json.loads(path.read_bytes())
        checkpoint = dict(proof, kind='verified_foundation_checkpoint', whole_app_accepted=False,
                          scope_label='unfinished synthetic checkpoint',
                          base_commit=proof['source_commit'], delta_paths=[],
                          provenance_pins=[proof['native_state']])
        grade = self.fixture.root / 'legacy-grade.json'
        checks = ['synthetic-' + str(i) for i in range(17)]
        grade.write_text(json.dumps(dict(passed=True, status='passed', failed_check=None,
                                         checks=checks)), encoding='utf-8')
        legacy = dict(proof, kind='legacy_accepted_demo', scope_label='synthetic legacy demo',
                      readme_startup_documented=False, fresh_behavior_checks=checks,
                      historical_receipt=proof['native_state'], historical_state=proof['native_state'],
                      fresh_grade=FIXTURES.pin(grade))
        for document in (b'[]', b'not JSON', json.dumps(checkpoint).encode(),
                         json.dumps(legacy).encode()):
            path.write_bytes(document)
            self.qpin = bare(FIXTURES.pin(path))
            self.refused(module)

    def test_real_windows_junctions_refuse_redirected_metadata(self):
        import os
        import subprocess
        self.assertEqual(os.name, 'nt', 'this acceptance fixture requires native Windows')
        module = self.adapter()
        link = self.fixture.root / 'junction'
        subprocess.run(['cmd.exe', '/d', '/c', 'mklink', '/J', str(link), str(self.attempt)],
                       check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=10)
        self.addCleanup(os.rmdir, link)
        raw = self.path.read_bytes()
        (self.attempt / 'redirected-request.json').write_bytes(raw)
        with self.assertRaisesRegex(ValueError, 'link/reparse'):
            module.read_request(link / 'redirected-request.json', hashlib.sha256(raw).hexdigest())
        self.refused(module, request=dict(self.request, attempt_dir=str(link),
                                         readback_path=str(link / 'readback.json')))
        self.refused(module, pin=dict(self.qpin, path=str(link / 'qualification.json')))
        for key in KEYS:
            other = self.attempt / key
            other.write_bytes(Path(self.request[key]['path']).read_bytes())
            request = dict(self.request, **{key: dict(self.request[key], path=str(link / key))})
            with self.subTest(redirected=key):
                self.refused(module, request=request)

    def test_native_verbatim_final_run_log_is_consumed_without_wire_normalization(self):
        module = self.adapter()
        self.fixture.state['final_state']['run_log'] = '\\\\?\\' + str(self.fixture.stdout)
        self.fixture.save_state()
        self.request['native_state'] = bare(self.fixture.proof['native_state'])
        path = Path(self.qpin['path'])
        proof = dict(json.loads(path.read_bytes()), native_state=self.fixture.proof['native_state'])
        path.write_text(json.dumps(proof), encoding='utf-8')
        self.qpin = bare(FIXTURES.pin(path))
        self.save()
        before = {p: p.read_bytes() for p in (self.path, path, self.readback, self.fixture.state_path)}
        result = module.verify_request(module.read_request(self.path,
            hashlib.sha256(self.path.read_bytes()).hexdigest()), self.qpin)
        self.assertEqual(result['source'], self.request['source'])
        self.assertEqual(before, {p: p.read_bytes() for p in before})

    def test_actual_isolated_cli_only_verifies_and_sanitizes_errors(self):
        import os
        sys.path.insert(0, 'C:/Users/pc/Documents/projects/ghost-autonomy/scripts')
        from task_app_grader.owned_process import OwnedProcess
        args = ['--request', str(self.path), '--request-sha256', self.save(),
                '--qualification-pin', json.dumps(self.qpin)]
        allowed = {'PATH', 'SYSTEMROOT', 'WINDIR', 'COMSPEC', 'HOME', 'USERPROFILE', 'LOCALAPPDATA'}
        env = {k: v for k, v in os.environ.items() if k.upper() in allowed}
        wrong_hash = [*args[:3], '0' * 64, *args[4:]]
        malformed_pin = [*args[:5], '{"sensitive-body-marker":']
        before = {p: p.read_bytes() for p in (self.path, self.readback, Path(self.qpin['path']))}
        for supplied in (args, args + ['--operation', 'publish'], wrong_hash, malformed_pin):
            owner = OwnedProcess([sys.executable, '-I', '-B', str(MODULE), *supplied],
                                 self.fixture.root, env=env)
            try:
                out, err = owner.process.communicate(timeout=30)
                code = owner.process.returncode
            finally:
                self.assertTrue(owner.stop()['owned_tree_stopped'])
            self.assertEqual(before, {p: p.read_bytes() for p in before})
            if supplied == args:
                self.assertEqual(code, 0, err)
                self.assertEqual(json.loads(out), dict(schema_version=1, passed=True,
                    operation='verify', source=self.request['source'], qualification=self.qpin))
                self.assertEqual(len(out.splitlines()), 1)
                self.assertEqual(err, b'')
            else:
                self.assertNotEqual(code, 0)
                self.assertEqual(out, b'')
                self.assertNotIn(b'Traceback', err)
                self.assertNotIn(b'sensitive-body-marker', err)


if __name__ == '__main__':
    unittest.main()
