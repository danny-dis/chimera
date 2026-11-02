"""Real disposable Git regressions for canonical payload/history guards."""
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import types
import unittest

BASE=Path(__file__).resolve().parents[2]
SOURCE=BASE/'examples/generated_publication/guards.py'
OLD=Path('C:/Users/pc/Documents/projects/ghost-autonomy-delivery/.agent-work/autonomy-quality/generated-project-publication-template-v1/guards.py')
SCRATCH=Path('C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch')

class GuardTests(unittest.TestCase):
    def setUp(self):
        self.root=Path(tempfile.mkdtemp(prefix='publication-guard-',dir=str(SCRATCH)))
        self.control=self.root/'control';self.control.mkdir()
        self.payload=self.root/'payload';self.payload.mkdir()
        self.file=self.payload/'source.txt';self.file.write_bytes(b'approved source\n')
        self.git(['init','-q','-b','main'],self.payload)
        for key,value in [('user.name','Publication fixture'),('user.email','fixture@example.invalid'),('core.autocrlf','false'),('commit.gpgsign','false')]:self.git(['config',key,value],self.payload)
        self.git(['add','--','source.txt'],self.payload);self.git(['commit','-qm','synthetic baseline'],self.payload)
        self.base=self.git(['rev-parse','HEAD'],self.payload).decode().strip()
        fake=types.ModuleType('publication_api');fake.C=self.control;fake.ROOT=self.root;fake.git=self.git
        fake.save=lambda p,v:Path(p).write_text(json.dumps(v),encoding='utf-8')
        fake.run=lambda *a,**kw:(_ for _ in ()).throw(AssertionError('No external scanner/network operation allowed'))
        self.prior=sys.modules.get('publication_api');sys.modules['publication_api']=fake
        self.guard=self.load(SOURCE,'current_guard');self.guard.shutil.which=lambda _:None
        self.refresh()
    def tearDown(self):
        if self.prior is None:sys.modules.pop('publication_api',None)
        else:sys.modules['publication_api']=self.prior
    def git(self,args,cwd,**kw):
        hooks=self.root/'empty-hooks';hooks.mkdir(exist_ok=True)
        return subprocess.check_output(['git','--no-replace-objects','-c','core.hooksPath='+str(hooks),'-C',str(cwd),*args],input=kw.get('data'),stderr=subprocess.PIPE,timeout=20)
    def load(self,path,name):
        spec=importlib.util.spec_from_file_location(name,path);module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module);return module
    def refresh(self,mode='new_project'):
        raw=self.file.read_bytes();blob=self.git(['rev-parse','HEAD:source.txt'],self.payload).decode().strip()
        tree=self.git(['rev-parse','HEAD^{tree}'],self.payload).decode().strip()
        self.con={'mode':mode,'publication_tree':tree,'source_tree':tree,'files':[{'path':'source.txt','mode':'100644','blob':blob,'bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest()}]}
        if mode=='checkpoint':self.con.update(base_commit=self.base,delta_paths=['source.txt'])
        (self.control/'contract.json').write_text(json.dumps(self.con),encoding='utf-8')
    def checkpoint(self):
        self.file.write_bytes(b'approved updated source\n');self.git(['add','--','source.txt'],self.payload);self.git(['commit','-qm','synthetic checkpoint'],self.payload);self.refresh('checkpoint')
    def test_new_root_exact_payload(self):self.guard.assert_commit(self.payload)
    def test_new_checkpoint_rejected_by_old_root_only_guard(self):
        self.checkpoint();old=self.load(OLD,'old_root_only_guard')
        with self.assertRaises(AssertionError):old.assert_commit(self.payload)
        self.guard.assert_commit(self.payload)
    def test_hidden_byte_drift(self):
        self.git(['update-index','--assume-unchanged','source.txt'],self.payload);self.file.write_bytes(b'hidden edit')
        self.assertFalse(self.git(['status','--porcelain'],self.payload))
        with self.assertRaises(AssertionError):self.guard.check_payload(self.payload)
    def test_extra_file(self):
        (self.payload/'unexpected.txt').write_text('extra')
        with self.assertRaises(AssertionError):self.guard.check_payload(self.payload)
    def test_checkpoint_cannot_hide_extra_history(self):
        self.checkpoint();self.file.write_bytes(b'third commit');self.git(['add','--','source.txt'],self.payload);self.git(['commit','-qm','extra history'],self.payload);self.refresh('checkpoint')
        with self.assertRaises(AssertionError):self.guard.assert_commit(self.payload)
    def test_wrong_checkpoint_parent(self):
        self.checkpoint();self.con['base_commit']='0'*40;(self.control/'contract.json').write_text(json.dumps(self.con),encoding='utf-8')
        with self.assertRaises(AssertionError):self.guard.assert_commit(self.payload)
    def test_wrong_checkpoint_delta(self):
        self.checkpoint();self.con['delta_paths']=[];(self.control/'contract.json').write_text(json.dumps(self.con),encoding='utf-8')
        with self.assertRaises(AssertionError):self.guard.assert_commit(self.payload)
    def test_approved_canonical_whitespace_is_not_rewritten(self):
        self.file.write_bytes(b'approved source\n\n');self.git(['add','--','source.txt'],self.payload)
        args=['git','--no-replace-objects','diff','--cached','--check']
        result=subprocess.run(args,cwd=self.payload,capture_output=True,timeout=20)
        self.assertEqual(result.returncode,2)
        self.con['staged_check']={'exit_code':result.returncode,'stdout_sha256':hashlib.sha256(result.stdout).hexdigest(),'stderr_sha256':hashlib.sha256(result.stderr).hexdigest()}
        (self.control/'contract.json').write_text(json.dumps(self.con),encoding='utf-8')
        self.guard.run=lambda argv,cwd,**kw:(lambda p:(p.returncode,p.stdout,p.stderr))(subprocess.run(argv,cwd=cwd,capture_output=True,timeout=20))
        self.assertTrue(hasattr(self.guard,'check_staged'),'canonical staged-check guard missing')
        self.guard.check_staged(self.payload)
        self.assertEqual(self.file.read_bytes(),b'approved source\n\n')
    def test_checkpoint_staging_compares_the_public_base(self):
        self.checkpoint()
        args=['git','--no-replace-objects','diff','--cached','--check',self.base]
        result=subprocess.run(args,cwd=self.payload,capture_output=True,timeout=20)
        self.con['staged_check']={'exit_code':result.returncode,'stdout_sha256':hashlib.sha256(result.stdout).hexdigest(),'stderr_sha256':hashlib.sha256(result.stderr).hexdigest()}
        (self.control/'contract.json').write_text(json.dumps(self.con),encoding='utf-8')
        called=[]
        def run(argv,cwd,**kw):
            called.append(argv)
            p=subprocess.run(argv,cwd=cwd,capture_output=True,timeout=20)
            return p.returncode,p.stdout,p.stderr
        self.guard.run=run;self.guard.check_staged(self.payload)
        self.assertEqual(called,[args])
    def test_staging_diagnostic_drift_is_rejected(self):
        self.con['staged_check']={'exit_code':0,'stdout_sha256':hashlib.sha256(b'').hexdigest(),'stderr_sha256':hashlib.sha256(b'').hexdigest()}
        (self.control/'contract.json').write_text(json.dumps(self.con),encoding='utf-8')
        self.guard.run=lambda *a,**kw:(2,b'unapproved diagnostic',b'')
        self.assertTrue(hasattr(self.guard,'check_staged'),'canonical staged-check guard missing')
        with self.assertRaises(AssertionError):self.guard.check_staged(self.payload)
    def test_synthetic_token_blocks(self):
        self.file.write_bytes(('ghp_'+'X'*40).encode())
        with self.assertRaises(AssertionError):self.guard.scan(self.payload,'synthetic-token')

if __name__=='__main__':unittest.main()
