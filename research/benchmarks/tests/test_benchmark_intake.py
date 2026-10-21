"""Synthetic intake engineering tests, never independent research labels."""
import copy
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[3]
SCRIPT = ROOT / 'scripts' / 'research_benchmark_intake.py'
SPEC = importlib.util.spec_from_file_location('research_benchmark_intake', SCRIPT)
intake = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(intake)


def fixture(split='exploration'):
    """Deliberately fabricated engineering inputs with explicit origin tagging."""
    sources = []
    for index, text in enumerate(['ALPHA café 世界 evidence.', 'BETA unrelated background.']):
        sources.append(dict(id=f's{index}', path=f'docs/topic{index}.txt', text=text,
                            digest='sha256:' + hashlib.sha256(text.encode()).hexdigest(),
                            repository_url=f'https://example.org/engineering/repo{index}',
                            commit_sha=str(index + 1) * 40, license_id='MIT',
                            license_url=f'https://example.org/engineering/repo{index}/LICENSE',
                            lineage_id=f'engineering-lineage-{index}',
                            source_snapshot_id=f'snapshot-{index}',
                            line_ending_policy='exact_utf8', curator_id='fixture-curator'))
    corpus_digest = 'sha256:' + hashlib.sha256(json.dumps(sources, sort_keys=True, separators=(',', ':'), ensure_ascii=False).encode()).hexdigest()
    queries = []
    per_cohort = 3 if split == 'exploration' else 6
    for cohort in ['lexical_decoys', 'multiple_sources', 'unicode', 'large_files']:
        for number in range(per_cohort):
            identity = f'{cohort}-{number}'
            obligation = dict(source_id='s0', start_byte=0, end_byte=len(sources[0]['text'].encode()))
            reviews = []
            for role, actor in [('annotator_a', 'fixture-reviewer-a'), ('annotator_b', 'fixture-reviewer-b')]:
                reviews.append(dict(annotation_id=f'{identity}-{role}', annotator_id=actor,
                                    role=role, corpus_digest=corpus_digest, judgment='positive', obligations=[obligation.copy()],
                                    negative_search_record='', required_fact='synthetic evidence',
                                    rationale='Synthetic fixture only, not real human review.',
                                    alternative_evidence_status='unique_required_set',
                                    completed_at_utc='2026-10-18T00:00:00Z'))
            queries.append(dict(id=identity, family=f'family-{identity}', cohort=cohort,
                                query='ALPHA café evidence', author_id='fixture-author', annotations=reviews))
    for number in range(4 if split == 'exploration' else 8):
        identity = f'negative-{number}'
        reviews = []
        for role, actor in [('annotator_a', 'fixture-reviewer-a'), ('annotator_b', 'fixture-reviewer-b')]:
            reviews.append(dict(annotation_id=f'{identity}-{role}', annotator_id=actor,
                                role=role, corpus_digest=corpus_digest, judgment='negative', obligations=[],
                                negative_search_record='Synthetic full-corpus review record.',
                                required_fact='', rationale='Synthetic absent-evidence control.',
                                alternative_evidence_status='not_applicable',
                                completed_at_utc='2026-10-18T00:00:00Z'))
        queries.append(dict(id=identity, family=f'family-{identity}', cohort='negative',
                            query='plausible synthetic missing fact', author_id='fixture-author', annotations=reviews))
    for query in queries:
        metadata = {k: query[k] for k in ('id', 'family', 'cohort', 'query', 'author_id')}
        query_digest = 'sha256:' + hashlib.sha256(json.dumps(metadata, sort_keys=True, separators=(',', ':'), ensure_ascii=False).encode()).hexdigest()
        for review in query['annotations']:
            review['query_digest'] = query_digest
    return dict(schema_version=1, origin='engineering_fixture', split=split,
                curator_id='fixture-curator', sources=sources, queries=queries)


class IntakeTests(unittest.TestCase):
    def setUp(self):
        self.packet = fixture()

    def refuse(self, packet=None):
        with self.assertRaises(ValueError):
            intake.validate_benchmark_packet(self.packet if packet is None else packet)

    def test_valid_engineering_packet_builds_exact_protocol_manifests(self):
        result = intake.validate_benchmark_packet(self.packet)
        self.assertEqual(set(result['benchmark']), {'schema_version', 'context_byte_budget', 'sources', 'queries'})
        self.assertEqual(len(result['benchmark']['queries']), 16)
        self.assertTrue(all('obligations' not in q for q in result['ranker_input']['queries']))
        self.assertEqual(result['origin'], 'engineering_fixture')
        self.assertFalse(result['scientific_qualification'])
        self.assertFalse(result['independence_verified'])

    def test_selection_allocation(self):
        result = intake.validate_benchmark_packet(fixture('selection'))
        self.assertEqual(len(result['benchmark']['queries']), 32)

    def test_declared_humans_never_imply_verified_independence(self):
        self.packet['origin'] = 'declared_human'
        result = intake.validate_benchmark_packet(self.packet)
        self.assertFalse(result['scientific_qualification'])
        self.assertFalse(result['independence_verified'])

    def test_confirmation_input_refused(self):
        self.packet['split'] = 'confirmation'
        self.refuse()

    def test_unknown_field_refused(self):
        self.packet['adoption_eligible'] = True
        self.refuse()

    def test_boolean_schema_version_refused(self):
        self.packet['schema_version'] = True
        self.refuse()

    def test_missing_review_refused(self):
        self.packet['queries'][0]['annotations'].pop()
        self.refuse()

    def test_same_person_cannot_fill_both_roles(self):
        self.packet['queries'][0]['annotations'][1]['annotator_id'] = 'fixture-reviewer-a'
        self.refuse()

    def test_author_cannot_be_annotator(self):
        self.packet['queries'][0]['annotations'][0]['annotator_id'] = 'fixture-author'
        self.refuse()

    def test_curator_cannot_be_annotator(self):
        self.packet['queries'][0]['annotations'][0]['annotator_id'] = 'fixture-curator'
        self.refuse()

    def test_actor_cannot_switch_roles_between_queries(self):
        self.packet['queries'][1]['annotations'][0]['annotator_id'] = 'fixture-reviewer-b'
        self.packet['queries'][1]['annotations'][1]['annotator_id'] = 'fixture-reviewer-a'
        self.refuse()

    def test_unresolved_annotation_refused(self):
        self.packet['queries'][0]['annotations'][0]['judgment'] = 'unresolved'
        self.refuse()

    def test_ambiguous_alternative_evidence_refused(self):
        self.packet['queries'][0]['annotations'][0]['alternative_evidence_status'] = 'ambiguous_alternatives'
        self.refuse()

    def test_conflicting_reviews_without_adjudication_refused(self):
        self.packet['queries'][0]['annotations'][1]['obligations'][0]['end_byte'] = 5
        self.refuse()

    def test_conflicting_reviews_with_distinct_adjudication_accepted(self):
        query = self.packet['queries'][0]
        query['annotations'][1]['obligations'][0]['end_byte'] = 5
        adjudication = copy.deepcopy(query['annotations'][0])
        adjudication.update(annotation_id='resolution-1', role='adjudicator', annotator_id='fixture-adjudicator')
        query['annotations'].append(adjudication)
        result = intake.validate_benchmark_packet(self.packet)
        self.assertEqual(result['review_counts']['disagreements_before_adjudication'], 1)

    def test_adjudicator_cannot_reuse_annotator_identity(self):
        query = self.packet['queries'][0]
        review = copy.deepcopy(query['annotations'][0])
        review.update(annotation_id='resolution-1', role='adjudicator')
        query['annotations'].append(review)
        self.refuse()

    def test_negative_requires_full_corpus_review_record(self):
        self.packet['queries'][-1]['annotations'][0]['negative_search_record'] = ''
        self.refuse()

    def test_negative_cannot_retain_obligation(self):
        self.packet['queries'][-1]['annotations'][0]['obligations'] = [dict(source_id='s0', start_byte=0, end_byte=5)]
        self.refuse()

    def test_source_mutation_refused(self):
        self.packet['sources'][0]['text'] += 'mutated'
        self.refuse()

    def test_digest_not_normalized(self):
        self.packet['sources'][0]['digest'] = self.packet['sources'][0]['digest'].removeprefix('sha256:')
        self.refuse()

    def test_malformed_full_commit_refused(self):
        self.packet['sources'][0]['commit_sha'] = '2656f60'
        self.refuse()

    def test_credential_bearing_repository_url_refused(self):
        self.packet['sources'][0]['repository_url'] = 'https://user:secret@example.org/repo'
        self.refuse()

    def test_path_traversal_refused(self):
        self.packet['sources'][0]['path'] = '../private.txt'
        self.refuse()

    def test_two_source_lineages_required(self):
        self.packet['sources'][1]['lineage_id'] = self.packet['sources'][0]['lineage_id']
        self.refuse()

    def test_utf8_split_refused(self):
        raw = self.packet['sources'][0]['text'].encode()
        middle = raw.index('é'.encode()) + 1
        for review in self.packet['queries'][0]['annotations']:
            review['obligations'][0]['start_byte'] = middle
        self.refuse()

    def test_context_impossibility_refused(self):
        source = self.packet['sources'][0]
        source['text'] = 'X' * 513
        source['digest'] = 'sha256:' + hashlib.sha256(source['text'].encode()).hexdigest()
        for review in self.packet['queries'][0]['annotations']:
            review['obligations'][0]['end_byte'] = 513
        self.refuse()

    def test_overlapping_spans_count_union_not_sum(self):
        source = self.packet['sources'][0]
        source['text'] = 'X' * 500
        source['digest'] = 'sha256:' + hashlib.sha256(source['text'].encode()).hexdigest()
        for review in self.packet['queries'][0]['annotations']:
            review['obligations'] = [dict(source_id='s0', start_byte=0, end_byte=300),
                                     dict(source_id='s0', start_byte=200, end_byte=500)]
        corpus_digest = 'sha256:' + hashlib.sha256(json.dumps(self.packet['sources'], sort_keys=True, separators=(',', ':'), ensure_ascii=False).encode()).hexdigest()
        for query in self.packet['queries']:
            for review in query['annotations']:
                review['corpus_digest'] = corpus_digest
        intake.validate_benchmark_packet(self.packet)

    def test_pack_separator_charged(self):
        for source in self.packet['sources']:
            source['text'] = ('A' if source['id'] == 's0' else 'B') * 256
            source['digest'] = 'sha256:' + hashlib.sha256(source['text'].encode()).hexdigest()
        for review in self.packet['queries'][0]['annotations']:
            review['obligations'] = [dict(source_id=s, start_byte=0, end_byte=256) for s in ['s0', 's1']]
        self.refuse()

    def test_source_size_bound_refused(self):
        source = self.packet['sources'][0]
        source['text'] = 'X' * 16385
        source['digest'] = 'sha256:' + hashlib.sha256(source['text'].encode()).hexdigest()
        self.refuse()

    def test_duplicate_annotation_identity_refused(self):
        self.packet['queries'][1]['annotations'][0]['annotation_id'] = self.packet['queries'][0]['annotations'][0]['annotation_id']
        self.refuse()

    def test_incorrect_cohort_allocation_refused(self):
        self.packet['queries'][0]['cohort'] = 'unicode'
        self.refuse()

    def test_missing_utc_annotation_time_refused(self):
        self.packet['queries'][0]['annotations'][0]['completed_at_utc'] = '2026-10-18T00:00:00'
        self.refuse()

    def test_blank_packet_refused(self):
        self.packet['sources'] = []
        self.packet['queries'] = []
        self.refuse()


class IntakeCLITests(unittest.TestCase):
    def invoke(self, packet=None, raw=None, existing=False, extra=None):
        directory = tempfile.TemporaryDirectory(prefix='benchmark-intake-')
        self.addCleanup(directory.cleanup)
        root = Path(directory.name)
        source = root / 'packet.json'
        source.write_bytes(raw if raw is not None else json.dumps(packet or fixture(), ensure_ascii=False).encode())
        output = root / 'export'
        if existing:
            output.mkdir()
            (output / 'sentinel').write_bytes(b'preserve')
        command = [sys.executable, '-B', '-I', str(SCRIPT), '--packet', str(source), '--output', str(output)]
        result = subprocess.run(command + (extra or []), capture_output=True, timeout=30)
        return result, output, source

    def test_cli_export_hashes_and_label_free_ranker_input(self):
        result, output, source = self.invoke()
        self.assertEqual(result.returncode, 0, result.stderr.decode())
        receipt = json.loads((output / 'intake-receipt.json').read_text())
        self.assertFalse(receipt['scientific_qualification'])
        self.assertFalse(receipt['adoption_eligible'])
        self.assertEqual(receipt['packet_sha256'], hashlib.sha256(source.read_bytes()).hexdigest())
        for name, digest in receipt['files_sha256'].items():
            self.assertEqual(hashlib.sha256((output / name).read_bytes()).hexdigest(), digest)
        data = json.loads((output / 'ranker-input.json').read_text())
        self.assertTrue(all('obligations' not in q for q in data['queries']))
        self.assertEqual((output / 'packet.json').read_bytes(), source.read_bytes())

    def test_cli_existing_output_preserved(self):
        result, output, _ = self.invoke(existing=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual((output / 'sentinel').read_bytes(), b'preserve')
        self.assertEqual(len(list(output.iterdir())), 1)

    def test_cli_malformed_packet_has_no_output(self):
        packet = fixture()
        packet['queries'][0]['annotations'] = []
        result, output, _ = self.invoke(packet)
        self.assertEqual(result.returncode, 2)
        self.assertFalse(output.exists())
        self.assertNotIn(b'ALPHA', result.stderr)

    def test_cli_duplicate_json_keys_refused(self):
        result, output, _ = self.invoke(raw=b'{"schema_version":1,"schema_version":1}')
        self.assertEqual(result.returncode, 2)
        self.assertFalse(output.exists())

    def test_cli_oversized_input_refused(self):
        result, output, _ = self.invoke(raw=b' ' * (2 * 1024 * 1024 + 1))
        self.assertEqual(result.returncode, 2)
        self.assertFalse(output.exists())

    def test_cli_confirmation_packet_creates_nothing(self):
        packet = fixture()
        packet['split'] = 'confirmation'
        result, output, _ = self.invoke(packet)
        self.assertEqual(result.returncode, 2)
        self.assertFalse(output.exists())

    def test_linked_input_refused(self):
        with tempfile.TemporaryDirectory(prefix='benchmark-link-') as directory:
            root = Path(directory)
            real = root / 'real.json'
            real.write_text(json.dumps(fixture()), encoding='utf-8')
            link = root / 'linked.json'
            try:
                os.link(real, link)
            except OSError as error:
                self.fail(f'Hardlink fixture unavailable: {error}')
            result = subprocess.run([sys.executable, '-B', '-I', str(SCRIPT), '--packet', str(link), '--output', str(root / 'out')], capture_output=True, timeout=30)
            self.assertEqual(result.returncode, 2)
            self.assertFalse((root / 'out').exists())


if __name__ == '__main__':
    unittest.main()
