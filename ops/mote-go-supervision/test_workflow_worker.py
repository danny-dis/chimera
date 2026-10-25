import unittest
from workflow_worker import select_owned


class WorkflowScopeTests(unittest.TestCase):
    def test_each_unique_frozen_marker_selects_exact_assignment(self):
        scopes={'WORK_ITEM=actions:abc':'internal/agent/actions.go', 'WORK_ITEM=run:def':'internal/agent/run.go'}
        self.assertEqual(select_owned('Context\nWORK_ITEM=actions:abc\n',scopes),'internal/agent/actions.go')
        self.assertEqual(select_owned('Repair\nWORK_ITEM=run:def\n',scopes),'internal/agent/run.go')

    def test_missing_or_ambiguous_assignment_refused(self):
        scopes={'one':'internal/agent/actions.go','two':'internal/agent/run.go'}
        for prompt in ('none','one two'):
            with self.assertRaises(ValueError):
                select_owned(prompt,scopes)

    def test_invalid_frozen_scope_refused(self):
        for path in ('/outside.go','../outside.go','.git/config'):
            with self.subTest(path=path),self.assertRaises(ValueError):
                select_owned('tag',{'tag':path})


if __name__=='__main__':
    unittest.main(verbosity=2)
