"""Synthetic guard tests; these never qualify a build or invoke REA."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
import ree_qualification_support as support
from verify_ree import digest

class ExpansionGuards(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        (self.root / '.agent-work/ree').mkdir(parents=True)

    def test_output_must_be_fresh_and_below_ignored_work_root_before_writes(self):
        for output in [self.root / 'examples/ree/search-app/new', self.root, self.root / 'outside']:
            with self.assertRaises(RuntimeError):
                support.qualification_output(self.root, output)
            self.assertFalse((self.root / 'examples').exists())
        output = self.root / '.agent-work/ree/fresh'
        self.assertEqual(support.qualification_output(self.root, output), output.resolve())
        self.assertFalse(output.exists())
        output.mkdir()
        with self.assertRaises(RuntimeError): support.qualification_output(self.root, output)

    def test_timeout_output_and_failure_marker_survive(self):
        stdout = self.root / 'step.stdout'; stderr = self.root / 'step.stderr'
        error = subprocess.TimeoutExpired(['synthetic-not-executed'], 1, output=b'partial-out', stderr=b'partial-err')
        with mock.patch.object(support.subprocess, 'run', side_effect=error):
            with self.assertRaises(subprocess.TimeoutExpired):
                support.capture_run(['synthetic-not-executed'], stdout, stderr, cwd=self.root, timeout=1)
        self.assertEqual(stdout.read_bytes(), b'partial-out')
        self.assertEqual(stderr.read_bytes(), b'partial-err')
        self.assertEqual(json.loads(stdout.with_suffix('.timeout.json').read_text())['status'], 'timed_out')

    def test_server_binary_must_match_the_build_time_digest(self):
        source = self.root / 'crates/ghost-server/src/main.rs'; source.parent.mkdir(parents=True); source.write_text('// synthetic')
        binary = self.root / 'target/debug/ghost-server.exe'; binary.parent.mkdir(parents=True); binary.write_bytes(b'synthetic-not-executable')
        artifact = {'reason':'compiler-artifact','target':{'name':'ghost-server','src_path':str(source)},'executable':str(binary)}
        receipt = self.root / 'build.json'
        log = receipt.with_suffix('.cargo.stdout')
        log.write_text(json.dumps(artifact)+'\n'+json.dumps({'reason':'build-finished','success':True})+'\n')
        value = {'server_artifact':artifact,'server_binary_sha256':digest(binary),'cargo_stdout_sha256':digest(log)}
        support.require_server_binary(self.root, binary, receipt, value)
        binary.write_bytes(b'replaced-synthetic-not-executable')
        with self.assertRaises(RuntimeError): support.require_server_binary(self.root,binary,receipt,value)
        value.pop('server_binary_sha256')
        with self.assertRaises(RuntimeError): support.require_server_binary(self.root,binary,receipt,value)

class BuildReceiptServerBinding(unittest.TestCase):
    def test_build_receipt_records_both_real_artifact_file_hashes(self):
        # Fake compiler messages are a unit fixture only, never a build receipt
        # used by the live qualifier. No compiler or synthetic binary is run.
        import build_ree_factory as build
        import os
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / 'scripts').mkdir()
            (root / 'Cargo.toml').write_text('synthetic')
            (root / 'Cargo.lock').write_text('synthetic')
            output = root / '.agent-work/ree'
            output.mkdir(parents=True)
            messages = []
            for name in ['ghost-cli', 'ghost-server']:
                source = root / f'crates/{name}/src/main.rs'
                source.parent.mkdir(parents=True)
                source.write_text('// synthetic')
                binary = root / ('target/debug/' + name + ('.exe' if os.name == 'nt' else ''))
                binary.parent.mkdir(parents=True, exist_ok=True)
                binary.write_bytes(('synthetic ' + name).encode())
                messages.append({'reason':'compiler-artifact', 'target':{'name':name,'src_path':str(source)}, 'executable':str(binary)})
            messages.append({'reason':'build-finished','success':True})
            result = subprocess.CompletedProcess(build.COMMAND, 0, stdout=('\n'.join(json.dumps(m) for m in messages)+'\n').encode(), stderr=b'')
            receipt = output / 'synthetic-test-only.json'
            with mock.patch.object(build, '__file__', str(root / 'scripts/build_ree_factory.py')), mock.patch.object(build.subprocess, 'run', return_value=result), mock.patch.object(sys, 'argv', ['build_ree_factory.py','--receipt',str(receipt)]):
                build.main()
            recorded = json.loads(receipt.read_text())
            self.assertEqual(recorded['server_binary_sha256'], digest(Path(messages[1]['executable'])))
            self.assertEqual(recorded['server_artifact'], messages[1])
            self.assertEqual(recorded['binary_sha256'], digest(Path(messages[0]['executable'])))

if __name__ == '__main__': unittest.main()
