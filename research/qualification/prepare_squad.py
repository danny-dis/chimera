"""Prepare a frozen descriptive pilot; never rank or call a model."""
import argparse
import datetime
import hashlib
import json
import pathlib
import shutil
import sys

from squad_data import select_splits

SOURCE_SHA256 = '80a5225e94905956a6446d296ca1093975c4d3b3260f1d6c8f68bc2ab77182d8'
SOURCE_REVISION = '240e165ab706d95bd4323653bb92421f446208cf'
SEED = 'ghost-research-squad-v2-pilot-20261018-v1'


def save(path, value):
    raw = (json.dumps(value, ensure_ascii=False, indent=2, allow_nan=False) + '\n').encode('utf-8')
    with path.open('xb') as sink:
        sink.write(raw)
    return hashlib.sha256(raw).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source', required=True, type=pathlib.Path)
    parser.add_argument('--output', required=True, type=pathlib.Path)
    options = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parents[2]
    raw = options.source.read_bytes()
    if hashlib.sha256(raw).hexdigest() != SOURCE_SHA256:
        raise ValueError('source differs from pinned public dataset')
    splits = select_splits(json.loads(raw), SEED)
    sys.path.insert(0, str(root / 'research/context-selection'))
    from protocol import validate_config, validate_manifest
    baseline_root = root / 'research/context-selection'
    baseline = json.loads((baseline_root / 'baseline.json').read_bytes())
    candidates = json.loads((baseline_root / 'search-space.json').read_bytes())['candidates'][:2]
    validate_config(baseline)
    for candidate in candidates:
        validate_config(candidate)
    if len(candidates) != 2 or candidates[0] == candidates[1] or baseline in candidates:
        raise ValueError('invalid preregistered non-AI candidate schedule')
    for manifest, _ in splits.values():
        validate_manifest(manifest, trusted=True)
    options.output.mkdir(parents=True, exist_ok=False)
    frozen = {}
    for name, (manifest, provenance) in splits.items():
        folder = options.output / name
        folder.mkdir()
        frozen[name] = {'benchmark_sha256': save(folder / 'benchmark.json', manifest),
                        'provenance_sha256': save(folder / 'provenance.json', provenance),
                        'queries': len(manifest['queries']), 'positive_queries': 4,
                        'negative_queries': 2, 'sources': 1}
        if name == 'development':
            for script in ['ranker.py', 'evaluator.py', 'protocol.py']:
                shutil.copyfile(baseline_root / script, folder / script)
                frozen[name][script + '_sha256'] = hashlib.sha256((folder / script).read_bytes()).hexdigest()
            frozen[name]['baseline_sha256'] = save(folder / 'baseline.json', baseline)
            frozen[name]['search_space_sha256'] = save(folder / 'search-space.json', {'candidates': candidates})
    preregistration = {
        'schema_version': 1, 'frozen_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'question': 'Can two feedback-conditioned proposals beat two fixed non-AI configurations on answer-span retrieval?',
        'scope': 'Public SQuAD v2 answer-span retrieval diagnostic; not software/coding improvement or scientific qualification',
        'source': {'url': 'https://raw.githubusercontent.com/rajpurkar/SQuAD-explorer/' + SOURCE_REVISION + '/dataset/dev-v2.0.json',
                   'revision': SOURCE_REVISION, 'sha256': SOURCE_SHA256,
                   'label_origin': 'published human annotations, no locally fabricated labels'},
        'selection_seed': SEED, 'selection_rule': 'hash-order eligible paragraphs; distinct articles/source digests/query IDs; no ranker scores',
        'eligibility': {'paragraph_utf8_bytes': [768, 4096], 'positive_queries': 4, 'negative_queries': 2,
                        'positives': 'all supplied answers agree exactly; at least two annotations; unique answer occurrence; 1..128 bytes',
                        'negative_scope': 'the single original paragraph is the complete split corpus'},
        'baseline': baseline, 'nonai_candidates_in_order': candidates,
        'model_candidate_domain': 'unchanged general CandidateConfig validator; non-AI fixed grid lies within that same allowed domain',
        'max_model_proposals': 2, 'max_nonai_candidates': 2,
        'invalid_duplicate_stop_consumes_opportunity': True,
        'budget_matching': 'candidate-evaluation opportunities only; not compute, tokens, wall time or reservation counts',
        'winner_rule': 'existing selection_improves and highest recall; retain first equal-recall eligible candidate; otherwise baseline',
        'final_gate': 'model winner must strictly beat non-AI winner on unchanged development before one paired confirmation',
        'final_comparison': 'manual baseline=non-AI winner, sole candidate=model winner; never rerun stochastic proposals',
        'native_evidence_kind': 'fixture_conformance (unchanged runtime restriction)',
        'adoption_eligible': False, 'splits': frozen,
        'limitations': ['Only one paragraph/article per split; no multi-document or coding efficacy claim',
                        'Published annotations may share annotator provenance; no new independent human re-adjudication',
                        'Article/source/ID disjointness is checked; semantic independence is not proven',
                        'Public benchmark may be in model pretraining; contamination is unknown',
                        'Confirmation excluded from optimizer feedback, not OS-isolated from same-user programs',
                        'Answer-span coverage is narrower than complete supporting-rationale retrieval',
                        'No statistical significance, generalization, speedup or native scientific qualification'],
    }
    receipt_hash = save(options.output / 'preregistration.json', preregistration)
    print(json.dumps({'prepared': str(options.output), 'preregistration_sha256': receipt_hash,
                      'splits': frozen, 'campaign_executed': False}, indent=2))


if __name__ == '__main__':
    main()
