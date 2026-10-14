"""Independent obligation scorer. Does not import or reuse ranking logic."""
from pathlib import Path
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from protocol import (MAX_CHUNKS, MAX_QUERIES, byte_interval, exact_fields,
                      integer, require, run_cli, sequence, string, tagged_digest,
                      validate_manifest)


def verified_selections(document, benchmark, sources):
    exact_fields(document, {'schema_version', 'query_results'}, 'selections')
    integer(document['schema_version'], 1, 1, 'selections.schema_version')
    expected = {query['id'] for query in benchmark['queries']}
    verified = {}
    for result in sequence(document['query_results'], MAX_QUERIES, 'query_results'):
        exact_fields(result, {'query_id', 'chunks', 'packed_context'}, 'query_result')
        identity = result['query_id']
        string(identity, 128, 'query_result.query_id')
        require(identity in expected, 'unknown query ID')
        require(identity not in verified, 'duplicate query ID in selections')
        texts, ranges = [], {}
        for chunk in sequence(result['chunks'], MAX_CHUNKS, 'chunks'):
            exact_fields(chunk, {'source_id', 'start_byte', 'end_byte', 'text'}, 'chunk')
            interval = {field: chunk[field] for field in ('source_id', 'start_byte', 'end_byte')}
            raw = byte_interval(interval, sources, 'chunk')
            text = string(chunk['text'], benchmark['context_byte_budget'], 'chunk.text')
            require(text == raw, 'fabricated or mismatched chunk text')
            texts.append(chunk['text'])
            ranges.setdefault(chunk['source_id'], []).append((chunk['start_byte'], chunk['end_byte']))
        packed = string(result['packed_context'], benchmark['context_byte_budget'],
                        'packed_context', nonempty=False)
        require(result['packed_context'] == '\n'.join(texts), 'packed_context mismatch')
        require(len(packed) <= benchmark['context_byte_budget'], 'packed context over budget')
        verified[identity] = (ranges, bool(packed))
    require(set(verified) == expected, 'missing query coverage')
    return verified


def covers(obligation, ranges):
    cursor = obligation['start_byte']
    for start, end in sorted(ranges.get(obligation['source_id'], [])):
        if end <= cursor:
            continue
        if start > cursor:
            return False
        cursor = max(cursor, end)
        if cursor >= obligation['end_byte']:
            return True
    return False


def evaluate(documents, raw):
    """Validate every selection, then score complete trusted byte intervals."""
    benchmark = documents['benchmark']
    sources = validate_manifest(benchmark, trusted=True)
    verified = verified_selections(documents['selections'], benchmark, sources)
    results, recalls, cohorts = [], [], {}
    satisfied_total, negatives, false_positives = 0, 0, 0
    for query in benchmark['queries']:
        ranges, nonempty = verified[query['id']]
        obligations = query['obligations']
        satisfied = sum(covers(obligation, ranges) for obligation in obligations)
        recall = satisfied / len(obligations) if obligations else None
        false_positive = bool(not obligations and nonempty)
        results.append(dict(query_id=query['id'], cohort=query['cohort'],
                            obligations_total=len(obligations), obligations_satisfied=satisfied,
                            recall=recall, false_positive=false_positive))
        satisfied_total += satisfied
        false_positives += false_positive
        if obligations:
            recalls.append(recall)
            cohorts.setdefault(query['cohort'], []).append(recall)
        else:
            negatives += 1
    summary = dict(macro_obligation_recall=sum(recalls) / len(recalls),
                   negative_false_positive_count=false_positives,
                   positive_queries=len(recalls), negative_queries=negatives,
                   fully_satisfied_obligations=satisfied_total,
                   cohort_recalls={name: sum(values) / len(values)
                                   for name, values in sorted(cohorts.items())})
    return dict(schema_version=1, benchmark_digest=tagged_digest(raw['benchmark']),
                query_results=results, summary=summary)


if __name__ == '__main__':
    raise SystemExit(run_cli(('benchmark', 'selections'), evaluate))
