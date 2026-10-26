"""Software-context admission and native-verifier contract tests (stdlib only)."""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
SOFTWARE = ROOT / 'research/software-context'
SCRATCH = Path('C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch')


def packet_document():
    text = 'def admit(path):\n    if path.is_symlink():\n        raise ValueError("symlink")\n'
    config = dict(case_sensitive=False, path_weight=0, body_weight=1,
                  min_match_score=1000000, chunk_bytes=512, overlap_bytes=0)
    candidate = dict(config, min_match_score=1)
    return dict(schema_version=1, sources=[dict(id='guard', path='admission.py', text=text,
                digest='sha256:' + hashlib.sha256(text.encode()).hexdigest())],
                queries=[dict(id='positive', family='admission', cohort='guard', query='symlink',
                              obligations=[dict(source_id='guard', start_byte=0, end_byte=len(text.encode()))]),
                         dict(id='negative', family='absent', cohort='negative', query='galacticvoid', obligations=[])],
                baseline=config, candidates=[candidate],
                provenance=dict(kind='authored-software-fixture', description='Authored engineering diagnostic.'))


def load_prepare():
    path = SOFTWARE / 'prepare.py'
    if not path.is_file():
        raise AssertionError('software-context prepare.py is not implemented')
    spec = importlib.util.spec_from_file_location('software_context_prepare', path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.prepare


class PreparationTests(unittest.TestCase):
    def test_deterministic_native_root_and_baseline_immutability(self):
        prepare = load_prepare()
        with tempfile.TemporaryDirectory(dir=SCRATCH) as temporary:
            root = Path(temporary)
            packet = root / 'packet.json'
            document = packet_document()
            raw = json.dumps(document).encode()
            packet.write_bytes(raw)
            first, second = root / 'first', root / 'second'
            one = prepare(packet, first)
            two = prepare(packet, second)
            self.assertEqual(one, two)
            self.assertEqual(packet.read_bytes(), raw)
            self.assertEqual(json.loads((first / 'baseline.json').read_bytes()), document['baseline'])
            expected = {'benchmark.json', 'baseline.json', 'search-space.json', 'ranker.py',
                        'evaluator.py', 'protocol.py', 'provenance.json'}
            self.assertEqual({p.name for p in first.iterdir()}, expected)
            for path in first.iterdir():
                self.assertEqual(path.read_bytes(), (second / path.name).read_bytes())
            for name in ('ranker.py', 'evaluator.py', 'protocol.py'):
                self.assertEqual((first / name).read_bytes(), (ROOT / 'research/context-selection' / name).read_bytes())
            manifest = json.loads((first / 'benchmark.json').read_bytes())
            self.assertNotIn('provenance', manifest)
            self.assertEqual(manifest['context_byte_budget'], 512)
            self.assertIs(one['adoption_eligible'], False)
            self.assertIs(one['heldout_claimed'], False)
    def reject(self, document=None, raw=None):
        prepare = load_prepare()
        with tempfile.TemporaryDirectory(dir=SCRATCH) as temporary:
            root = Path(temporary)
            packet = root / 'packet.json'
            packet.write_bytes(raw if raw is not None else json.dumps(document).encode())
            output = root / 'not-created' / 'output'
            with self.assertRaises((ValueError, OSError)):
                prepare(packet, output)
            self.assertFalse(output.parent.exists())

    def test_invalid_spans_and_digests_refused_before_output(self):
        mutations = [lambda d: d['sources'][0].update(digest='sha256:' + '0' * 64),
                     lambda d: d['queries'][0]['obligations'][0].update(start_byte=-1),
                     lambda d: d['queries'][0]['obligations'][0].update(end_byte=9999),
                     lambda d: d['queries'][0]['obligations'][0].update(end_byte=0),
                     lambda d: d['queries'][0]['obligations'][0].update(source_id='missing'),
                     lambda d: d['queries'][0]['obligations'][0].update(start_byte=True)]
        for mutate in mutations:
            with self.subTest(mutation=mutate):
                document = packet_document()
                mutate(document)
                self.reject(document)

    def test_split_utf8_boundary_refused(self):
        document = packet_document()
        text = 'évidence'
        document['sources'][0].update(text=text, digest='sha256:' + hashlib.sha256(text.encode()).hexdigest())
        document['queries'][0]['obligations'][0].update(start_byte=1, end_byte=2)
        self.reject(document)

    def test_unknown_keys_at_every_level_refused(self):
        for location in ('packet', 'source', 'query', 'obligation', 'config', 'provenance'):
            with self.subTest(location=location):
                document = packet_document()
                target = {'packet': document, 'source': document['sources'][0],
                          'query': document['queries'][0], 'obligation': document['queries'][0]['obligations'][0],
                          'config': document['baseline'], 'provenance': document['provenance']}[location]
                target['unknown'] = 'not allowed'
                self.reject(document)

    def test_duplicate_json_keys_refused(self):
        raw = json.dumps(packet_document()).encode()
        self.reject(raw=raw.replace(b'"schema_version": 1', b'"schema_version": 1, "schema_version": 1'))
        self.reject(raw=raw.replace(b'"start_byte": 0', b'"start_byte": 0, "start_byte": 0'))

    def test_duplicate_identifiers_obligations_and_candidates_refused(self):
        for category in ('source', 'query', 'obligation', 'candidate', 'baseline'):
            with self.subTest(category=category):
                document = packet_document()
                if category == 'baseline':
                    document['candidates'] = [copy.deepcopy(document['baseline'])]
                else:
                    target = {'source': document['sources'], 'query': document['queries'],
                              'obligation': document['queries'][0]['obligations'],
                              'candidate': document['candidates']}[category]
                    target.append(copy.deepcopy(target[0]))
                self.reject(document)

    def test_union_budget_includes_separators(self):
        document = packet_document()
        text = 'x' * 512
        document['sources'][0].update(text=text, digest='sha256:' + hashlib.sha256(text.encode()).hexdigest())
        second = dict(document['sources'][0], id='other', text='y',
                      digest='sha256:' + hashlib.sha256(b'y').hexdigest())
        document['sources'].append(second)
        document['queries'][0]['obligations'] = [dict(source_id='guard', start_byte=0, end_byte=511),
                                                dict(source_id='other', start_byte=0, end_byte=1)]
        self.reject(document)

    def test_union_merges_overlapping_intervals(self):
        document = packet_document()
        text = 'x' * 512
        document['sources'][0].update(text=text, digest='sha256:' + hashlib.sha256(text.encode()).hexdigest())
        document['queries'][0]['obligations'] = [dict(source_id='guard', start_byte=0, end_byte=400),
                                                dict(source_id='guard', start_byte=200, end_byte=512)]
        with tempfile.TemporaryDirectory(dir=SCRATCH) as temporary:
            root = Path(temporary)
            packet = root / 'packet.json'
            packet.write_text(json.dumps(document))
            load_prepare()(packet, root / 'prepared')
            self.assertTrue((root / 'prepared/benchmark.json').is_file())

    def test_workload_amplification_refused_before_output(self):
        document = packet_document()
        text = 'x' * 100000
        document['sources'][0].update(text=text, digest='sha256:' + hashlib.sha256(text.encode()).hexdigest())
        document['candidates'][0].update(chunk_bytes=16, overlap_bytes=15)
        self.reject(document)

    def test_invalid_config_provenance_and_cardinalities(self):
        mutations = [lambda d: d['baseline'].update(case_sensitive=1),
                     lambda d: d['baseline'].update(overlap_bytes=512),
                     lambda d: d['provenance'].update(kind='independent-science'),
                     lambda d: d['provenance'].update(description=''),
                     lambda d: d.update(schema_version=True),
                     lambda d: d.update(candidates=[]),
                     lambda d: d.update(queries=d['queries'][:1])]
        for mutate in mutations:
            with self.subTest(mutation=mutate):
                document = packet_document()
                mutate(document)
                self.reject(document)

    def test_collision_preserves_existing_output_and_packet(self):
        with tempfile.TemporaryDirectory(dir=SCRATCH) as temporary:
            root = Path(temporary)
            packet = root / 'packet.json'
            packet.write_text(json.dumps(packet_document()))
            raw = packet.read_bytes()
            output = root / 'existing'
            output.mkdir()
            (output / 'sentinel').write_bytes(b'preserve me')
            with self.assertRaises(FileExistsError):
                load_prepare()(packet, output)
            self.assertEqual((output / 'sentinel').read_bytes(), b'preserve me')
            self.assertEqual(packet.read_bytes(), raw)
            self.assertEqual([p.name for p in output.iterdir()], ['sentinel'])

    def test_invalid_admission_does_not_create_registered_bytecode(self):
        with tempfile.TemporaryDirectory(dir=SCRATCH) as temporary:
            root = Path(temporary)
            registry = root / 'registered'
            registry.mkdir()
            for name in ('protocol.py', 'ranker.py', 'evaluator.py'):
                (registry / name).write_bytes((ROOT / 'research/context-selection' / name).read_bytes())
            prepare = load_prepare()
            prepare.__globals__['REGISTERED'] = registry
            packet = root / 'invalid.json'
            packet.write_text('{}')
            previous = sys.dont_write_bytecode
            try:
                sys.dont_write_bytecode = False
                with self.assertRaises(ValueError):
                    prepare(packet, root / 'output')
            finally:
                sys.dont_write_bytecode = previous
            self.assertFalse((registry / '__pycache__').exists())
            self.assertFalse((root / 'output').exists())

    def test_dangling_output_symlink_is_collision(self):
        with tempfile.TemporaryDirectory(dir=SCRATCH) as temporary:
            root = Path(temporary)
            packet = root / 'packet.json'
            packet.write_text(json.dumps(packet_document()))
            output, missing = root / 'output', root / 'missing'
            try:
                output.symlink_to(missing, target_is_directory=True)
            except OSError:
                self.skipTest('symlink creation requires Windows developer mode or privilege')
            with self.assertRaises(FileExistsError):
                load_prepare()(packet, output)
            self.assertFalse(missing.exists())

    def test_packet_output_alias_and_ancestor_refused(self):
        with tempfile.TemporaryDirectory(dir=SCRATCH) as temporary:
            root = Path(temporary)
            packet = root / 'packet.json'
            packet.write_text(json.dumps(packet_document()))
            raw = packet.read_bytes()
            for output in (packet, root, packet / 'child'):
                with self.subTest(output=output), self.assertRaises((ValueError, OSError)):
                    load_prepare()(packet, output)
            self.assertEqual(packet.read_bytes(), raw)


class RegisteredExecutionTests(unittest.TestCase):
    def test_authored_fixture_ranker_evaluator_are_runnable(self):
        fixture = SOFTWARE / 'authored-packet.json'
        self.assertTrue(fixture.is_file(), 'checked-in software packet is missing')
        with tempfile.TemporaryDirectory(dir=SCRATCH) as temporary:
            root = Path(temporary)
            prepared = root / 'benchmark'
            load_prepare()(fixture, prepared)
            benchmark = json.loads((prepared / 'benchmark.json').read_bytes())
            sanitized = dict(benchmark, queries=[{k: v for k, v in q.items() if k != 'obligations'}
                                                for q in benchmark['queries']])
            input_path = root / 'input.json'
            input_path.write_text(json.dumps(sanitized))
            space = json.loads((prepared / 'search-space.json').read_bytes())
            configs = [json.loads((prepared / 'baseline.json').read_bytes()), *space['candidates']]
            scores = []
            for index, config in enumerate(configs):
                config_path = root / f'config-{index}.json'
                selection, score = root / f'selections-{index}.json', root / f'scores-{index}.json'
                config_path.write_text(json.dumps(config))
                commands = [[sys.executable, '-I', '-B', str(prepared / 'ranker.py'), '--input', str(input_path),
                             '--config', str(config_path), '--output', str(selection)],
                            [sys.executable, '-I', '-B', str(prepared / 'evaluator.py'), '--benchmark',
                             str(prepared / 'benchmark.json'), '--selections', str(selection), '--output', str(score)]]
                for command in commands:
                    result = subprocess.run(command, capture_output=True, timeout=30)
                    self.assertEqual(result.returncode, 0, result.stderr.decode(errors='replace'))
                scores.append(json.loads(score.read_bytes())['summary'])
            self.assertGreater(max(s['macro_obligation_recall'] for s in scores[1:]),
                               scores[0]['macro_obligation_recall'])
            self.assertEqual(scores[-1]['negative_false_positive_count'], 0)
            self.assertEqual(scores[-1]['macro_obligation_recall'], 1)

    def test_command_timeout_retains_streams_and_fails_receipt(self):
        spec = importlib.util.spec_from_file_location('software_evidence', SOFTWARE / 'evidence.py')
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        with tempfile.TemporaryDirectory(dir=SCRATCH) as temporary:
            root = Path(temporary)
            evidence = module.Evidence(root, Path(sys.executable), 'sha256:' + '0' * 64)
            evidence.save()
            self.assertEqual(json.loads((root / 'receipt.json').read_bytes())['status'], 'running')
            with self.assertRaises(ValueError):
                evidence.run([sys.executable, '-c', 'import time; print("started", flush=True); time.sleep(5)'],
                             timeout=0.3, expect_json=False)
            receipt = json.loads((root / 'receipt.json').read_bytes())
            self.assertEqual(receipt['status'], 'failed')
            self.assertEqual(receipt['commands'][0]['failure'], 'command time limit')
            self.assertTrue((root / receipt['commands'][0]['stdout']).is_file())
            self.assertTrue((root / receipt['commands'][0]['stderr']).is_file())

    def test_verifier_pin_and_acknowledgement_fail_closed(self):
        verifier = ROOT / 'scripts/verify_research_software_context.py'
        self.assertTrue(verifier.is_file(), 'native verifier is missing')
        with tempfile.TemporaryDirectory(dir=SCRATCH) as temporary:
            root = Path(temporary)
            benchmark = root / 'benchmark'
            load_prepare()(SOFTWARE / 'authored-packet.json', benchmark)
            actual = hashlib.sha256(Path(sys.executable).read_bytes()).hexdigest()
            for pin, acknowledgement in [('0' * 64, True), (actual, False), ('SHA256:' + actual, True)]:
                output = root / ('output-' + str(acknowledgement) + pin[:4])
                command = [sys.executable, '-B', str(verifier), '--binary', sys.executable,
                           '--binary-sha256', pin, '--benchmark-root', str(benchmark), '--output', str(output)]
                if acknowledgement:
                    command.append('--allow-trusted-local')
                result = subprocess.run(command, capture_output=True, timeout=30)
                self.assertEqual(result.returncode, 2, result.stderr.decode(errors='replace'))
                self.assertFalse(output.exists())


if __name__ == '__main__':
    unittest.main()
