"""Counterexamples for stale labels and real Windows reparse paths."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from test_benchmark_intake import SCRIPT, fixture, intake


class HardeningTests(unittest.TestCase):
    def test_changed_question_cannot_reuse_labels(self):
        packet = fixture()
        packet['queries'][0]['query'] = 'A different evidence question entirely'
        with self.assertRaisesRegex(ValueError, 'query.*mismatch'):
            intake.validate_benchmark_packet(packet)

    def test_changed_question_family_cannot_reuse_labels(self):
        packet = fixture()
        packet['queries'][0]['family'] = 'different-task-family'
        with self.assertRaisesRegex(ValueError, 'query.*mismatch'):
            intake.validate_benchmark_packet(packet)

    def test_whitespace_negative_review_is_not_review_evidence(self):
        packet = fixture()
        packet['queries'][-1]['annotations'][0]['negative_search_record'] = ' \n\t '
        with self.assertRaises(ValueError):
            intake.validate_benchmark_packet(packet)

    def test_whitespace_rationale_refused(self):
        packet = fixture()
        packet['queries'][0]['annotations'][0]['rationale'] = '   '
        with self.assertRaises(ValueError):
            intake.validate_benchmark_packet(packet)

    def test_updated_source_hash_does_not_rebind_old_reviews(self):
        packet = fixture()
        source = packet['sources'][0]
        source['text'] += ' new frozen text'
        source['digest'] = 'sha256:' + hashlib.sha256(source['text'].encode()).hexdigest()
        with self.assertRaisesRegex(ValueError, 'source snapshot mismatch'):
            intake.validate_benchmark_packet(packet)

    def test_impossible_gold_rejected_for_context_not_stale_digest(self):
        packet = fixture()
        source = packet['sources'][0]
        source['text'] = 'X' * 513
        source['digest'] = 'sha256:' + hashlib.sha256(source['text'].encode()).hexdigest()
        corpus_digest = 'sha256:' + hashlib.sha256(json.dumps(packet['sources'], sort_keys=True, separators=(',', ':'), ensure_ascii=False).encode()).hexdigest()
        for query in packet['queries']:
            for review in query['annotations']:
                review['corpus_digest'] = corpus_digest
        for review in packet['queries'][0]['annotations']:
            review['obligations'][0]['end_byte'] = 513
        with self.assertRaisesRegex(ValueError, '512-byte context'):
            intake.validate_benchmark_packet(packet)

    def test_separator_rejected_for_context_not_stale_digest(self):
        packet = fixture()
        for source in packet['sources']:
            source['text'] = ('A' if source['id'] == 's0' else 'B') * 256
            source['digest'] = 'sha256:' + hashlib.sha256(source['text'].encode()).hexdigest()
        corpus_digest = 'sha256:' + hashlib.sha256(json.dumps(packet['sources'], sort_keys=True, separators=(',', ':'), ensure_ascii=False).encode()).hexdigest()
        for query in packet['queries']:
            for review in query['annotations']:
                review['corpus_digest'] = corpus_digest
        for review in packet['queries'][0]['annotations']:
            review['obligations'] = [dict(source_id=s, start_byte=0, end_byte=256) for s in ['s0', 's1']]
        with self.assertRaisesRegex(ValueError, '512-byte context'):
            intake.validate_benchmark_packet(packet)

    @unittest.skipUnless(os.name == 'nt', 'Windows junction conformance')
    def test_real_junction_input_and_output_parents_refused(self):
        with tempfile.TemporaryDirectory(prefix='intake-junction-') as directory:
            root = Path(directory)
            real = root / 'real'
            real.mkdir()
            source = real / 'packet.json'
            source.write_text(json.dumps(fixture()), encoding='utf-8')
            link = root / 'junction'
            made = subprocess.run(['cmd.exe', '/d', '/c', 'mklink', '/J', str(link), str(real)], capture_output=True, timeout=15)
            self.assertEqual(made.returncode, 0, made.stderr.decode(errors='replace'))
            for input_path, output in [(link / 'packet.json', root / 'out'), (source, link / 'out')]:
                run = subprocess.run([sys.executable, '-B', '-I', str(SCRIPT), '--packet', str(input_path), '--output', str(output)], capture_output=True, timeout=30)
                self.assertEqual(run.returncode, 2)
                self.assertFalse(output.exists())
            self.assertEqual(source.read_text(encoding='utf-8'), json.dumps(fixture()))


if __name__ == '__main__':
    unittest.main()
