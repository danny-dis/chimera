"""Independent CLI test fixtures; never import scorer or ranker code."""
import copy
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
CONFIG = dict(case_sensitive=False, path_weight=1, body_weight=2,
              min_match_score=1, chunk_bytes=64, overlap_bytes=8)


def source(identity, text, path=None):
    return dict(id=identity, path=path or identity + '.txt', text=text,
                digest='sha256:' + hashlib.sha256(text.encode('utf-8')).hexdigest())


def fixture():
    sources = [source('a', 'prefix ALPHA evidence suffix'),
               source('b', 'préface 世界 preuve fin')]
    obligations = []
    for item, required in zip(sources, ['ALPHA evidence', '世界 preuve']):
        raw, needle = item['text'].encode(), required.encode()
        start = raw.index(needle)
        obligations.append(dict(source_id=item['id'], start_byte=start,
                                end_byte=start + len(needle)))
    return dict(schema_version=1, context_byte_budget=512, sources=sources,
                queries=[dict(id='p', family='complete-pair', cohort='multiple_sources',
                              query='ALPHA 世界', obligations=obligations),
                         dict(id='n', family='absent-term', cohort='negative',
                              query='unfindable', obligations=[])])


def chunk(benchmark, identity, start=0, end=None):
    item = next(s for s in benchmark['sources'] if s['id'] == identity)
    raw = item['text'].encode()
    end = len(raw) if end is None else end
    return dict(source_id=identity, start_byte=start, end_byte=end,
                text=raw[start:end].decode('utf-8'))


def selections(benchmark, chunks=None, negative=None):
    entries = [dict(query_id='p', chunks=chunks or []),
               dict(query_id='n', chunks=negative or [])]
    for entry in entries:
        entry['packed_context'] = '\n'.join(c['text'] for c in entry['chunks'])
    return dict(schema_version=1, query_results=entries)


class CLITest(unittest.TestCase):
    def invoke(self, script, documents, existing=None):
        with tempfile.TemporaryDirectory(prefix='.test-', dir=ROOT) as directory:
            directory = Path(directory)
            arguments = []
            raw_docs = {}
            for flag, document in documents.items():
                path = directory / (flag + '.json')
                raw = document if isinstance(document, bytes) else json.dumps(
                    document, ensure_ascii=False).encode('utf-8')
                path.write_bytes(raw)
                raw_docs[flag] = raw
                arguments.extend(['--' + flag, str(path)])
            output = directory / 'output.json'
            if existing is not None:
                output.write_bytes(existing)
            result = subprocess.run([sys.executable, '-I', str(ROOT / script),
                                     *arguments, '--output', str(output)],
                                    cwd=ROOT, capture_output=True, timeout=30)
            payload = output.read_bytes() if output.exists() else None
            return result, payload, raw_docs

    def accepted(self, script, documents):
        result, payload, raw = self.invoke(script, documents)
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors='replace'))
        self.assertIsNotNone(payload)
        return json.loads(payload), raw

    def refused(self, script, documents):
        result, payload, _ = self.invoke(script, documents)
        self.assertNotEqual(result.returncode, 0)
        self.assertIsNone(payload, 'invalid input must not create score evidence')
