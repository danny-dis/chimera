"""Native build/copy binding guards with authored receipt fixtures, not compilation."""
import copy
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT=Path(__file__).resolve().parents[2]
sys.path[:0]=[str(ROOT/'scripts'),str(ROOT/'research/factory-bridge')]
from bridge_common import canonical,file_pin,new_json
import verify_task_app_final as final


class NativeBindingTests(unittest.TestCase):
    def setUp(self):
        import os
        temporary=tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR'))
        self.addCleanup(temporary.cleanup)
        self.root=Path(temporary.name).resolve()
        self.source=self.root/'target/ghost-cli.exe'
        self.source.parent.mkdir()
        self.source.write_bytes(b'authored-compiled-binary')
        self.binary=self.root/'frozen-ghost-cli.exe'
        self.binary.write_bytes(self.source.read_bytes())
        self.cargo=self.root/'cargo.exe'
        self.cargo.write_bytes(b'authored-compiler-placeholder')
        self.event={'reason':'compiler-artifact','target':{'name':'ghost-cli','kind':['bin']},
                    'profile':{'test':False},'executable':str(self.source)}
        self.process_dir=self.root/'process'
        self.process_dir.mkdir()
        self.stdout=self.process_dir/'stdout.bin'
        self.stdout.write_bytes(canonical(self.event)+b'\n')
        (self.process_dir/'stderr.bin').write_bytes(b'')
        self.command=[str(self.cargo),'--config','build.jobs=1','build','--manifest-path',str(ROOT/'Cargo.toml'),
                      '-p','ghost-cli','--bin','ghost-cli','--locked','--offline','--message-format=json']
        self.process={'valid':True,'exit_code':0,'pipes_complete':True,'unknown_effect':False,
                      'timed_out':False,'output_limit_exceeded':False,'command':self.command,
                      'stdout':{k:file_pin(self.stdout)[k] for k in ('sha256','byte_len')},
                      'stderr':{k:file_pin(self.process_dir/'stderr.bin')[k] for k in ('sha256','byte_len')}}
        new_json(self.process_dir/'process.json',self.process)
        self.sources={'Cargo.toml':'a'*64}
        self.receipt={'passed':True,'source_before':self.sources,'source_after':self.sources,
                      'binary':file_pin(self.binary),'source_executable':file_pin(self.source),
                      'process':file_pin(self.process_dir/'process.json'),'build_stdout':file_pin(self.stdout),
                      'compiler_artifact':self.event,'command':self.command}
        self.path=self.root/'receipt.json'
        self.enterContext(patch.object(final,'native_inventory',return_value=self.sources))

    def invoke(self,value):
        self.path.write_bytes(canonical(value))
        return final.native_binding(self.path)

    def test_matching_compiler_artifact_copy_and_streams_are_admitted(self):
        self.assertEqual(self.invoke(self.receipt)['binary'],file_pin(self.binary))

    def test_another_valid_executable_pin_is_not_the_compiler_output(self):
        value=copy.deepcopy(self.receipt)
        value['binary']=file_pin(sys.executable)
        with self.assertRaises(ValueError):self.invoke(value)

    def test_another_pinned_log_is_not_the_captured_stdout(self):
        other=self.root/'other-stdout.bin'
        other.write_bytes(self.stdout.read_bytes())
        value=copy.deepcopy(self.receipt)
        value['build_stdout']=file_pin(other)
        with self.assertRaises(ValueError):self.invoke(value)

    def test_another_successful_process_command_is_not_the_native_build(self):
        process=copy.deepcopy(self.process)
        process['command']=[sys.executable,'-c','pass']
        path=self.root/'other-process.json'
        new_json(path,process)
        value=copy.deepcopy(self.receipt)
        value['process']=file_pin(path)
        with self.assertRaises(ValueError):self.invoke(value)

    def test_process_stream_identity_cannot_disagree_with_build_stdout(self):
        process=copy.deepcopy(self.process)
        process['stdout']['sha256']='sha256:'+'0'*64
        self.process_dir.joinpath('process.json').write_bytes(canonical(process))
        value=copy.deepcopy(self.receipt)
        value['process']=file_pin(self.process_dir/'process.json')
        with self.assertRaises(ValueError):self.invoke(value)

    def test_source_executable_path_must_match_the_compiler_event(self):
        other=self.root/'other-native.exe'
        other.write_bytes(self.source.read_bytes())
        value=copy.deepcopy(self.receipt)
        value['source_executable']=file_pin(other)
        with self.assertRaises(ValueError):self.invoke(value)

    def test_nonobject_receipt_is_a_domain_refusal(self):
        for value in (None,[],True):
            with self.subTest(value=value):
                with self.assertRaises(ValueError):self.invoke(value)


if __name__=='__main__':unittest.main()
