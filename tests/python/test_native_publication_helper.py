"""Explicitly SYNTHETIC controller artifacts; real local Git, never GitHub proof."""
import hashlib
import importlib.util
import json
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
DIRECTORY = ROOT / 'examples/generated_publication'
sys.path.insert(0, str(DIRECTORY))
spec = importlib.util.spec_from_file_location('helper_fixture',
    ROOT / 'tests/python/test_native_publication_admission.py')
FIXTURE = importlib.util.module_from_spec(spec)
spec.loader.exec_module(FIXTURE)
MODULE = DIRECTORY / 'native_publication_helper.py'
KEYS = ('native_state', 'native_final_stdout', 'native_final_stderr')


def bare(pin):
    return dict(pin, sha256=pin['sha256'].removeprefix('sha256:'))


class NativePublicationHelperTests(unittest.TestCase):
    def setUp(self):
        self.fixture = FIXTURE.NativeAdmissionTests()
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)
        self.attempt = self.fixture.root / 'attempt'
        self.attempt.mkdir()
        proof = self.fixture.proof
        self.request = dict(schema_version=1,
            source=dict(repo=proof['source'].replace('\\', '/'),
                        commit=proof['source_commit'], tree=proof['source_tree']),
            target='zoey-bots/synthetic-helper-fixture', ref_name='refs/heads/main',
            attempt_dir=str(self.attempt),
            readback_path=str(self.attempt / 'readback.json').replace('\\', '/'),
            **{k: bare(proof[k]) for k in KEYS})
        self.path = self.fixture.root / 'request.json'
        self.calls = []

    def helper(self):
        self.assertTrue(MODULE.is_file(), 'trusted native publication helper is missing')
        spec = importlib.util.spec_from_file_location('native_helper_under_test', MODULE)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def save(self):
        self.path.write_text(json.dumps(self.request), encoding='utf-8')
        return hashlib.sha256(self.path.read_bytes()).hexdigest()

    def synthetic_controller(self, command, capture):
        """Transport replacement ONLY: these artifacts are not live API responses."""
        self.calls.append(command)
        capture.mkdir()
        out = self.attempt / 'controller'
        control = out / 'control'
        control.mkdir(parents=True)
        module = self.helper()
        from bridge_common import file_pin
        proof = json.loads((self.attempt / 'qualification.json').read_bytes())
        files = [{k: entry[k] for k in ('path', 'mode', 'blob', 'bytes', 'sha256')}
                 for entry in proof['files']]
        source, commit, tree = (self.request['source'][k] for k in ('repo', 'commit', 'tree'))
        actor = dict(login='zoey-bots', id=292583889)
        common = dict(target=self.request['target'], ref='refs/heads/main',
                      whole_app_accepted=True, scope_label=proof['scope_label'])
        for name in module.CONTROLS:
            (control / name).write_bytes((DIRECTORY / name).read_bytes())
        (control / 'controller-source.py').write_bytes((DIRECTORY / 'run_publication.py').read_bytes())
        (control / 'qualification.json').write_bytes((self.attempt / 'qualification.json').read_bytes())
        def save(path, value):
            path.write_text(json.dumps(value), encoding='utf-8')
        contract = dict(common, schema_version=1, mode='new_project',
            repository_name=self.request['target'].split('/')[1], private=True,
            source_repo=source, source_commit=commit, qualified_source_tree=tree,
            publication_tree=tree, files=files, qualification=file_pin(control / 'qualification.json'))
        save(control / 'contract.json', contract)
        for name in ('prepare.md', 'prepare.md.checks.json', 'publish.md',
                     'publish.md.checks.json', 'plan.json'):
            (control / name).write_bytes(b'explicitly synthetic controller fixture')
        save(out / 'frozen-inputs.json', dict(files={p.relative_to(out).as_posix():
            hashlib.sha256(p.read_bytes()).hexdigest() for p in control.iterdir()},
            factory_path=str(module.FACTORY), factory_sha256=module.FACTORY_SHA))
        (out / 'factory-state').mkdir()
        save(out / 'factory-state/state.json', dict(schema_version=1, accepted=True, aborted=None,
            nodes={stage: dict(status='accepted') for stage in ('prepare', 'publish')},
            final_state=dict(status='accepted')))
        save(out / 'publication-receipt.json', dict(common, factory_worker=True,
            repository_id=12345, published_commit=commit, publication_tree=tree,
            qualified_source_commit=commit, mode='new_project', api_actor=actor,
            git_selected_actor=actor, files=files, force=False, automatic_retry=False))
        clone = out / 'independent-clone-final'
        import subprocess
        subprocess.run(['git', '-c', 'core.autocrlf=false', 'clone', '--no-hardlinks', '--no-local', '--', source, str(clone)],
                       check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=30)
        save(out / 'remote-verified-final.json', dict(common, passed=True, stage='final',
            commit=commit, tree=tree, repository_id=12345, private=True, api_actor=actor,
            file_count=len(files), files=[{k: f[k] for k in ('path', 'sha256', 'blob')} for f in files],
            clean_clone=str(clone), remote_refs={'refs/heads/main': commit},
            main_and_settings_preserved=False))
        report = dict(passed=True, unknown_effect=False, exit_code=0,
            cleanup=dict(owned_tree_stopped=True, returncode=0), source_preserved=True,
            personal_default_preserved=True, output=str(out),
            repository_url='https://github.com/' + self.request['target'],
            ref='refs/heads/main', commit=commit, publication_tree=tree,
            whole_app_accepted=True, scope_label=proof['scope_label'],
            remote_readback=file_pin(out / 'remote-verified-final.json'))
        save(out / 'result.json', report)
        (capture / 'stdout.bin').write_bytes((json.dumps(dict(stage='actual Factory publication launched',
            output=str(out), target=self.request['target'], ref='refs/heads/main')) + '\n' +
            json.dumps(report) + '\n').encode())
        (capture / 'stderr.bin').write_bytes(b'')
        return dict(valid=True, exit_code=0, cleanup=dict(owned_tree_stopped=True, returncode=0))

    def test_publish_maps_only_accepted_synthetic_evidence_and_literal_command(self):
        module = self.helper()
        result = module.execute('publish', self.path, self.save(), runner=self.synthetic_controller)
        q = self.attempt / 'qualification.json'
        self.assertEqual(self.calls, [[sys.executable, '-B', str(DIRECTORY / 'run_publication.py'),
            '--qualification', str(q), '--qualification-sha256', hashlib.sha256(q.read_bytes()).hexdigest(),
            '--name', 'synthetic-helper-fixture', '--authorize-zoey',
            '--output', str(self.attempt / 'controller')]])
        readback = Path(self.request['readback_path']).read_bytes()
        packet = json.loads(readback)
        self.assertEqual(set(packet), {'schema_version', 'passed', 'unknown_effect', 'evidence'})
        self.assertEqual(result, dict(packet, readback=dict(path=self.request['readback_path'],
            sha256=hashlib.sha256(readback).hexdigest(), byte_len=len(readback))))
        self.assertEqual(result['evidence'], dict(source=self.request['source'], target=self.request['target'],
            ref_name='refs/heads/main', published=dict(commit=self.request['source']['commit'],
            tree=self.request['source']['tree']), api_actor_id=292583889, git_actor_id=292583889,
            **{k: True for k in ('source_only', 'source_unchanged', 'controls_unchanged', 'identity_preserved',
                                'defaults_preserved', 'owned_cleanup', 'remote_verified')}))

    def test_default_transport_is_exercised_without_external_dispatch(self):
        from unittest.mock import patch
        module = self.helper()
        self.assertTrue(callable(getattr(module, '_capture', None)), 'default capture missing')
        with patch.object(module, '_capture', self.synthetic_controller):
            self.assertTrue(module.execute('publish', self.path, self.save())['passed'])
        self.assertEqual(len(self.calls), 1)

    def test_owned_capture_normal_timeout_overflow_preserves_bounded_raw_streams(self):
        module = self.helper()
        for name, code, timeout, limit, valid in (
            ('normal', "import sys;print('synthetic');sys.stderr.write('err')", 5, 4096, True),
            ('timeout', "import sys,time;print('before',flush=True);sys.stderr.write('err');sys.stderr.flush();time.sleep(30)", .3, 4096, False),
            ('overflow', "import os,time;os.write(1,b'x'*65536);time.sleep(30)", 5, 1024, False)):
            with self.subTest(case=name):
                output = self.fixture.root / name
                command = [sys.executable, '-I', '-B', '-c', code]
                result = module._capture(command, output, timeout=timeout, limit=limit)
                self.assertIs(result['valid'], valid)
                self.assertTrue(result['cleanup']['owned_tree_stopped'])
                self.assertEqual(result, json.loads((output / 'process.json').read_bytes()))
                self.assertLessEqual((output / 'stdout.bin').stat().st_size, limit)
                self.assertLessEqual((output / 'stderr.bin').stat().st_size, limit)
                self.assertTrue((output / 'stdout.bin').read_bytes())
                if name != 'overflow':
                    self.assertEqual((output / 'stderr.bin').read_bytes(), b'err')

    def cli(self, *arguments):
        import subprocess
        bootstrap = '''import runpy,sys,shlex
blocked={'publication_api','publication_worker','check_publication','run_publication'}
if 'verify' in sys.argv: blocked.update({'native_qualification','task_app_grader.owned_process'})
def audit(event,args):
    bad=(event=='import' and args[0] in blocked) or event.startswith('socket.')
    if event=='subprocess.Popen':
        argv=shlex.split(args[1],posix=False) if isinstance(args[1],str) else args[1]
        bad=argv[0]!='git' or any(x in argv for x in ('push','fetch','clone','ls-remote','credential','commit'))
    if bad:
        print('BLOCKED_EXTERNAL_BOUNDARY',file=sys.stderr)
        raise RuntimeError('forbidden external boundary')
sys.addaudithook(audit)
sys.argv=sys.argv[1:]
runpy.run_path(sys.argv[0],run_name='__main__')
'''
        result = subprocess.run([sys.executable, '-I', '-B', '-c', bootstrap, str(MODULE), *arguments],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=30)
        self.assertNotIn(b'BLOCKED_EXTERNAL_BOUNDARY', result.stderr)
        return result

    def test_isolated_cli_refuses_invalid_request_without_leaks_or_dispatch(self):
        self.helper()
        self.path.write_bytes(b'private-invalid-body-marker')
        result = self.cli('--operation', 'publish', '--request', str(self.path), '--request-sha256', '0' * 64)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(result.stdout, b'')
        self.assertNotIn(b'private-invalid-body-marker', result.stderr)
        self.assertEqual(list(self.attempt.iterdir()), [])

    def reject_mutation(self, mutate):
        self.attempt = self.fixture.root / ('negative-' + str(getattr(self, 'case', 0)))
        self.case = getattr(self, 'case', 0) + 1
        self.attempt.mkdir()
        self.calls.clear()
        self.request.update(attempt_dir=str(self.attempt), readback_path=str(self.attempt / 'readback.json'))
        module = self.helper()
        def runner(command, capture):
            result = self.synthetic_controller(command, capture)
            mutate(self.attempt / 'controller', capture)
            return result
        with self.assertRaises((ValueError, OSError, KeyError, TypeError)):
            module.execute('publish', self.path, self.save(), runner=runner)
        self.assertEqual(len(self.calls), 1)
        self.assertFalse(Path(self.request['readback_path']).exists())
        with self.assertRaises(ValueError):
            module.execute('publish', self.path, self.save(), runner=lambda *a: self.fail('replay'))
        self.assertEqual(len(self.calls), 1)

    def test_malformed_controller_stdout_refuses_even_with_accepted_artifacts(self):
        self.reject_mutation(lambda out, capture: (capture / 'stdout.bin').write_bytes(b'not JSON'))

    def edit_artifact(self, out, name, key, value, *, repin=False):
        path = out / name
        doc = json.loads(path.read_bytes())
        node = doc
        for part in key.split('.')[:-1]:
            node = node[part]
        node[key.split('.')[-1]] = value
        path.write_text(json.dumps(doc), encoding='utf-8')
        if repin:
            from bridge_common import file_pin
            self.edit_artifact(out, 'result.json', 'remote_readback', file_pin(path))
        if name == 'result.json':
            stdout = out.parent / 'capture/stdout.bin'
            stdout.write_bytes(stdout.read_bytes().splitlines()[0] + b'\n' + json.dumps(doc).encode() + b'\n')

    def test_identity_tree_actor_default_and_unknown_mismatches_never_replay(self):
        for name, key, value in (
            ('control/contract.json', 'target', 'zoey-bots/wrong'),
            ('control/contract.json', 'source_commit', '0' * 40),
            ('control/contract.json', 'qualified_source_tree', '0' * 40),
            ('publication-receipt.json', 'git_selected_actor.id', 1),
            ('publication-receipt.json', 'api_actor.login', 'wrong'),
            ('result.json', 'personal_default_preserved', False),
            ('result.json', 'unknown_effect', True),
            ('factory-state/state.json', 'accepted', False),
            ('factory-state/state.json', 'nodes.publish.status', 'failed'),
            ('factory-state/state.json', 'final_state.status', 'failed'),
            ('remote-verified-final.json', 'private', False),
            ('remote-verified-final.json', 'tree', '0' * 40),
            ('remote-verified-final.json', 'api_actor.id', 1),
            ('result.json', 'cleanup.owned_tree_stopped', False)):
            with self.subTest(artifact=name, field=key):
                self.reject_mutation(lambda out, capture: self.edit_artifact(out, name, key, value,
                    repin=name == 'remote-verified-final.json'))

    def test_remote_pin_control_bytes_clone_drift_and_missing_readback_refuse(self):
        for mutate in (
            lambda out, cap: self.edit_artifact(out, 'result.json', 'remote_readback.sha256', 'sha256:' + '0' * 64),
            lambda out, cap: (out / 'control/check_publication.py').write_bytes(b'control drift'),
            lambda out, cap: (out / 'independent-clone-final/app.txt').write_bytes(b'clone drift'),
            lambda out, cap: (out / 'remote-verified-final.json').unlink(),
            lambda out, cap: (out / 'publication-receipt.json').write_bytes(b'{"factory_worker":true,"factory_worker":true}')):
            with self.subTest(mutation=mutate):
                self.reject_mutation(mutate)

    def test_source_and_original_native_evidence_drift_after_controller_refuse(self):
        for path in (self.fixture.source / 'app.txt', self.fixture.stdout):
            before = path.read_bytes()
            with self.subTest(path=path):
                self.reject_mutation(lambda out, cap: path.write_bytes(b'drift'))
                path.write_bytes(before)

    def test_collisions_and_bad_requests_refuse_before_any_dispatch(self):
        module = self.helper()
        for name in ('readback.json', 'qualification.json', 'controller', 'capture'):
            path = self.attempt / name
            path.write_bytes(b'foreign evidence')
            with self.subTest(collision=name), self.assertRaises(ValueError):
                module.execute('publish', self.path, self.save(), runner=lambda *a: self.fail('collision dispatch'))
            self.assertEqual(path.read_bytes(), b'foreign evidence')
            self.assertEqual(list(self.attempt.iterdir()), [path])
            path.unlink()
        for raw in (b'{}', b'{"schema_version":1,"schema_version":1}', b'NaN', b'[]'):
            self.path.write_bytes(raw)
            with self.subTest(request=raw), self.assertRaises(ValueError):
                module.execute('publish', self.path, hashlib.sha256(raw).hexdigest(),
                               runner=lambda *a: self.fail('invalid dispatch'))
            self.assertEqual(list(self.attempt.iterdir()), [])

    def test_capture_failure_is_not_acceptance_or_replay_permission(self):
        module = self.helper()
        def failed(command, capture):
            self.calls.append(command)
            capture.mkdir()
            (capture / 'stdout.bin').write_bytes(b'synthetic partial effect')
            return dict(valid=False, exit_code=0, cleanup=dict(owned_tree_stopped=True))
        with self.assertRaises(ValueError):
            module.execute('publish', self.path, self.save(), runner=failed)
        self.assertEqual(len(self.calls), 1)
        self.assertFalse(Path(self.request['readback_path']).exists())
        self.assertEqual((self.attempt / 'capture/stdout.bin').read_bytes(), b'synthetic partial effect')

    def qualification(self):
        from native_qualification import create_native_qualification
        return bare(create_native_qualification(self.attempt / 'qualification.json',
            source=self.request['source']['repo'], source_commit=self.request['source']['commit'],
            source_tree=self.request['source']['tree'], **{k: self.fixture.proof[k] for k in KEYS}))

    def test_isolated_cli_verify_preserves_literals_and_rejects_pin_drift(self):
        self.helper()
        pin = self.qualification()
        sha = self.save()
        before = {p: p.read_bytes() for p in self.fixture.root.rglob('*') if p.is_file()}
        args = ['--operation', 'verify', '--request', str(self.path), '--request-sha256', sha,
                '--qualification-pin', json.dumps(pin)]
        result = self.cli(*args)
        self.assertEqual((result.returncode, result.stderr), (0, b''))
        self.assertEqual(json.loads(result.stdout), dict(schema_version=1, passed=True,
            operation='verify', source=self.request['source'], qualification=pin))
        self.assertEqual(before, {p: p.read_bytes() for p in self.fixture.root.rglob('*') if p.is_file()})
        args[-1] = json.dumps(dict(pin, sha256='0' * 64))
        refused = self.cli(*args)
        self.assertEqual((refused.returncode, refused.stdout), (1, b''))
        for flags in (args + ['--unknown', 'x'], args[:-2],
                      ['--operation', 'publish', *args[2:]], args + ['--request', str(self.path)]):
            with self.subTest(flags=flags):
                self.assertEqual(self.cli(*flags).returncode, 1)

    def test_isolated_cli_publish_collision_preserves_foreign_output(self):
        sha = self.save()
        readback = Path(self.request['readback_path'])
        readback.write_bytes(b'foreign output')
        result = self.cli('--operation', 'publish', '--request', str(self.path), '--request-sha256', sha)
        self.assertEqual((result.returncode, result.stdout), (1, b''))
        self.assertEqual(readback.read_bytes(), b'foreign output')
        self.assertEqual(list(self.attempt.iterdir()), [readback])

    def test_owned_capture_cleans_real_local_descendant_after_root_exit(self):
        import time
        module = self.helper()
        marker, escaped = self.fixture.root / 'child-started', self.fixture.root / 'escaped'
        child = ("from pathlib import Path;import time;Path(" + repr(str(marker)) +
                 ").write_bytes(b'started');time.sleep(1);Path(" + repr(str(escaped)) + ").write_bytes(b'bad')")
        code = ("import subprocess,sys,time;from pathlib import Path;subprocess.Popen([sys.executable,'-I','-B','-c'," +
                repr(child) + "]);\nfor _ in range(100):\n if Path(" + repr(str(marker)) + ").exists():break\n time.sleep(.02)\nprint('root complete',flush=True)")
        result = module._capture([sys.executable, '-I', '-B', '-c', code], self.fixture.root / 'owned')
        self.assertTrue(result['valid'])
        self.assertTrue(result['cleanup']['owned_tree_stopped'])
        self.assertTrue(marker.exists())
        time.sleep(1.1)
        self.assertFalse(escaped.exists())

    def test_verify_is_read_only_and_never_dispatches(self):
        module = self.helper()
        pin = self.qualification()
        expected = dict(schema_version=1, passed=True, operation='verify',
                        source=self.request['source'], qualification=pin)
        before = {p: p.read_bytes() for p in self.fixture.root.rglob('*') if p.is_file()}
        self.assertEqual(module.execute('verify', self.path, self.save(),
            qualification_pin=pin, runner=lambda *args: self.fail('verify dispatched')), expected)
        before[self.path] = self.path.read_bytes()
        self.assertEqual(before, {p: p.read_bytes() for p in self.fixture.root.rglob('*') if p.is_file()})


    def test_capture_waiter_failure_is_recorded_without_uncaught_thread_error(self):
        from unittest.mock import patch
        import threading
        module = self.helper()
        sys.path.insert(0, str(module.O / 'scripts'))
        from task_app_grader import owned_process
        original_owner = owned_process.OwnedProcess
        def owner_with_wait_failure(*args, **kwargs):
            owner = original_owner(*args, **kwargs)
            original_wait = owner.process.wait
            first = [True]
            def wait(*wait_args, **wait_kwargs):
                if first[0]:
                    first[0] = False
                    raise OSError('synthetic waiter failure')
                return original_wait(*wait_args, **wait_kwargs)
            owner.process.wait = wait
            return owner
        uncaught = []
        with patch.object(owned_process, 'OwnedProcess', owner_with_wait_failure), \
                patch.object(threading, 'excepthook', uncaught.append):
            result = module._capture([sys.executable, '-I', '-B', '-c',
                                      "import time;print('local fixture',flush=True);time.sleep(30)"],
                                     self.fixture.root / 'waiter-failure', timeout=.5)
        self.assertEqual(uncaught, [], 'waiter errors must not escape the capture receipt')
        self.assertIn('OSError', result['errors'])
        self.assertFalse(result['timed_out'])
        self.assertFalse(result['valid'])
        self.assertTrue(result['cleanup']['owned_tree_stopped'])

    def test_process_ownership_import_closure_drift_refuses_without_replay(self):
        from unittest.mock import patch
        module = self.helper()
        copied = self.fixture.root / 'copied-ownership-runtime'
        package = copied / 'scripts/task_app_grader'
        package.mkdir(parents=True)
        names = ('__init__', 'runner', 'api', 'browser', 'evidence', 'protocol', 'service', 'owned_process')
        for name in names:
            (package / (name + '.py')).write_bytes(
                (module.O / 'scripts/task_app_grader' / (name + '.py')).read_bytes())
        bridge = copied / 'research/factory-bridge/bridge_common.py'
        bridge.parent.mkdir(parents=True)
        bridge.write_bytes((module.O / 'research/factory-bridge/bridge_common.py').read_bytes())
        for name in names[:-1]:
            with self.subTest(imported_control=name):
                self.attempt = self.fixture.root / ('import-drift-' + name)
                self.attempt.mkdir()
                self.request.update(attempt_dir=str(self.attempt),
                                    readback_path=str(self.attempt / 'readback.json'))
                self.calls.clear()
                path = package / (name + '.py')
                original = path.read_bytes()
                def runner(command, capture):
                    result = self.synthetic_controller(command, capture)
                    path.write_bytes(original + b'\n# isolated import-control drift fixture\n')
                    return result
                try:
                    with patch.object(module, 'O', copied):
                        with self.assertRaises(ValueError):
                            module.execute('publish', self.path, self.save(), runner=runner)
                        self.assertEqual(len(self.calls), 1)
                        self.assertFalse(Path(self.request['readback_path']).exists())
                        with self.assertRaises(ValueError):
                            module.execute('publish', self.path, self.save(),
                                           runner=lambda *args: self.fail('drift replay'))
                        self.assertEqual(len(self.calls), 1)
                finally:
                    path.write_bytes(original)


if __name__ == '__main__':
    unittest.main()
