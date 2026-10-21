"""Synthetic build-receipt refusal tests; these do not certify a Cargo build."""
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'scripts'))
import verify_ree_native as q


class NativeBuildBinding(unittest.TestCase):
    def setUp(self):
        self.directory=tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root=Path(self.directory.name)
        self.binary=self.root/'native.exe'
        self.binary.write_bytes(b'synthetic original build bytes')
        package=q.ROOT/'crates/ghost-ree'
        self.event={'reason':'compiler-artifact','package_id':'path+'+package.as_uri()+'#0.1.0',
            'manifest_path':str(package/'Cargo.toml'),
            'target':{'name':'ghost-ree-native','kind':['bin'],'crate_types':['bin'],
                      'src_path':str(package/'src/bin/ghost-ree-native.rs')},
            'profile':{'test':False},'executable':str(self.binary)}
        self.log=self.root/'build.log'
        self.receipt=self.root/'build.json'
        self.sources={'synthetic-source':'a'*64}
        self.original_digest=q.digest(self.binary)
        self.save()
        self.source_patch=patch.object(q,'source_inventory',return_value=self.sources)
        self.source_patch.start()
        self.addCleanup(self.source_patch.stop)

    def save(self,include_binary=True):
        self.log.write_text(json.dumps(self.event)+'\n'+json.dumps({'reason':'build-finished','success':True})+'\n')
        receipt={'state':'passed','exit_code':0,'source_before':self.sources,'source_after':self.sources,
                 'log':str(self.log),'log_sha256':q.digest(self.log)}
        if include_binary:
            receipt['built_executables']=[{'path':str(self.binary),'sha256':self.original_digest,
                'package_id':self.event['package_id'],'manifest_path':self.event['manifest_path'],
                'target':self.event['target'],'profile':self.event['profile']}]
        self.receipt.write_text(json.dumps(receipt))

    def test_original_synthetic_build_binding_is_admitted(self):
        q.validate_build(self.receipt,self.binary)

    def test_replaced_executable_at_same_path_is_refused(self):
        self.binary.write_bytes(b'replacement at the same pathname')
        with self.assertRaises(RuntimeError):
            q.validate_build(self.receipt,self.binary)

    def test_missing_build_time_binary_digest_is_refused(self):
        self.save(include_binary=False)
        with self.assertRaises(RuntimeError):
            q.validate_build(self.receipt,self.binary)

    def test_wrong_binary_source_package_and_test_profile_are_refused(self):
        for field in ('source','manifest','package','test','kind'):
            original=json.loads(json.dumps(self.event))
            if field=='source':self.event['target']['src_path']=str(q.ROOT/'crates/ghost-ree/src/artifact.rs')
            elif field=='manifest':self.event['manifest_path']=str(q.ROOT/'crates/ghost-process/Cargo.toml')
            elif field=='package':self.event['package_id']='path+'+(q.ROOT/'crates/ghost-process').as_uri()+'#0.1.0'
            elif field=='test':self.event['profile']['test']=True
            else:self.event['target']['kind']=['lib']
            self.save()
            with self.subTest(field=field),self.assertRaises(RuntimeError):
                q.validate_build(self.receipt,self.binary)
            self.event=original


if __name__=='__main__':
    unittest.main()
