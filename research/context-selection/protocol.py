"""Strict data-only R5 protocol validation shared by two independent CLIs."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys

MAX_FILE_BYTES = 8 * 1024 * 1024
MAX_TEXT_BYTES = 1024 * 1024
MAX_DEPTH = 16
MAX_NODES = 100000
MAX_SOURCES = 256
MAX_QUERIES = 128
MAX_OBLIGATIONS = 128
MAX_CHUNKS = 2048
BUDGET = 512
CONFIG_KEYS = {'case_sensitive', 'path_weight', 'body_weight', 'min_match_score',
               'chunk_bytes', 'overlap_bytes'}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def exact_fields(value, fields, label):
    require(type(value) is dict and set(value) == set(fields),
            label + ': missing or unknown fields')


def integer(value, low, high, label):
    require(type(value) is int and low <= value <= high, label + ': invalid integer')
    return value


def string(value, max_bytes, label, nonempty=True):
    require(type(value) is str, label + ': expected string')
    raw = value.encode('utf-8', errors='strict')
    require(len(raw) <= max_bytes and (not nonempty or bool(raw)),
            label + ': invalid string size')
    return raw


def sequence(value, maximum, label, nonempty=False):
    require(type(value) is list and len(value) <= maximum and
            (not nonempty or bool(value)), label + ': invalid list cardinality')
    return value


def tagged_digest(raw):
    return 'sha256:' + hashlib.sha256(raw).hexdigest()


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, 'duplicate JSON key: ' + key)
        result[key] = value
    return result


def reject_constant(value):
    raise ValueError('nonfinite JSON value: ' + value)


def bound_tree(value):
    pending, count = [(value, 1)], 0
    while pending:
        item, depth = pending.pop()
        count += 1
        require(depth <= MAX_DEPTH and count <= MAX_NODES, 'JSON depth/node limit')
        if type(item) is dict:
            pending.extend((child, depth + 1) for child in item.values())
            for key in item:
                string(key, 4096, 'JSON key')
        elif type(item) is list:
            pending.extend((child, depth + 1) for child in item)
        elif type(item) is str:
            string(item, MAX_TEXT_BYTES, 'JSON string', nonempty=False)
        elif type(item) is float:
            # No protocol field accepts floats, including exponent overflow.
            raise ValueError('floating-point JSON values are not allowed')


def read_json(path):
    with Path(path).open('rb') as handle:
        raw = handle.read(MAX_FILE_BYTES + 1)
    require(len(raw) <= MAX_FILE_BYTES, 'JSON file size limit')
    value = json.loads(raw.decode('utf-8'), object_pairs_hook=unique_object,
                       parse_constant=reject_constant)
    bound_tree(value)
    return value, raw


def validate_config(config):
    exact_fields(config, CONFIG_KEYS, 'config')
    require(type(config['case_sensitive']) is bool, 'case_sensitive: expected bool')
    path = integer(config['path_weight'], 0, 16, 'path_weight')
    body = integer(config['body_weight'], 0, 16, 'body_weight')
    require(path or body, 'config weights cannot both be zero')
    integer(config['min_match_score'], 0, 1000000, 'min_match_score')
    size = integer(config['chunk_bytes'], 16, 65536, 'chunk_bytes')
    integer(config['overlap_bytes'], 0, size - 1, 'overlap_bytes')
    return config


def byte_interval(interval, sources, label):
    exact_fields(interval, {'source_id', 'start_byte', 'end_byte'}, label)
    identity = interval['source_id']
    string(identity, 128, label + '.source_id')
    require(identity in sources, label + ': unknown source ID')
    raw = sources[identity]
    start = integer(interval['start_byte'], 0, len(raw), label + '.start_byte')
    end = integer(interval['end_byte'], 0, len(raw), label + '.end_byte')
    require(start < end, label + ': empty or reversed interval')
    for position in (start, end):
        require(position == len(raw) or raw[position] & 0xC0 != 0x80,
                label + ': split UTF-8 boundary')
    return raw[start:end]


def validate_manifest(document, trusted):
    exact_fields(document, {'schema_version', 'context_byte_budget', 'sources', 'queries'}, 'manifest')
    integer(document['schema_version'], 1, 1, 'schema_version')
    integer(document['context_byte_budget'], BUDGET, BUDGET, 'context_byte_budget')
    sources = {}
    for item in sequence(document['sources'], MAX_SOURCES, 'sources', nonempty=True):
        exact_fields(item, {'id', 'path', 'text', 'digest'}, 'source')
        identity = item['id']
        string(identity, 128, 'source.id')
        require(identity not in sources, 'duplicate source ID')
        string(item['path'], 4096, 'source.path')
        raw = string(item['text'], MAX_TEXT_BYTES, 'source.text', nonempty=False)
        digest = item['digest']
        require(type(digest) is str and re.fullmatch(r'sha256:[0-9a-f]{64}', digest)
                and digest == tagged_digest(raw), 'source digest mismatch or invalid tag')
        sources[identity] = raw
    identities, positives, negatives = set(), 0, 0
    for query in sequence(document['queries'], MAX_QUERIES, 'queries', nonempty=True):
        fields = {'id', 'family', 'cohort', 'query'}
        exact_fields(query, fields | ({'obligations'} if trusted else set()), 'query')
        for field in ('id', 'family', 'cohort'):
            string(query[field], 128, 'query.' + field)
        string(query['query'], 4096, 'query.query')
        require(query['id'] not in identities, 'duplicate query ID')
        identities.add(query['id'])
        if trusted:
            obligations = sequence(query['obligations'], MAX_OBLIGATIONS, 'obligations')
            seen = set()
            for obligation in obligations:
                byte_interval(obligation, sources, 'obligation')
                key = (obligation['source_id'], obligation['start_byte'], obligation['end_byte'])
                require(key not in seen, 'duplicate obligation')
                seen.add(key)
            positives += bool(obligations)
            negatives += not obligations
    if trusted:
        require(positives and negatives, 'benchmark requires positive and negative queries')
    return sources


def write_evidence(path, value):
    raw = (json.dumps(value, ensure_ascii=False, allow_nan=False, indent=2) + '\n').encode('utf-8')
    require(len(raw) <= MAX_FILE_BYTES, 'output file size limit')
    # Exclusive creation protects prior evidence, including input/output aliases.
    with Path(path).open('xb') as handle:
        handle.write(raw)


def run_cli(arguments, operation):
    parser = argparse.ArgumentParser(description=operation.__doc__)
    for argument in arguments:
        parser.add_argument('--' + argument, required=True)
    parser.add_argument('--output', required=True)
    options = parser.parse_args()
    try:
        documents, raw = {}, {}
        for argument in arguments:
            documents[argument], raw[argument] = read_json(getattr(options, argument))
        result = operation(documents, raw)
        write_evidence(options.output, result)
    except (ValueError, OSError, RecursionError, OverflowError) as error:
        print('refused: ' + str(error), file=sys.stderr)
        return 2
    return 0
