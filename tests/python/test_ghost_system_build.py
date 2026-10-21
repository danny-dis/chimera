"""Unit controls for trusted-local Cargo source/artifact binding (synthetic data)."""
import os
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / 'research/factory-bridge'))
sys.path.insert(0, str(ROOT / 'research/system'))
from bridge_common import BridgeError, canonical, file_pin


class ComponentBuildTests(unittest.TestCase):
    def test_unqualified_manifest_cannot_compose_arbitrary_binaries(self):
        from system_contract import REE_HELPERS, validate_manifest
        with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR')) as folder:
            root = Path(folder).resolve()
            def pin(name):
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(b'nonexecuting unit fixture')
                return file_pin(path)
            for name in ('observations', 'source', 'repo'):
                (root / name).mkdir()
            value = {'schema_version': 1, 'timeout_secs': 300, 'python': pin('python.fixture'),
                     'ree': {'script': pin('helpers/ree_runtime_handoff.py'),
                             'helpers': [pin('helpers/' + name) for name in sorted(REE_HELPERS)
                                         if name != 'ree_runtime_handoff.py'],
                             'observations': str(root / 'observations'), 'receipt_sha256': '0' * 64,
                             'approval': pin('approval.json'), 'source_root': str(root / 'source'),
                             'node': pin('node.fixture'), 'probes': pin('probes.json'),
                             'observer': pin('observer.fixture')},
                     'research': {'executable': pin('research.fixture'),
                                  'workload': [pin('workload/' + name) for name in
                                               ('ranker.py', 'evaluator.py', 'protocol.py')],
                                  'baseline': pin('baseline.json'), 'search_space': pin('space.json')},
                     'factory': {'executable': pin('factory.fixture'), 'repo': str(root / 'repo'),
                                 'worker': pin('worker.fixture'), 'worker_args': [],
                                 'worker_files': [], 'worker_timeout_secs': 30}}
            with self.assertRaisesRegex(BridgeError, 'fields|build'):
                validate_manifest(value)

    def test_changed_native_source_is_refused(self):
        from system_build import verify_component_build
        with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR')) as folder:
            root = Path(folder).resolve()
            (root / 'Cargo.toml').write_bytes(b'[workspace]\n')
            (root / 'Cargo.lock').write_bytes(b'version = 4\n')
            crate = root / 'crates/fixture'
            crate.mkdir(parents=True)
            (crate / 'lib.rs').write_bytes(b'// synthetic unit source\n')
            sources = {p.relative_to(root).as_posix(): file_pin(p)['sha256'][7:]
                       for p in [root / 'Cargo.toml', root / 'Cargo.lock', crate / 'lib.rs']}
            binaries, events = {}, []
            for role, name in [('factory', 'ghost-cli'), ('research', 'ghost-research'),
                               ('observer', 'ghost-ree-observe'), ('native', 'ghost-ree-native')]:
                binary = root / (name + '.fixture')
                binary.write_bytes(('NOT EXECUTABLE: ' + name).encode())
                event = {'reason': 'compiler-artifact', 'executable': str(binary),
                         'target': {'name': name, 'kind': ['bin']}, 'profile': {'test': False}}
                binaries[role] = dict(file_pin(binary), compiler_artifact=event)
                events.append(event)
            log = root / 'build.jsonl'
            log.write_bytes(b''.join(canonical(event) + b'\n' for event in events))
            value = {'schema_version': 1, 'state': 'passed', 'passed': True,
                     'source_root': str(root), 'source_before': sources, 'source_after': sources,
                     'build_log': {k: v for k, v in file_pin(log).items() if k != 'byte_len'},
                     'binaries': binaries, 'command': ['cargo', 'build']}
            receipt = root / 'build.json'
            receipt.write_bytes(canonical(value))
            self.assertEqual(set(verify_component_build(receipt, root)), set(binaries))
            # Independently altered binaries and logs cannot reuse the build.
            binary = Path(binaries['factory']['path'])
            original = binary.read_bytes()
            binary.write_bytes(original + b'changed')
            with self.assertRaises(BridgeError):
                verify_component_build(receipt, root)
            binary.write_bytes(original)
            original_log = log.read_bytes()
            log.write_bytes(original_log + b' ')
            with self.assertRaises(BridgeError):
                verify_component_build(receipt, root)
            log.write_bytes(original_log)
            extra = crate / 'unlisted.rs'
            extra.write_bytes(b'// source set addition\n')
            with self.assertRaisesRegex(BridgeError, 'source'):
                verify_component_build(receipt, root)
            extra.unlink()  # Owned disposable unit fixture only.
            self.assertEqual(set(verify_component_build(receipt, root)), set(binaries))
            (crate / 'lib.rs').write_bytes(b'// changed source\n')
            with self.assertRaisesRegex(BridgeError, 'source'):
                verify_component_build(receipt, root)


if __name__ == '__main__':
    unittest.main()
