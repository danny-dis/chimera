"""Reject leaked experience at init, before any model request. No inference."""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import shutil
import sys
from harness_proof import Proof


def separate(data, label):
    result = copy.deepcopy(data)
    mapping = {s['id']: label + '-' + s['id'] for s in result['sources']}
    for source in result['sources']:
        source['id'] = mapping[source['id']]
        source['text'] += label
        source['digest'] = 'sha256:' + hashlib.sha256(source['text'].encode()).hexdigest()
    for query in result['queries']:
        query['id'] = label + '-' + query['id']
        query['family'] = label + '-' + query['family']
        for obligation in query['obligations']:
            obligation['source_id'] = mapping[obligation['source_id']]
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--source-store', type=Path, required=True)
    parser.add_argument('--source-study', default='ppc')
    parser.add_argument('--hidden-study')
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    proof = Proof(args.output, args.binary)
    registered = Path(__file__).resolve().parents[1] / 'research/context-selection'
    source = proof.call('source-readback', 'status', '--store', args.source_store, '--study-id', args.source_study)
    ref = source['snapshot']['events'][0]['campaign']['event']['manifest']
    def read_blob(reference):
        return (args.source_store / 'artifacts' / (reference['digest'][7:] + '.json')).read_bytes()
    manifest = json.loads(read_blob(ref))
    hidden_source = source if not args.hidden_study else proof.call('hidden-source', 'status', '--store', args.source_store, '--study-id', args.hidden_study)
    hidden_ref = hidden_source['snapshot']['events'][0]['campaign']['event']['manifest']
    hidden_manifest = json.loads(read_blob(hidden_ref))
    original = json.loads(read_blob(hidden_manifest['files']['benchmark.json']))
    for kind in ('dataset', 'source', 'family', 'case', 'disjoint'):
        case = args.output / kind
        case.mkdir()
        store = case / 'store'
        shutil.copytree(args.source_store, store)
        hidden = separate(original, 'hidden')
        if kind == 'dataset': hidden = copy.deepcopy(original)
        elif kind == 'source':
            hidden['sources'][0]['text'] = original['sources'][0]['text']
            hidden['sources'][0]['digest'] = original['sources'][0]['digest']
        elif kind == 'family': hidden['queries'][0]['family'] = original['queries'][0]['family']
        elif kind == 'case': hidden['queries'][0]['id'] = original['queries'][0]['id']
        for role, data in [('selection', separate(original, 'new-selection')),
                           ('exploration', separate(original, 'new-exploration')),
                           ('confirmation', hidden)]:
            root = case / role
            root.mkdir()
            for name in ('ranker.py', 'evaluator.py', 'protocol.py'):
                shutil.copyfile(registered / name, root / name)
            (root / 'benchmark.json').write_text(json.dumps(data))
            (root / 'baseline.json').write_text(json.dumps(manifest['baseline']))
        policy = case / 'proposer.json'
        policy.write_text(json.dumps(dict(schema_version=1, endpoint='http://127.0.0.1:1/v1/chat/completions', model='not-invoked', max_proposals=3, max_proposal_time_ms=1000)))
        harness = case / 'harness.json'
        harness.write_text(json.dumps(dict(schema_version=1, rounds=1, experience_studies=[args.source_study])))
        value = proof.call(kind, 'init', '--store', store, '--study-id', 'fresh',
                          '--benchmark-root', case / 'selection', '--python', sys.executable,
                          '--exploration-root', case / 'exploration', '--confirmation-root', case / 'confirmation',
                          '--proposer-config', policy, '--harness-policy', harness,
                          codes=(0,) if kind == 'disjoint' else (2,))
        proof.check(kind + '-never-dispatched', not (store / 'runs/fresh').exists())
        if kind == 'disjoint': proof.check('disjoint-capture-accepted', value['attempts'] == 0)
    proof.finish()


if __name__ == '__main__':
    main()
