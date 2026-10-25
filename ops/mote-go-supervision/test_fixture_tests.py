from pathlib import Path
import re
import unittest
from fixture_tests import fixture_contract, verify_coverage


class FixtureSelectionTests(unittest.TestCase):
    def test_actions_and_runner_fixture_names_are_selected(self):
        files=[Path('actions_qa.go.txt'),Path('run_qa.go.txt')]
        names,pattern=fixture_contract(files)
        self.assertTrue(any(n.startswith('TestActionsQA') for n in names))
        self.assertTrue(any(n.startswith('TestIndependentRun') for n in names))
        self.assertTrue(all(re.fullmatch(pattern,n) for n in names))
        self.assertEqual(len(names),len(set(names)))

    def test_missing_even_one_expected_case_refused(self):
        expected=['TestActionsQAOne','TestIndependentRunTwo']
        with self.assertRaisesRegex(ValueError,'coverage mismatch'):
            verify_coverage(expected,[{'Action':'pass','Test':'TestIndependentRunTwo'}])

    def test_explicit_skip_is_not_missing_coverage(self):
        verify_coverage(['TestOne','TestTwo'],[{'Action':'pass','Test':'TestOne'}, {'Action':'skip','Test':'TestTwo'}, {'Action':'pass','Test':'TestOne/sub'}])


if __name__=='__main__':
    unittest.main(verbosity=2)
