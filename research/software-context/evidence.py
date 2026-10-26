"""Bounded cooperative subprocess evidence for the software-context verifier."""
import hashlib
import json
from pathlib import Path
import sys
import time

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'research/factory-bridge'))
from bridge_common import capture, parse_json

STREAM_LIMIT = 8 * 1024 * 1024


def digest_file(path):
    hasher = hashlib.sha256()
    with Path(path).open('rb') as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b''):
            hasher.update(chunk)
    return 'sha256:' + hasher.hexdigest()


def save_json(path, value):
    raw = (json.dumps(value, ensure_ascii=False, allow_nan=False, indent=2) + '\n').encode('utf-8')
    with Path(path).open('xb') as handle:
        handle.write(raw)


class Evidence:
    def __init__(self, root, binary, identity):
        self.root, self.binary, self.identity = root, binary, identity
        self.commands, self.checks = [], []
        self.error, self.completed = None, False

    def save(self):
        valid = self.checks and all(c['passed'] for c in self.checks)
        status = 'failed' if self.error else 'passed' if self.completed and valid else 'running'
        value = dict(schema_version=1, status=status,
                     scope='Single-split software engineering diagnostic; no heldout or scientific claim.',
                     binary=str(self.binary), binary_sha256=self.identity,
                     adoption_eligible=False, scientific_discovery_claimed=False,
                     heldout_claimed=False, checks=self.checks, check_count=len(self.checks),
                     commands=self.commands, error=self.error)
        # A progress receipt, not immutable input provenance.
        temporary = self.root / 'receipt.pending'
        temporary.write_text(json.dumps(value, indent=2) + '\n', encoding='utf-8')
        temporary.replace(self.root / 'receipt.json')

    def check(self, name, passed):
        self.checks.append(dict(name=name, passed=bool(passed)))
        if not passed:
            self.error = 'failed check: ' + name
        self.save()
        if not passed:
            raise ValueError(self.error)

    def run(self, argv, timeout=120, expect_json=True):
        argv = list(map(str, argv))
        directory = self.root / ('command-%03d' % len(self.commands))
        start = time.monotonic()
        failure, code, value = None, None, None
        unknown = True
        try:
            result = capture(argv, directory, timeout, limit=STREAM_LIMIT)
            code, unknown = result['exit_code'], result['unknown_effect']
            if result['timed_out']:
                failure = 'command time limit'
            elif result['output_limit_exceeded']:
                failure = 'command stream size limit'
            elif unknown:
                failure = 'command effects unknown'
            elif code != 0:
                failure = 'command exited ' + str(code)
            elif expect_json:
                value = parse_json(result['stdout'])
        except (Exception, KeyboardInterrupt) as error:
            failure = type(error).__name__ + ': ' + str(error)
        finally:
            self.commands.append(dict(argv=argv, exit_code=code,
                                      elapsed_seconds=time.monotonic() - start,
                                      stdout=(directory / 'stdout.bin').relative_to(self.root).as_posix(),
                                      stderr=(directory / 'stderr.bin').relative_to(self.root).as_posix(),
                                      process=(directory / 'process.json').relative_to(self.root).as_posix(),
                                      unknown_effect=unknown, failure=failure))
            self.error = failure
            self.save()
        if failure:
            raise ValueError(failure)
        return value
