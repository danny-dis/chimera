import copy
import json
from pathlib import Path
import sys
import unittest
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from _support import CLITest, CONFIG, fixture, source


class RankerTests(CLITest):
    def setUp(self):
        self.input = fixture()
        for query in self.input['queries']:
            del query['obligations']
        self.config = copy.deepcopy(CONFIG)

    def run_ranker(self):
        return self.accepted('ranker.py', {'input': self.input, 'config': self.config})[0]

    def reject(self):
        self.refused('ranker.py', {'input': self.input, 'config': self.config})

    def test_sanitized_input_determinism_and_abstention(self):
        output = self.run_ranker()
        self.assertEqual(output, self.run_ranker())
        self.assertEqual(set(output), {'schema_version', 'query_results'})
        self.assertEqual([r['query_id'] for r in output['query_results']], ['p', 'n'])
        self.assertEqual([c['source_id'] for c in output['query_results'][0]['chunks']], ['a', 'b'])
        self.assertEqual(output['query_results'][1]['packed_context'], '')

    def test_unicode_windows_are_real_and_within_actual_budget(self):
        self.input['sources'] = [source('a', '世界 ALPHA ' * 150)]
        self.config.update(chunk_bytes=17, overlap_bytes=8)
        output = self.run_ranker()
        raw = self.input['sources'][0]['text'].encode()
        for result in output['query_results']:
            self.assertLessEqual(len(result['packed_context'].encode()), 512)
            self.assertEqual(result['packed_context'], '\n'.join(c['text'] for c in result['chunks']))
            for c in result['chunks']:
                self.assertEqual(c['text'].encode(), raw[c['start_byte']:c['end_byte']])
                self.assertLessEqual(c['end_byte'] - c['start_byte'], 17)
                raw[:c['start_byte']].decode()
                raw[:c['end_byte']].decode()

    def test_path_weight_and_case_sensitivity(self):
        self.input['sources'] = [source('z', 'irrelevant', 'ALPHA.md'),
                                 source('a', 'alpha', 'other.md')]
        self.input['queries'][0]['query'] = 'ALPHA'
        self.config.update(case_sensitive=True, path_weight=4, body_weight=1)
        self.assertEqual([c['source_id'] for c in self.run_ranker()['query_results'][0]['chunks']], ['z'])
        self.config.update(case_sensitive=False, path_weight=0, body_weight=1)
        self.assertEqual([c['source_id'] for c in self.run_ranker()['query_results'][0]['chunks']], ['a'])

    def test_deterministic_source_and_start_ties(self):
        self.input['sources'] = [source('z', 'ALPHA ' * 12), source('a', 'ALPHA ' * 12)]
        self.input['queries'][0]['query'] = 'ALPHA'
        self.config.update(chunk_bytes=16, overlap_bytes=0, path_weight=0)
        chunks = self.run_ranker()['query_results'][0]['chunks']
        keys = [(c['source_id'], c['start_byte']) for c in chunks]
        self.assertEqual(keys, sorted(keys))

    def test_smaller_late_candidate_fills_after_many_overlarge_remainders(self):
        self.input['sources'] = [source('a', ('ALPHA ' + 'x' * 250) * 600),
                                 source('z', 'ALPHA ' + 'x' * 249)]
        self.input['queries'][0]['query'] = 'ALPHA'
        self.config.update(chunk_bytes=256, overlap_bytes=0, path_weight=0)
        result = self.run_ranker()['query_results'][0]
        self.assertEqual([(c['source_id'], c['start_byte']) for c in result['chunks']],
                         [('a', 0), ('z', 0)])
        self.assertEqual(len(result['packed_context'].encode()), 512)

    def test_threshold_abstains(self):
        self.config['min_match_score'] = 1000000
        self.assertTrue(all(not r['chunks'] for r in self.run_ranker()['query_results']))

    def test_config_boundaries(self):
        for patch in [dict(path_weight=16, body_weight=0, min_match_score=0,
                           chunk_bytes=16, overlap_bytes=15),
                      dict(path_weight=0, body_weight=16, min_match_score=1000000,
                           chunk_bytes=65536, overlap_bytes=65535)]:
            with self.subTest(patch=patch):
                self.config.update(patch)
                self.run_ranker()

    def test_bad_configs(self):
        patches = [dict(case_sensitive=1), dict(path_weight=True), dict(body_weight=17),
                   dict(path_weight=-1), dict(path_weight=0, body_weight=0),
                   dict(min_match_score=1000001), dict(chunk_bytes=15),
                   dict(chunk_bytes=65537), dict(overlap_bytes=-1),
                   dict(overlap_bytes=64), dict(plugin='evil.py'),
                   dict(body_weight=1.0), dict(case_sensitive=None)]
        for patch in patches:
            with self.subTest(patch=patch):
                self.config = dict(CONFIG, **patch)
                self.reject()
        self.config = copy.deepcopy(CONFIG)
        del self.config['body_weight']
        self.reject()

    def test_ranker_rejects_labels_bad_digest_and_unknown_fields(self):
        for mutation in ['label', 'digest', 'source_id', 'query_id', 'budget', 'extra']:
            with self.subTest(mutation=mutation):
                self.setUp()
                if mutation == 'label':
                    self.input['queries'][0]['obligations'] = []
                elif mutation == 'digest':
                    self.input['sources'][0]['digest'] = 'sha256:' + '0' * 64
                elif mutation == 'source_id':
                    self.input['sources'][1]['id'] = 'a'
                elif mutation == 'query_id':
                    self.input['queries'][1]['id'] = 'p'
                elif mutation == 'budget':
                    self.input['context_byte_budget'] = True
                else:
                    self.input['extra'] = 1
                self.reject()

    def test_duplicate_keys_and_nonfinite_config(self):
        raw = json.dumps(CONFIG).encode()
        for bad in [raw.replace(b'"body_weight": 2', b'"body_weight": 2, "body_weight": 3'),
                    raw.replace(b'"body_weight": 2', b'"body_weight": NaN'),
                    raw.replace(b'"body_weight": 2', b'"body_weight": Infinity')]:
            self.refused('ranker.py', {'input': self.input, 'config': bad})

    def test_cli_never_overwrites(self):
        result, payload, _ = self.invoke('ranker.py', {'input': self.input, 'config': self.config}, b'evidence')
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(payload, b'evidence')


if __name__ == '__main__':
    unittest.main(verbosity=2)
