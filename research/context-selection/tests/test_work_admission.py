"""Bounded CLI regressions for work admission and candidate packing."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from _support import CONFIG, ROOT, fixture, source


class WorkAdmissionTests(unittest.TestCase):
    def invoke(self, texts, chunk_bytes=16, overlap_bytes=15, query_count=1):
        document = fixture()
        document['sources'] = [source(str(i), text) for i, text in enumerate(texts)]
        document['queries'] = [dict(id=str(i), family='work', cohort='negative',
                                    query='absent') for i in range(query_count)]
        config = dict(CONFIG, chunk_bytes=chunk_bytes, overlap_bytes=overlap_bytes,
                      min_match_score=0)
        with tempfile.TemporaryDirectory(prefix='.test-work-', dir=ROOT) as directory:
            directory = Path(directory)
            input_path, config_path = directory / 'input.json', directory / 'config.json'
            output_path = directory / 'output.json'
            input_path.write_text(json.dumps(document, ensure_ascii=False), encoding='utf-8')
            config_path.write_text(json.dumps(config), encoding='utf-8')
            result = subprocess.run(
                [sys.executable, '-I', str(ROOT / 'ranker.py'), '--input', str(input_path),
                 '--config', str(config_path), '--output', str(output_path)],
                cwd=ROOT, capture_output=True, timeout=10)
            payload = json.loads(output_path.read_text(encoding='utf-8')) if output_path.exists() else None
            return result, payload

    def assert_work_refused(self, result, payload):
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('workload', result.stderr.decode())
        self.assertIn('50000', result.stderr.decode())
        self.assertIsNone(payload)

    def test_safe_dense_overlap_rejected(self):
        self.assert_work_refused(*self.invoke(['x' * 60000]))

    def test_extreme_valid_source_rejected_before_expansion(self):
        self.assert_work_refused(*self.invoke(['x' * (1024 * 1024)], 65536, 65535))

    def test_admission_aggregates_sources(self):
        self.assert_work_refused(*self.invoke(['x' * 30000, 'y' * 30000]))

    def test_admission_aggregates_queries(self):
        self.assert_work_refused(*self.invoke(['x' * 26000], query_count=2))

    def test_utf8_alignment_is_conservatively_admitted(self):
        self.assert_work_refused(*self.invoke(['😀' * 15000], 16, 12))

    def test_exact_work_envelope_is_accepted_without_truncation(self):
        result, payload = self.invoke(['x' * 50000])
        self.assertEqual(result.returncode, 0, result.stderr.decode())
        chunks = payload['query_results'][0]['chunks']
        self.assertEqual(len(chunks), 30)
        self.assertEqual([chunk['start_byte'] for chunk in chunks], list(range(30)))
        self.assertEqual(len(payload['query_results'][0]['packed_context'].encode()), 509)

    def test_oversized_windows_do_not_hide_small_unicode_tail(self):
        result, payload = self.invoke(['x' * 1024 + '世界'], 1024, 0)
        self.assertEqual(result.returncode, 0, result.stderr.decode())
        self.assertEqual(payload['query_results'][0]['chunks'],
                         [dict(source_id='0', start_byte=1024, end_byte=1030, text='世界')])


if __name__ == '__main__':
    unittest.main(verbosity=2)
