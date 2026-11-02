"""Publication authority guards, tested without network or credentials."""
import importlib.util
from pathlib import Path
import unittest

MODULE=Path(__file__).resolve().parents[2]/'examples/generated_publication/policy.py'

class PolicyTests(unittest.TestCase):
    def setUp(self):
        self.assertTrue(MODULE.exists(),'publication policy implementation missing')
        spec=importlib.util.spec_from_file_location('publication_policy',MODULE)
        self.policy=importlib.util.module_from_spec(spec);spec.loader.exec_module(self.policy)
        self.new={'mode':'new_project','repository_name':'task-tracker-legacy-demo-factory-XP','target':'zoey-bots/task-tracker-legacy-demo-factory-XP',
                  'private':True,'ref':'refs/heads/main'}
        self.checkpoint={'mode':'checkpoint','repository_name':'mote-go-factory-XP','target':'zoey-bots/mote-go-factory-XP','private':False,
                         'ref':'refs/heads/checkpoint/verified-file-agent-foundation','base_commit':'5c367c80a81039e7ceb35e5c053be216b8110760',
                         'remote_before':{'id':1,'private':False,'default_branch':'main','main_commit':'5c367c80a81039e7ceb35e5c053be216b8110760'}}
    def test_new_private_target(self):self.policy.validate(self.new)
    def test_foreign_owner(self):
        self.new['target']='other/task-tracker-legacy-demo-factory-XP'
        with self.assertRaises((AssertionError,ValueError)):self.policy.validate(self.new)
    def test_no_implicit_public_new_repo(self):
        self.new['private']=False
        with self.assertRaises((AssertionError,ValueError)):self.policy.validate(self.new)
    def test_checkpoint_not_main(self):
        self.checkpoint['ref']='refs/heads/main'
        with self.assertRaises((AssertionError,ValueError)):self.policy.validate(self.checkpoint)
    def test_checkpoint_base_pinned(self):
        self.checkpoint['base_commit']='bad'
        with self.assertRaises((AssertionError,ValueError)):self.policy.validate(self.checkpoint)
    def test_existing_repository_cannot_be_created(self):
        with self.assertRaises((AssertionError,ValueError)):self.policy.authorize(self.checkpoint,'user/repos','POST',{})
    def test_existing_settings_cannot_change(self):
        with self.assertRaises((AssertionError,ValueError)):self.policy.authorize(self.checkpoint,'repos/'+self.checkpoint['target']+'/actions/permissions','PUT',{'enabled':False})
    def test_atomic_create_only_ref_at_public_parent(self):
        self.policy.authorize(self.checkpoint,'repos/'+self.checkpoint['target']+'/git/refs','POST',{'ref':self.checkpoint['ref'],'sha':self.checkpoint['base_commit']})
    def test_wrong_created_ref(self):
        with self.assertRaises((AssertionError,ValueError)):self.policy.authorize(self.checkpoint,'repos/'+self.checkpoint['target']+'/git/refs','POST',{'ref':'refs/heads/main','sha':self.checkpoint['base_commit']})
    def test_changed_repository_id(self):
        with self.assertRaises((AssertionError,ValueError)):self.policy.metadata(self.checkpoint,{'id':2,'full_name':self.checkpoint['target'],'owner':{'id':292583889},'private':False,'fork':False,'default_branch':'main'})
    def test_changed_visibility(self):
        with self.assertRaises((AssertionError,ValueError)):self.policy.metadata(self.checkpoint,{'id':1,'full_name':self.checkpoint['target'],'owner':{'id':292583889},'private':True,'fork':False,'default_branch':'main'})
    def test_foreign_endpoint(self):
        with self.assertRaises((AssertionError,ValueError)):self.policy.authorize(self.new,'repos/other/project','GET',None)
    def test_disabled_actions_only(self):
        self.policy.authorize(self.new,'repos/'+self.new['target']+'/actions/permissions','PUT',{'enabled':False})
        with self.assertRaises((AssertionError,ValueError)):self.policy.authorize(self.new,'repos/'+self.new['target']+'/actions/permissions','PUT',{'enabled':True})

if __name__=='__main__':unittest.main()
