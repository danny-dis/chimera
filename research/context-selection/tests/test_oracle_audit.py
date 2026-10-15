"""Hand-labelled scorer controls and deliberately defective scorer mutations."""
import copy
import importlib.util
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from _support import fixture, chunk, selections

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('audited_evaluator', ROOT / 'evaluator.py')
scorer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(scorer)


def cases():
    benchmark = fixture()
    complete = [chunk(benchmark, 'a'), chunk(benchmark, 'b')]
    fragments = []
    for obligation in benchmark['queries'][0]['obligations']:
        start = obligation['start_byte']
        length = 3 if obligation['source_id'] == 'b' else 1
        fragments.append(chunk(benchmark, obligation['source_id'], start, start + length))
    # These expected outcomes are explicit independent oracle labels.
    return [
        ('complete', benchmark, selections(benchmark, complete), (1.0, 2, 0)),
        ('abstain', benchmark, selections(benchmark, []), (0.0, 0, 0)),
        ('one-source', benchmark, selections(benchmark, complete[:1]), (0.5, 1, 0)),
        ('tiny-fragments', benchmark, selections(benchmark, fragments), (0.0, 0, 0)),
        ('negative-context', benchmark, selections(benchmark, [], complete[:1]), (0.0, 0, 1)),
    ]


def disagreements():
    failures = []
    for name, benchmark, selected, expected in cases():
        raw = json.dumps(benchmark).encode()
        scores = scorer.evaluate({'benchmark': copy.deepcopy(benchmark), 'selections': copy.deepcopy(selected)}, {'benchmark': raw})
        summary = scores['summary']
        actual = (summary['macro_obligation_recall'], summary['fully_satisfied_obligations'], summary['negative_false_positive_count'])
        if actual != expected:
            failures.append(name)
    return failures


class OracleMutationAudit(unittest.TestCase):
    def test_production_scorer_matches_all_independent_control_labels(self):
        self.assertEqual(len(cases()), 5)
        self.assertEqual(len({case[0] for case in cases()}), 5)
        self.assertEqual(disagreements(), [])

    def test_audit_kills_deliberately_defective_covers_mutations(self):
        def any_overlap(obligation, ranges):
            return any(start < obligation['end_byte'] and end > obligation['start_byte']
                       for start, end in ranges.get(obligation['source_id'], []))
        mutants = {'always-credit': lambda *_: True,
                   'never-credit': lambda *_: False,
                   'partial-fragment-credit': any_overlap}
        killed = []
        for name, mutant in mutants.items():
            with self.subTest(mutant=name), patch.object(scorer, 'covers', mutant):
                self.assertTrue(disagreements(), 'oracle failed to kill ' + name)
                killed.append(name)
        self.assertEqual(set(killed), set(mutants))
        self.assertEqual(disagreements(), [], 'mutations leaked into production scorer')


if __name__ == '__main__':
    unittest.main()
