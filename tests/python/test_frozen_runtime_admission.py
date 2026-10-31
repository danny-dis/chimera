"""Small declared-closure fixtures; no browser execution or runtime qualification."""
import copy
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / 'scripts'), str(ROOT / 'research/factory-bridge')]
from bridge_common import canonical, file_pin
import factory_artifact_acceptance as acceptance
import frozen_check_runtime as frozen


class FrozenRuntimeAdmissionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR'))
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        self.repo = self.root / 'checker-repository'
        copied = ('scripts/frozen_check_runtime.py', 'scripts/frozen_runtime_tree.py',
                  'scripts/task_app_frozen.py', 'scripts/factory_artifact_acceptance.py',
                  'scripts/workflow_artifact.py', 'research/factory-bridge/bridge_common.py',
                  'research/autonomy/evidence_inventory.py')
        for relative in copied:
            target = self.repo / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, target)
        self.python = self.root / 'python'
        self.environment = self.root / 'environment'
        self.browser = self.root / 'browser/chrome.exe'
        self.dependency = self.environment / 'Lib/site-packages/transitive/codec.py'
        files = {self.python / 'python.exe': b'fixture executable',
                 self.python / 'python311.dll': b'fixture DLL',
                 self.python / 'Lib/encodings/__init__.py': b'# fixture encodings\n',
                 self.environment / 'Scripts/python.exe': b'fixture controller',
                 self.dependency: b'x', self.browser: b'fixture browser'}
        for path, raw in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(raw)
        for name in ('playwright', 'psutil'):
            metadata = self.environment / ('Lib/site-packages/' + name + '-1.0.dist-info/METADATA')
            metadata.parent.mkdir()
            metadata.write_text('Metadata-Version: 2.1\nName: ' + name + '\nVersion: 1.0\n', encoding='utf-8')
        (self.repo / 'requirements-grader.lock').write_text('playwright==1.0\npsutil==1.0\n', encoding='utf-8')
        (self.environment / 'pyvenv.cfg').write_text('home = '+str(self.python)+'\ninclude-system-site-packages = false\n', encoding='utf-8')
        self.source = self.root / 'candidate'
        self.source.mkdir()
        self.output = self.root / 'delivery'
        self.document = self.root / 'runtime.json'
        self.enterContext(patch.object(frozen, 'ROOT', self.repo))
        # Only platform metadata is mocked; inventories, pins and package metadata are real.
        self.enterContext(patch.object(frozen.platform, 'system', return_value='Windows'))
        self.manifest = frozen.make_manifest(self.python, self.environment, self.browser)
        self.pin = self.write_manifest(self.manifest)

    def write_manifest(self, value):
        self.document.write_bytes(canonical(value))
        return file_pin(self.document)

    def configuration(self):
        launch = self.manifest['launch']
        argv = [launch['controller'], '-I', '-S', '-B', launch['entrypoint'],
                '--runtime', self.pin['path'], '--runtime-sha256', self.pin['sha256'],
                '--repo', '{artifact}', '--evidence', '{evidence}/app',
                '--nonce', 'a' * 32, '--sqlite-mapping',
                json.dumps({'table': 'tasks', 'id': 'id', 'title': 'title', 'done': 'done'})]
        return {'schema_version': 2, 'allow_eol': [], 'checks': [{
            'id': 'task-app', 'argv': argv, 'timeout_secs': 30, 'runtime': self.pin,
            'pins': [file_pin(launch['controller']), file_pin(launch['entrypoint']), self.pin]}]}

    def assert_runtime_refused(self, value, message=None):
        with self.assertRaisesRegex(ValueError, message or '.'):
            frozen.validate_runtime(self.write_manifest(value), self.source, self.output)
        self.assertFalse(self.output.exists())

    def test_complete_small_tree_and_schema2_command_are_admitted(self):
        self.assertEqual(frozen.validate_runtime(self.pin, self.source, self.output), self.manifest)
        acceptance.validate(self.configuration(), self.source, self.output)
        self.assertFalse(self.output.exists())

    def test_omitted_file_and_directory_inventory_entries_are_refused(self):
        for entry in ('Lib/site-packages/transitive/codec.py', 'Lib/site-packages/transitive'):
            with self.subTest(entry=entry):
                value = copy.deepcopy(self.manifest)
                del value['trees']['environment']['entries'][entry]
                self.assert_runtime_refused(value, 'frozen runtime tree changed')

    def test_added_missing_and_edited_transitive_file_are_refused(self):
        extra = self.dependency.with_name('unapproved.pth')
        for mutation in ('added', 'missing', 'edited'):
            with self.subTest(mutation=mutation):
                self.dependency.write_bytes(b'x')
                extra.unlink(missing_ok=True)
                if mutation == 'added':
                    extra.write_bytes(b'import unapproved\n')
                elif mutation == 'missing':
                    self.dependency.unlink()
                else:
                    self.dependency.write_bytes(b'y')
                with self.assertRaisesRegex(ValueError, 'frozen runtime tree changed'):
                    frozen.validate_runtime(self.pin, self.source, self.output)
        self.assertFalse(self.output.exists())

    def test_missing_or_wrong_tree_roots_are_refused(self):
        for name in sorted(frozen.TREE_NAMES):
            with self.subTest(missing=name):
                value = copy.deepcopy(self.manifest)
                del value['trees'][name]
                self.assert_runtime_refused(value, 'complete runtime trees required')
        for root in (str(self.root / 'absent'), str(self.dependency), None, 7):
            with self.subTest(root=root):
                value = copy.deepcopy(self.manifest)
                value['trees']['environment']['root'] = root
                self.assert_runtime_refused(value)

    def test_alternate_checker_root_with_matching_inventory_is_refused(self):
        alternate = self.root / 'alternate-checkers'
        shutil.copytree(self.repo / 'scripts', alternate)
        value = copy.deepcopy(self.manifest)
        value['trees']['checkers'] = {'root': str(alternate), 'entries': frozen.tree_inventory(alternate)}
        self.assert_runtime_refused(value, 'checker roots changed')

    def test_wrong_or_missing_launch_fields_are_refused(self):
        for name in self.manifest['launch']:
            for mutation in ('omitted', 'wrong'):
                with self.subTest(name=name, mutation=mutation):
                    value = copy.deepcopy(self.manifest)
                    if mutation == 'omitted':
                        del value['launch'][name]
                    else:
                        value['launch'][name] = str(self.dependency)
                    self.assert_runtime_refused(value)

    def test_missing_launch_files_even_with_reinventoried_tree_are_refused(self):
        for name, tree in (('controller', 'environment'), ('entrypoint', 'checkers'),
                           ('app_python', 'python'), ('browser', 'browser')):
            with self.subTest(name=name):
                path = Path(self.manifest['launch'][name])
                raw = path.read_bytes()
                try:
                    path.unlink()
                    value = copy.deepcopy(self.manifest)
                    value['trees'][tree]['entries'] = frozen.tree_inventory(value['trees'][tree]['root'])
                    self.assert_runtime_refused(value, 'path does not exist')
                finally:
                    path.write_bytes(raw)

    def test_runtime_manifest_and_tree_candidate_output_overlaps_are_refused(self):
        for owner in ('source', 'output'):
            for location in (self.document, self.root, self.environment,
                             self.environment / 'Lib/site-packages/candidate'):
                with self.subTest(owner=owner, location=location):
                    source = location if owner == 'source' else self.source
                    output = location if owner == 'output' else self.output
                    with self.assertRaisesRegex(ValueError, 'outside candidate/evidence ownership'):
                        frozen.validate_runtime(self.pin, source, output)
        self.assertFalse(self.output.exists())

    def test_validly_pinned_nonobject_runtime_documents_are_refused(self):
        for value in (None, [], 'opaque', 1, 1.0, True):
            with self.subTest(value=value):
                self.assert_runtime_refused(value, 'invalid frozen runtime document')

    def test_runtime_document_schema_and_container_types_are_strict(self):
        cases = [('schema_version', True), ('schema_version', 1.0), ('schema_version', '1'),
                 ('platform_frozen', 0), ('platform_frozen', None), ('trees', []),
                 ('launch', []), ('host', []), ('packages', []), ('lock', None)]
        for name, malformed in cases:
            with self.subTest(name=name, value=malformed):
                value = copy.deepcopy(self.manifest)
                value[name] = malformed
                self.assert_runtime_refused(value)
        for malformed in (None, [], {'root': str(self.environment), 'entries': []}):
            with self.subTest(tree=malformed):
                value = copy.deepcopy(self.manifest)
                value['trees']['environment'] = malformed
                self.assert_runtime_refused(value)

    def test_tree_file_byte_lengths_reject_boolean_and_float_types(self):
        for malformed in (True, 1.0):
            with self.subTest(byte_len=malformed):
                value = copy.deepcopy(self.manifest)
                entry = value['trees']['environment']['entries']['Lib/site-packages/transitive/codec.py']
                entry['byte_len'] = malformed
                self.assert_runtime_refused(value)

    def test_tree_directory_markers_require_literal_boolean_true(self):
        for malformed in (1, 1.0):
            with self.subTest(directory=malformed):
                value = copy.deepcopy(self.manifest)
                value['trees']['environment']['entries']['Lib']['directory'] = malformed
                self.assert_runtime_refused(value)

    def test_schema2_manifest_and_entrypoint_pins_are_mandatory(self):
        for omitted in (self.document, Path(self.manifest['launch']['entrypoint'])):
            with self.subTest(omitted=omitted):
                config = self.configuration()
                check = config['checks'][0]
                check['pins'] = [pin for pin in check['pins'] if pin['path'] != str(omitted)]
                with self.assertRaisesRegex(ValueError, 'must be pinned'):
                    acceptance.validate(config, self.source, self.output)
        for malformed in ('omitted', None, {}):
            with self.subTest(runtime=malformed):
                config = self.configuration()
                if malformed == 'omitted':
                    del config['checks'][0]['runtime']
                else:
                    config['checks'][0]['runtime'] = malformed
                with self.assertRaises(ValueError):
                    acceptance.validate(config, self.source, self.output)
        self.assertFalse(self.output.exists())

    def test_schema2_opaque_launchers_and_unbound_options_are_refused(self):
        baseline = self.configuration()['checks'][0]['argv']
        controller, entrypoint = baseline[0], baseline[4]
        opaque = ([controller, '-c', 'pass'], [controller, '-m', 'task_app_frozen'],
                  [controller, '-I', '-S', '-B', 'task_app_frozen.py'],
                  [controller, '-X', 'dev', entrypoint], ['cmd.exe', '/c', entrypoint],
                  ['py', '-3.11', entrypoint], [controller, '-I', '-B', entrypoint])
        for prefix in opaque:
            with self.subTest(prefix=prefix):
                config = self.configuration()
                config['checks'][0]['argv'] = prefix + baseline[5:]
                with self.assertRaisesRegex(ValueError, 'exact isolated frozen task checker invocation'):
                    acceptance.validate(config, self.source, self.output)
        for index, replacement in ((6, str(self.root / 'other.json')), (8, 'sha256:' + '0' * 64),
                                   (10, str(self.source)), (12, str(self.output)), (14, 'bad-nonce')):
            with self.subTest(index=index):
                config = self.configuration()
                config['checks'][0]['argv'][index] = replacement
                with self.assertRaises(ValueError):
                    acceptance.validate(config, self.source, self.output)

    def test_schema2_acceptance_scalar_types_are_strict(self):
        for name, malformed in (('schema_version', True), ('schema_version', 2.0),
                                ('allow_eol', {}), ('checks', {})):
            with self.subTest(name=name, value=malformed):
                config = self.configuration()
                config[name] = malformed
                with self.assertRaises(ValueError):
                    acceptance.validate(config, self.source, self.output)
        for name, malformed in (('timeout_secs', True), ('timeout_secs', 30.0),
                                ('argv', 'opaque'), ('pins', {}), ('id', True)):
            with self.subTest(name=name, value=malformed):
                config = self.configuration()
                config['checks'][0][name] = malformed
                with self.assertRaises(ValueError):
                    acceptance.validate(config, self.source, self.output)

    def assert_real_cli_refuses_before_output(self):
        config_path = self.root / 'acceptance.json'
        config_path.write_bytes(canonical(self.configuration()))
        command = [sys.executable, '-I', '-B', str(self.repo / 'scripts/factory_artifact_acceptance.py'),
                   'run', '--config', str(config_path), '--config-sha256', file_pin(config_path)['sha256'],
                   '--output', str(self.output), '--allow-trusted-local']
        process = subprocess.run(command, cwd=self.source, capture_output=True, timeout=30)
        self.assertEqual(process.returncode, 2, process.stderr.decode(errors='replace'))
        self.assertIn(b'frozen runtime tree changed', process.stderr)
        self.assertEqual(process.stdout, b'')
        self.assertFalse(self.output.exists())

    @unittest.skipUnless(sys.platform == 'win32', 'Windows-only production runtime admission')
    def test_real_cli_refuses_missing_transitive_dependency_before_output(self):
        self.dependency.unlink()
        self.assert_real_cli_refuses_before_output()

    @unittest.skipUnless(sys.platform == 'win32', 'Windows-only production runtime admission')
    def test_real_cli_refuses_edited_entrypoint_before_output(self):
        Path(self.manifest['launch']['entrypoint']).write_bytes(b'raise SystemExit(0)\n')
        self.assert_real_cli_refuses_before_output()

    def test_python_environment_home_cannot_point_outside_the_frozen_installation(self):
        for home, site in ((str(self.root/'unfrozen-python'), 'false'),
                           (str(self.python), 'true'), ('relative-python', 'false')):
            with self.subTest(home=home, site=site):
                (self.environment/'pyvenv.cfg').write_text('home = '+home+'\ninclude-system-site-packages = '+site+'\n', encoding='utf-8')
                value=copy.deepcopy(self.manifest)
                value['trees']['environment']['entries']=frozen.tree_inventory(self.environment)
                self.assert_runtime_refused(value)

    def test_manifest_creation_refuses_an_unfrozen_python_home(self):
        (self.environment/'pyvenv.cfg').write_text('home = '+str(self.root/'unfrozen-python')+'\ninclude-system-site-packages = false\n', encoding='utf-8')
        with self.assertRaises(ValueError):
            frozen.make_manifest(self.python,self.environment,self.browser)


if __name__ == '__main__':
    unittest.main()
