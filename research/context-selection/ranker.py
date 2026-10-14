"""Deterministic, label-blind lexical context selector. Python stdlib only."""
from pathlib import Path
import re
import sys
sys.dont_write_bytecode = True
# -I intentionally excludes the script directory; add only our trusted helper.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from protocol import run_cli, validate_config, validate_manifest

MAX_WINDOW_VISITS = 50000


def tokens(text, case_sensitive):
    return set(re.findall(r'\w+', text if case_sensitive else text.casefold()))


def windows(raw, chunk_bytes, overlap_bytes):
    start = 0
    while start < len(raw):
        end = min(len(raw), start + chunk_bytes)
        while end < len(raw) and raw[end] & 0xC0 == 0x80:
            end -= 1
        yield start, end
        if end == len(raw):
            break
        start = max(start + 1, end - overlap_bytes)
        while raw[start] & 0xC0 == 0x80:
            start += 1


def admit_work(raw_sources, config, query_count):
    # UTF-8 end alignment can shorten a full window by at most three bytes.
    stride = max(1, config['chunk_bytes'] - config['overlap_bytes'] - 3)
    visits = sum((len(raw) + stride - 1) // stride for raw in raw_sources.values())
    visits *= query_count
    if visits > MAX_WINDOW_VISITS:
        raise ValueError(f'workload exceeds {MAX_WINDOW_VISITS} window visits '
                         f'(conservative estimate: {visits})')


def select_query(query, sources, raw_sources, config, budget):
    wanted = tokens(query['query'], config['case_sensitive'])
    ranked = []
    for source in sources:
        path_score = config['path_weight'] * len(
            wanted & tokens(source['path'], config['case_sensitive']))
        raw = raw_sources[source['id']]
        for start, end in windows(raw, config['chunk_bytes'], config['overlap_bytes']):
            if end - start > budget:
                continue
            text = raw[start:end].decode('utf-8')
            score = path_score + config['body_weight'] * len(
                wanted & tokens(text, config['case_sensitive']))
            if score >= config['min_match_score']:
                ranked.append((-score, source['id'], start, end))
    ranked.sort()
    chunks, used = [], 0
    for _, identity, start, end in ranked:
        cost = end - start + bool(chunks)
        if used + cost <= budget:
            text = raw_sources[identity][start:end].decode('utf-8')
            chunks.append(dict(source_id=identity, start_byte=start, end_byte=end, text=text))
            used += cost
    return dict(query_id=query['id'], chunks=chunks,
                packed_context='\n'.join(chunk['text'] for chunk in chunks))


def rank(documents, raw):
    """Select context from sanitized input without reading trusted labels."""
    config = validate_config(documents['config'])
    document = documents['input']
    sources = validate_manifest(document, trusted=False)
    admit_work(sources, config, len(document['queries']))
    results = [select_query(query, document['sources'], sources, config,
                            document['context_byte_budget']) for query in document['queries']]
    return dict(schema_version=1, query_results=results)


if __name__ == '__main__':
    raise SystemExit(run_cli(('input', 'config'), rank))
