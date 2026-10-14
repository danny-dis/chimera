import copy
import hashlib
import json
from pathlib import Path
import sys
import unittest
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from _support import CLITest, fixture, chunk, selections, source


class EvaluatorTests(CLITest):
    def setUp(self):
        self.benchmark = fixture()
        self.selection = selections(self.benchmark, [chunk(self.benchmark, 'a'), chunk(self.benchmark, 'b')])

    def score(self):
        return self.accepted('evaluator.py', {'benchmark': self.benchmark, 'selections': self.selection})

    def reject(self):
        self.refused('evaluator.py', {'benchmark': self.benchmark, 'selections': self.selection})

    def repack(self):
        for result in self.selection['query_results']:
            result['packed_context'] = '\n'.join(c['text'] for c in result['chunks'])

    def test_complete_multisource_and_raw_identity(self):
        score, raw = self.score()
        self.assertEqual(set(score), {'schema_version', 'benchmark_digest', 'query_results', 'summary'})
        self.assertEqual(score['benchmark_digest'], 'sha256:' + hashlib.sha256(raw['benchmark']).hexdigest())
        self.assertEqual(score['query_results'][0], dict(query_id='p', cohort='multiple_sources',
                         obligations_total=2, obligations_satisfied=2, recall=1.0, false_positive=False))
        self.assertEqual(score['query_results'][1]['recall'], None)
        self.assertEqual(score['summary'], dict(macro_obligation_recall=1.0,
                         negative_false_positive_count=0, positive_queries=1, negative_queries=1,
                         fully_satisfied_obligations=2, cohort_recalls={'multiple_sources': 1.0}))

    def test_tiny_fragment_of_every_relevant_file_has_zero_credit(self):
        fragments = []
        for obligation in self.benchmark['queries'][0]['obligations']:
            start = obligation['start_byte']
            length = 3 if obligation['source_id'] == 'b' else 1
            fragments.append(chunk(self.benchmark, obligation['source_id'], start, start + length))
        self.selection = selections(self.benchmark, fragments)
        score, _ = self.score()
        self.assertEqual(score['summary']['macro_obligation_recall'], 0.0)
        self.assertEqual(score['summary']['fully_satisfied_obligations'], 0)

    def test_union_covers_complete_interval_without_duplicate_inflation(self):
        obligation = self.benchmark['queries'][0]['obligations'][0]
        start, end = obligation['start_byte'], obligation['end_byte']
        chunks = [chunk(self.benchmark, 'a', start, start + 8),
                  chunk(self.benchmark, 'a', start + 6, end)]
        self.selection = selections(self.benchmark, chunks + chunks)
        score, _ = self.score()
        self.assertEqual(score['query_results'][0]['obligations_satisfied'], 1)
        self.assertEqual(score['summary']['macro_obligation_recall'], 0.5)
        self.selection = selections(self.benchmark, [chunk(self.benchmark, 'a', start, start + 3),
                                                   chunk(self.benchmark, 'a', start + 4, end)])
        self.assertEqual(self.score()[0]['summary']['macro_obligation_recall'], 0.0)

    def test_macro_denominator_includes_abstained_positive_query(self):
        query = copy.deepcopy(self.benchmark['queries'][0])
        query.update(id='p2', family='second-positive', cohort='other')
        query['obligations'] = query['obligations'][:1]
        self.benchmark['queries'].append(query)
        self.selection['query_results'].append(dict(query_id='p2', chunks=[], packed_context=''))
        score, _ = self.score()
        self.assertEqual(score['summary']['macro_obligation_recall'], 0.5)
        self.assertEqual(score['summary']['cohort_recalls'], {'multiple_sources': 1.0, 'other': 0.0})

    def test_negative_any_context_is_false_positive(self):
        self.selection = selections(self.benchmark, [], [chunk(self.benchmark, 'a', 0, 1)])
        score, _ = self.score()
        self.assertEqual(score['summary']['negative_false_positive_count'], 1)
        self.assertTrue(score['query_results'][1]['false_positive'])
        self.assertIsNone(score['query_results'][1]['recall'])
        self.assertEqual(score['summary']['macro_obligation_recall'], 0.0)

    def test_exact_budget_including_separator_and_one_byte_overflow(self):
        self.benchmark['sources'].append(source('big', 'x' * 600))
        self.selection = selections(self.benchmark, [chunk(self.benchmark, 'big', 0, 256),
                                                   chunk(self.benchmark, 'big', 0, 255)])
        self.score()
        self.selection['query_results'][0]['chunks'][1] = chunk(self.benchmark, 'big', 0, 256)
        self.repack()
        self.reject()

    def test_duplicates_still_consume_packed_budget(self):
        self.benchmark['sources'].append(source('big', 'x' * 256))
        c = chunk(self.benchmark, 'big')
        self.selection = selections(self.benchmark, [c, copy.deepcopy(c)])
        self.reject()

    def test_fabricated_chunk_or_packed_context_is_rejected(self):
        self.selection['query_results'][0]['chunks'][0]['text'] = 'fabricated'
        self.repack()
        self.reject()
        self.setUp()
        self.selection['query_results'][0]['packed_context'] += 'fabricated'
        self.reject()

    def test_missing_duplicate_unknown_query_and_source_ids(self):
        for mutation in ['missing', 'duplicate', 'unknown', 'source', 'benchmark-source', 'benchmark-query']:
            with self.subTest(mutation=mutation):
                self.setUp()
                if mutation == 'missing':
                    self.selection['query_results'].pop()
                elif mutation == 'duplicate':
                    self.selection['query_results'][1]['query_id'] = 'p'
                elif mutation == 'unknown':
                    self.selection['query_results'][1]['query_id'] = 'unknown'
                elif mutation == 'source':
                    self.selection['query_results'][0]['chunks'][0]['source_id'] = 'unknown'
                elif mutation == 'benchmark-source':
                    self.benchmark['sources'][1]['id'] = 'a'
                else:
                    self.benchmark['queries'][1]['id'] = 'p'
                self.reject()

    def test_invalid_ranges_and_split_utf8(self):
        for start, end in [(-1, 4), (0, 0), (4, 1), (0, 1000000), (True, 3), (0, 1.0)]:
            with self.subTest(start=start, end=end):
                self.setUp()
                self.selection['query_results'][0]['chunks'][0].update(start_byte=start, end_byte=end)
                self.reject()
        self.setUp()
        c = self.selection['query_results'][0]['chunks'][1]
        raw = self.benchmark['sources'][1]['text'].encode()
        split = raw.index('世'.encode()) + 1
        c.update(start_byte=split, end_byte=split + 1, text='x')
        self.repack()
        self.reject()

    def test_invalid_obligations_and_missing_positive_or_negative(self):
        for mutation in ['unknown', 'split', 'empty', 'all-negative', 'all-positive', 'digest']:
            with self.subTest(mutation=mutation):
                self.setUp()
                if mutation == 'unknown':
                    self.benchmark['queries'][0]['obligations'][0]['source_id'] = 'unknown'
                elif mutation == 'split':
                    self.benchmark['queries'][0]['obligations'][1]['start_byte'] += 1
                elif mutation == 'empty':
                    self.benchmark['queries'][0]['obligations'][0]['end_byte'] = 0
                elif mutation == 'all-negative':
                    self.benchmark['queries'][0]['obligations'] = []
                elif mutation == 'all-positive':
                    self.benchmark['queries'][1]['obligations'] = self.benchmark['queries'][0]['obligations']
                else:
                    self.benchmark['sources'][0]['digest'] = 'sha256:' + 'A' * 64
                self.reject()

    def test_unknown_fields_and_recursive_duplicate_keys(self):
        for target in ['root', 'result', 'chunk', 'source', 'query', 'obligation']:
            with self.subTest(target=target):
                self.setUp()
                objects = {'root': self.selection, 'result': self.selection['query_results'][0],
                           'chunk': self.selection['query_results'][0]['chunks'][0],
                           'source': self.benchmark['sources'][0], 'query': self.benchmark['queries'][0],
                           'obligation': self.benchmark['queries'][0]['obligations'][0]}
                objects[target]['extra'] = None
                self.reject()
        self.setUp()
        raw = json.dumps(self.selection).encode().replace(b'"source_id": "a"', b'"source_id": "a", "source_id": "a"', 1)
        self.refused('evaluator.py', {'benchmark': self.benchmark, 'selections': raw})

    def test_nonfinite_depth_cardinality_and_size_bounds(self):
        raw = json.dumps(self.selection).encode().replace(b'"start_byte": 0', b'"start_byte": NaN', 1)
        self.refused('evaluator.py', {'benchmark': self.benchmark, 'selections': raw})
        self.refused('evaluator.py', {'benchmark': self.benchmark, 'selections': b'[' * 30 + b'0' + b']' * 30})
        self.refused('evaluator.py', {'benchmark': self.benchmark, 'selections': b' ' * (8 * 1024 * 1024 + 1)})
        self.benchmark['queries'] = [dict(self.benchmark['queries'][0], id=str(i)) for i in range(129)]
        self.reject()

    def test_shipped_fixture_identity_complete_intervals_and_cohorts(self):
        benchmark_path = Path(__file__).resolve().parents[1] / 'benchmark.json'
        self.assertTrue(benchmark_path.is_file(), 'audited benchmark is missing')
        raw = benchmark_path.read_bytes()
        benchmark = json.loads(raw)
        self.assertGreaterEqual(len(benchmark['queries']), 8)
        self.assertEqual(len({q['family'] for q in benchmark['queries']}), len(benchmark['queries']))
        self.assertTrue({'decoys', 'multiple_sources', 'unicode', 'large_files', 'negative'} <=
                        {q['cohort'] for q in benchmark['queries']})
        expected = {
            'q-lease': [('lease', 'Lease fencing rule: renewal must compare both owner_id and epoch before extending expires_at.')],
            'q-cache': [('cache', 'Cache eviction rule: invalidate cached grants immediately when role_version changes.')],
            'q-pair': [('lease', 'Lease fencing rule: renewal must compare both owner_id and epoch before extending expires_at.'),
                       ('receipt', 'Receipt retention rule: keep the receipt until every shard has acknowledged the final cursor.')],
            'q-recovery': [('recovery', 'Recovery authorization rule: only the recorded owner may replay a failed shard.'),
                           ('receipt', 'Receipt retention rule: keep the receipt until every shard has acknowledged the final cursor.')],
            'q-unicode': [('unicode', '索引规范：字节偏移必须落在 UTF-8 边界；保留 café 和 🧪 的原文。')],
            'q-normalization': [('normalization', 'Normalization rule: preserve cafe\u0301 and café as distinct source bytes; do not normalize evidence.')],
            'q-saffron': [('saffron', 'Saffron checkpoint rule: persist cursor only after both shard receipts have durable commit markers.')],
            'q-quartz': [('quartz', 'Quartz recovery phase one: verify the snapshot checksum before opening the journal.'),
                         ('quartz', 'Quartz recovery phase two: replay the journal in sequence and reject repeated event IDs.')],
            'q-negative-absent': [], 'q-negative-preview': []}
        sources = {s['id']: s for s in benchmark['sources']}
        entries = []
        for query in benchmark['queries']:
            labels = expected[query['id']]
            self.assertEqual(len(query['obligations']), len(labels))
            chunks = []
            for obligation, (identity, sentence) in zip(query['obligations'], labels):
                self.assertEqual(obligation['source_id'], identity)
                raw_source = sources[identity]['text'].encode()
                self.assertEqual(raw_source[obligation['start_byte']:obligation['end_byte']], sentence.encode())
                chunks.append(dict(obligation, text=sentence))
            entries.append(dict(query_id=query['id'], chunks=chunks,
                                packed_context='\n'.join(c['text'] for c in chunks)))
        selection = dict(schema_version=1, query_results=entries)
        score, _ = self.accepted('evaluator.py', {'benchmark': raw, 'selections': selection})
        self.assertEqual(score['summary']['macro_obligation_recall'], 1.0)
        self.assertEqual(score['summary']['negative_false_positive_count'], 0)

    def test_cli_never_overwrites(self):
        result, payload, _ = self.invoke('evaluator.py', {'benchmark': self.benchmark, 'selections': self.selection}, b'evidence')
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(payload, b'evidence')


if __name__ == '__main__':
    unittest.main(verbosity=2)
