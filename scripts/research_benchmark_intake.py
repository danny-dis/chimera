"""Bounded, offline, single-split annotation intake. Never qualifies human truth.

No inference, network, campaign execution or confirmation access is implemented.
Only structurally consistent exploration/selection packets may be exported.
"""
import argparse
from collections import Counter
from datetime import datetime, timezone
import hashlib
import itertools
import json
import os
from pathlib import Path, PurePosixPath
import re
import stat
import sys
from urllib.parse import urlsplit

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'research' / 'context-selection'))
from protocol import (bound_tree, byte_interval, exact_fields, integer, read_json,
                      require, sequence, string, tagged_digest, validate_manifest)
from ranker import admit_work

MAX_PACKET_BYTES = 2 * 1024 * 1024
COHORTS = ('lexical_decoys', 'multiple_sources', 'unicode', 'large_files')
PACKET_FIELDS = {'schema_version', 'origin', 'split', 'curator_id', 'sources', 'queries'}
SOURCE_FIELDS = {'id', 'path', 'text', 'digest', 'repository_url', 'commit_sha',
                 'license_id', 'license_url', 'lineage_id', 'source_snapshot_id',
                 'line_ending_policy', 'curator_id'}
QUERY_FIELDS = {'id', 'family', 'cohort', 'query', 'author_id', 'annotations'}
REVIEW_FIELDS = {'annotation_id', 'annotator_id', 'role', 'judgment', 'obligations',
                 'negative_search_record', 'required_fact', 'rationale',
                 'alternative_evidence_status', 'completed_at_utc', 'corpus_digest', 'query_digest'}
LIMITATIONS = [
    'Structural checks do not attest human identity, independence, annotation truth or license rights.',
    'Single-split intake does not establish cross-split lineage/family separation or hidden custody.',
    'No model search, campaign budget/domain enforcement or frozen-finalist bridge is implemented.',
    'Native campaign claims remain fixture conformance; no scientific/adoption qualification.',
]


def packet_identity(value, label):
    string(value, 128, label)
    require(re.fullmatch(r'[A-Za-z0-9._-]+', value) is not None,
            label + ': invalid identifier')
    return value


def packet_url(value, label):
    string(value, 4096, label)
    parsed = urlsplit(value)
    require(parsed.scheme == 'https' and bool(parsed.hostname)
            and not parsed.username and not parsed.password
            and not parsed.query and not parsed.fragment
            and not any(c.isspace() or ord(c) < 32 for c in value),
            label + ': expected credential-free HTTPS metadata URL')
    # URL validation is syntactic only. No retrieval or authenticity check occurs.


def packet_sources_digest(sources):
    raw = json.dumps(sources, sort_keys=True, separators=(',', ':'),
                     ensure_ascii=False, allow_nan=False).encode('utf-8')
    return tagged_digest(raw)


def packet_context_bytes(obligations):
    grouped = {}
    for item in obligations:
        grouped.setdefault(item['source_id'], []).append((item['start_byte'], item['end_byte']))
    merged = []
    for intervals in grouped.values():
        current = None
        for start, end in sorted(intervals):
            if current is not None and start <= current[1]:
                current = (current[0], max(current[1], end))
            else:
                if current is not None:
                    merged.append(current)
                current = (start, end)
        if current is not None:
            merged.append(current)
    return sum(end - start for start, end in merged) + max(0, len(merged) - 1)


def packet_query_digest(query):
    metadata = {k: query[k] for k in ('id', 'family', 'cohort', 'query', 'author_id')}
    raw = json.dumps(metadata, sort_keys=True, separators=(',', ':'),
                     ensure_ascii=False, allow_nan=False).encode('utf-8')
    return tagged_digest(raw)


def packet_review(review, sources, corpus_digest, query_digest, forbidden_actors, seen_ids, actor_roles):
    exact_fields(review, REVIEW_FIELDS, 'annotation')
    identity = packet_identity(review['annotation_id'], 'annotation_id')
    require(identity not in seen_ids, 'duplicate annotation identity')
    seen_ids.add(identity)
    actor = packet_identity(review['annotator_id'], 'annotator_id')
    require(actor not in forbidden_actors, 'author/curator cannot annotate own query')
    role = review['role']
    require(type(role) is str and role in ('annotator_a', 'annotator_b', 'adjudicator'),
            'invalid annotation role')
    require(actor_roles.setdefault(actor, role) == role, 'actor switched annotation roles')
    require(review['corpus_digest'] == corpus_digest, 'annotation source snapshot mismatch')
    require(review['query_digest'] == query_digest, 'annotation query identity mismatch')
    timestamp = review['completed_at_utc']
    string(timestamp, 64, 'completed_at_utc')
    try:
        completed = datetime.fromisoformat(timestamp.replace('Z', '+00:00'))
    except ValueError as error:
        raise ValueError('annotation completion time is invalid') from error
    require(completed.tzinfo is not None and completed.utcoffset().total_seconds() == 0,
            'annotation completion time must be UTC')
    string(review['rationale'], 8192, 'annotation rationale')
    require(bool(review['rationale'].strip()), 'annotation rationale is blank')
    judgment = review['judgment']
    require(type(judgment) is str and judgment in ('positive', 'negative'),
            'unresolved or invalid annotation judgment')
    obligations = sequence(review['obligations'], 128, 'annotation obligations')
    signatures = []
    for item in obligations:
        byte_interval(item, sources, 'annotation obligation')
        signatures.append((item['source_id'], item['start_byte'], item['end_byte']))
    require(len(signatures) == len(set(signatures)), 'duplicate annotation obligation')
    if judgment == 'positive':
        require(bool(obligations), 'positive annotation requires obligations')
        string(review['required_fact'], 8192, 'required fact')
        require(bool(review['required_fact'].strip()), 'required fact is blank')
        require(review['alternative_evidence_status'] == 'unique_required_set',
                'ambiguous alternative evidence is unsupported')
        require(review['negative_search_record'] == '', 'positive has negative search record')
        require(packet_context_bytes(obligations) <= 512, 'gold evidence exceeds 512-byte context')
    else:
        require(not obligations and review['required_fact'] == '',
                'negative annotation contains positive evidence')
        string(review['negative_search_record'], 8192, 'negative full-corpus search record')
        require(bool(review['negative_search_record'].strip()), 'negative search record is blank')
        require(review['alternative_evidence_status'] == 'not_applicable',
                'negative annotation has alternative evidence')
    return judgment, tuple(sorted(signatures))


def validate_benchmark_packet(packet):
    """Validate declared metadata and labels; never certify independent humans."""
    bound_tree(packet)
    exact_fields(packet, PACKET_FIELDS, 'annotation packet')
    integer(packet['schema_version'], 1, 1, 'packet schema_version')
    require(type(packet['origin']) is str
            and packet['origin'] in ('engineering_fixture', 'declared_human'),
            'unsupported packet origin')
    split = packet['split']
    require(type(split) is str and split in ('exploration', 'selection'),
            'confirmation/unknown split refused by offline intake')
    curator = packet_identity(packet['curator_id'], 'curator_id')
    sources = sequence(packet['sources'], 64, 'packet sources', nonempty=True)
    raw_sources, benchmark_sources, lineages = {}, [], set()
    total_bytes, snapshot_ids = 0, set()
    for source in sources:
        exact_fields(source, SOURCE_FIELDS, 'packet source')
        identity = packet_identity(source['id'], 'source.id')
        require(identity not in raw_sources, 'duplicate source identity')
        raw = string(source['text'], 16384, 'source text')
        require(source['digest'] == tagged_digest(raw), 'source digest mismatch')
        string(source['path'], 4096, 'source path')
        require(bool(source['path'].strip()), 'source metadata path is blank')
        path = PurePosixPath(source['path'])
        require(not path.is_absolute() and '\\' not in source['path']
                and not any(p in ('.', '..') for p in source['path'].split('/'))
                and ':' not in source['path'] and '\x00' not in source['path'],
                'invalid relative source metadata path')
        packet_url(source['repository_url'], 'repository_url')
        packet_url(source['license_url'], 'license_url')
        packet_identity(source['license_id'], 'license_id')
        require(type(source['commit_sha']) is str
                and re.fullmatch(r'[0-9a-f]{40}', source['commit_sha']) is not None,
                'source commit must be a literal full lowercase SHA-1 commit')
        lineages.add(packet_identity(source['lineage_id'], 'lineage_id'))
        snapshot = packet_identity(source['source_snapshot_id'], 'source_snapshot_id')
        require(snapshot not in snapshot_ids, 'duplicate source snapshot identity')
        snapshot_ids.add(snapshot)
        require(source['curator_id'] == curator, 'source curator mismatch')
        require(source['line_ending_policy'] == 'exact_utf8', 'unsupported source transformation')
        raw_sources[identity] = raw
        total_bytes += len(raw)
        benchmark_sources.append({k: source[k] for k in ('id', 'path', 'text', 'digest')})
    require(total_bytes <= 32768, 'split text byte limit')
    require(len(lineages) >= 2, 'split requires two declared source lineages')
    require(len({s['digest'] for s in sources}) == len(sources), 'duplicate source content')
    corpus_digest = packet_sources_digest(sources)
    per_cohort, negatives = (3, 4) if split == 'exploration' else (6, 8)
    expected_queries = per_cohort * len(COHORTS) + negatives
    queries = sequence(packet['queries'], expected_queries, 'packet queries', nonempty=True)
    require(len(queries) == expected_queries, 'incorrect split query allocation')
    benchmark_queries, seen_queries, annotation_ids, actor_roles = [], set(), set(), {}
    cohorts = Counter()
    disagreements, adjudications = 0, 0
    for query in queries:
        exact_fields(query, QUERY_FIELDS, 'packet query')
        identity = packet_identity(query['id'], 'query.id')
        require(identity not in seen_queries, 'duplicate query identity')
        seen_queries.add(identity)
        packet_identity(query['family'], 'query family')
        author = packet_identity(query['author_id'], 'query author')
        string(query['query'], 4096, 'query text')
        require(bool(query['query'].strip()), 'query text is blank')
        require(type(query['cohort']) is str and query['cohort'] in (*COHORTS, 'negative'),
                'unsupported query cohort')
        reviews = sequence(query['annotations'], 3, 'query annotations', nonempty=True)
        require(len(reviews) >= 2, 'missing independent review roles')
        by_role, signatures, actors = {}, {}, set()
        query_digest = packet_query_digest(query)
        for review in reviews:
            signature = packet_review(review, raw_sources, corpus_digest, query_digest,
                                      {curator, author}, annotation_ids, actor_roles)
            role = review['role']
            require(role not in by_role, 'duplicate review role')
            actor = review['annotator_id']
            require(actor not in actors, 'one person cannot fill multiple review roles')
            actors.add(actor)
            by_role[role], signatures[role] = review, signature
        require('annotator_a' in by_role and 'annotator_b' in by_role,
                'missing independent review roles')
        disagree = signatures['annotator_a'] != signatures['annotator_b']
        disagreements += int(disagree)
        require(not disagree or 'adjudicator' in by_role, 'unadjudicated annotation disagreement')
        role = 'adjudicator' if 'adjudicator' in by_role else 'annotator_a'
        adjudications += int(role == 'adjudicator')
        final = by_role[role]
        positive = final['judgment'] == 'positive'
        require(positive == (query['cohort'] != 'negative'), 'query cohort/judgment mismatch')
        cohorts[query['cohort']] += 1
        benchmark_queries.append(dict(id=identity, family=query['family'], cohort=query['cohort'],
                                      query=query['query'], obligations=final['obligations']))
    require(cohorts == Counter({**{c: per_cohort for c in COHORTS}, 'negative': negatives}),
            'incorrect positive/negative cohort allocation')
    benchmark = dict(schema_version=1, context_byte_budget=512,
                     sources=benchmark_sources, queries=benchmark_queries)
    validate_manifest(benchmark, trusted=True)
    sanitized = dict(schema_version=1, context_byte_budget=512, sources=benchmark_sources,
                     queries=[{k: q[k] for k in ('id', 'family', 'cohort', 'query')}
                              for q in benchmark_queries])
    validate_manifest(sanitized, trusted=False)
    # Check work admission for the whole approved domain, without ranking/scoring.
    for case, path, body, chunk, overlap, threshold in itertools.product(
            (False, True), (0, 1, 2, 4), (0, 1, 2, 4), (64, 128, 256), (0, 16, 32), (0, 2, 4, 8)):
        if path or body:
            admit_work(raw_sources, dict(case_sensitive=case, path_weight=path, body_weight=body,
                       chunk_bytes=chunk, overlap_bytes=overlap, min_match_score=threshold), expected_queries)
    return dict(benchmark=benchmark, ranker_input=sanitized, origin=packet['origin'], split=split,
                scientific_qualification=False, independence_verified=False,
                corpus_digest=corpus_digest,
                review_counts=dict(queries=expected_queries, double_annotated=expected_queries,
                                   disagreements_before_adjudication=disagreements,
                                   adjudications=adjudications),
                limitations=list(LIMITATIONS))


def packet_check_paths(path, input_file=False):
    absolute = Path(os.path.abspath(path))
    for current in (absolute, *absolute.parents):
        try:
            info = current.lstat()
        except FileNotFoundError:
            continue
        require(not stat.S_ISLNK(info.st_mode)
                and not (getattr(info, 'st_file_attributes', 0)
                         & getattr(stat, 'FILE_ATTRIBUTE_REPARSE_POINT', 0x400)),
                'linked/reparse intake paths are unsupported')
    if input_file:
        info = absolute.stat()
        require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1,
                'input must be an unlinked regular file')
        require(info.st_size <= MAX_PACKET_BYTES, 'packet exceeds intake byte limit')
    return absolute


def compile_benchmark_packet(packet_path, output):
    """Export checked exposed data with an exclusive final receipt, no overwrite."""
    source = packet_check_paths(packet_path, input_file=True)
    destination = packet_check_paths(output)
    # read_json already rejects recursive duplicate keys, nonfinite numbers,
    # excessive nesting/nodes and input growth beyond its own absolute bound.
    packet, raw = read_json(source)
    require(len(raw) <= MAX_PACKET_BYTES, 'packet exceeds intake byte limit')
    result = validate_benchmark_packet(packet)
    payloads = {'packet.json': raw}
    for name, key in [('benchmark.json', 'benchmark'), ('ranker-input.json', 'ranker_input')]:
        payloads[name] = (json.dumps(result[key], ensure_ascii=False, allow_nan=False,
                                   indent=2) + '\n').encode('utf-8')
    receipt = {k: v for k, v in result.items() if k not in ('benchmark', 'ranker_input')}
    receipt.update(schema_version=1, status='structurally_valid_unqualified', adoption_eligible=False,
                   cross_split_validation='not_performed',
                   packet_sha256=hashlib.sha256(raw).hexdigest(),
                   files_sha256={name: hashlib.sha256(data).hexdigest()
                                 for name, data in payloads.items()},
                   tool_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                   registered_inputs_sha256={name: hashlib.sha256((ROOT / 'research' / 'context-selection' / name).read_bytes()).hexdigest()
                                             for name in ('protocol.py', 'ranker.py')},
                   created_at_utc=datetime.now(timezone.utc).isoformat())
    # All semantic validation precedes output creation. A crash/I/O failure may
    # leave an incomplete directory; without the final receipt it is not accepted.
    destination.mkdir(parents=False, exist_ok=False)
    for name, data in payloads.items():
        with (destination / name).open('xb') as handle:
            handle.write(data)
            handle.flush()
            os.fsync(handle.fileno())
    receipt_bytes = (json.dumps(receipt, ensure_ascii=False, allow_nan=False, indent=2) + '\n').encode('utf-8')
    with (destination / 'intake-receipt.json').open('xb') as handle:
        handle.write(receipt_bytes)
        handle.flush()
        os.fsync(handle.fileno())
    return receipt


def intake_main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--packet', required=True, help='explicit exposed exploration/selection JSON packet')
    parser.add_argument('--output', required=True, help='new output directory; existing parent required')
    options = parser.parse_args(argv)
    try:
        receipt = compile_benchmark_packet(options.packet, options.output)
    except (ValueError, OSError, RecursionError, OverflowError, UnicodeError) as error:
        # Do not dump source text, labels or potentially credential-bearing URLs.
        message = str(error) if isinstance(error, ValueError) and not isinstance(error, UnicodeError) else type(error).__name__
        print('refused: ' + message, file=sys.stderr)
        return 2
    print(json.dumps(dict(status=receipt['status'], origin=receipt['origin'], split=receipt['split'],
                          scientific_qualification=False, adoption_eligible=False,
                          output=str(Path(options.output).absolute())), sort_keys=True))
    return 0


if __name__ == '__main__':
    raise SystemExit(intake_main())
