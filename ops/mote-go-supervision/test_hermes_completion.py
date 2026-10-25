"""Pure completion admission tests, not mocked real-model qualification."""
import unittest
from hermes_coder import completion_ok


class CompletionTests(unittest.TestCase):
    def test_completed_write_required(self):
        self.assertTrue(completion_ok({'completed':True},[{'outcome':'written'}]))
        self.assertFalse(completion_ok({'completed':True},[{'outcome':'read'}]))
        self.assertFalse(completion_ok({},[{'outcome':'written'}]))
        self.assertFalse(completion_ok({'completed':False},[{'outcome':'written'}]))

    def test_failure_flags_override_write(self):
        for flag in ['failed','partial','interrupted']:
            self.assertFalse(completion_ok({'completed':True,flag:True},[{'outcome':'written'}]),flag)


if __name__=='__main__': unittest.main()
