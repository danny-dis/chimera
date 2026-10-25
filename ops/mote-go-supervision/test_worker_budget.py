from pathlib import Path
import json
import tempfile
import unittest
from worker_budget import admit_worker


class WorkerBudgetTests(unittest.TestCase):
    def fixture(self, tokens):
        temp=tempfile.TemporaryDirectory();self.addCleanup(temp.cleanup)
        root=Path(temp.name);p=root/'product01/worker-logs/worker/native';p.mkdir(parents=True)
        (p/'receipt.json').write_text(json.dumps({'tokens':tokens}))
        return root/'product02/worker-logs'

    def test_below_cap_admitted_without_spawn(self):
        self.assertEqual(admit_worker(self.fixture(499999)),499999)

    def test_exact_cap_refuses_next_internal_worker(self):
        with self.assertRaisesRegex(ValueError,'cap exhausted'):
            admit_worker(self.fixture(500000))

    def test_unknown_or_boolean_accounting_refused(self):
        for value in (None,True,-1,'10'):
            with self.subTest(value=value),self.assertRaisesRegex(ValueError,'Unknown'):
                admit_worker(self.fixture(value))


if __name__=='__main__':
    unittest.main(verbosity=2)
