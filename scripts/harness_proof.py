"""Retained, source-bound receipts for the native harness qualification."""
import hashlib
import json
from pathlib import Path
import subprocess
import time


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def sources(repo):
    roots = ('crates/ghost-research', 'crates/ghost-research-cli',
             'crates/ghost-process', 'crates/ghost-storage', 'research', 'scripts')
    files = [p for root in roots for p in (repo / root).rglob('*')
             if p.is_file() and p.suffix in ('.rs', '.py', '.toml', '.json')
             and '__pycache__' not in p.parts]
    files += [repo / 'Cargo.toml', repo / 'Cargo.lock']
    return {p.relative_to(repo).as_posix(): digest(p) for p in sorted(files)}


class Proof:
    def __init__(self, root, binary):
        self.root, self.binary = root, binary.resolve()
        self.repo = Path(__file__).resolve().parents[1]
        self.before = sources(self.repo)
        self.binary_hash = digest(self.binary)
        self.checks, self.commands = [], []
        self.completed = False
        self.save()

    def save(self):
        value = dict(passed=self.completed and all(c['passed'] for c in self.checks),
                     checks=self.checks, commands=self.commands, source_before=self.before,
                     binary=str(self.binary), binary_sha256=self.binary_hash,
                     evidence_kind='protocol_conformance_not_model_inference',
                     real_model_qualified=False, scientific_efficacy=False,
                     automatic_adoption=False)
        (self.root / 'receipt.json').write_text(json.dumps(value, indent=2), encoding='utf-8')
        return value

    def check(self, name, condition):
        if any(c['name'] == name for c in self.checks):
            raise AssertionError('duplicate check identity: ' + name)
        self.checks.append(dict(name=name, passed=bool(condition)))
        self.save()
        if not condition:
            raise AssertionError(name)

    def call(self, label, *argv, codes=(0,)):
        if any(c['label'] == label for c in self.commands):
            raise AssertionError('duplicate command identity: ' + label)
        command = [str(self.binary), *map(str, argv)]
        started = time.monotonic()
        try:
            result = subprocess.run(command, capture_output=True, timeout=600)
        except subprocess.TimeoutExpired as error:
            (self.root / (label + '.stdout')).write_bytes(error.stdout or b'')
            (self.root / (label + '.stderr')).write_bytes(error.stderr or b'')
            self.commands.append(dict(label=label, argv=command, returncode=None,
                                      elapsed_seconds=time.monotonic() - started,
                                      status='observation_timeout_not_a_pass'))
            self.check(label + '-within-observer-bound', False)
            raise
        (self.root / (label + '.stdout')).write_bytes(result.stdout)
        (self.root / (label + '.stderr')).write_bytes(result.stderr)
        self.commands.append(dict(label=label, argv=command, returncode=result.returncode,
                                  elapsed_seconds=time.monotonic() - started,
                                  stdout_sha256=hashlib.sha256(result.stdout).hexdigest(),
                                  stderr_sha256=hashlib.sha256(result.stderr).hexdigest()))
        self.check(label + '-exit', result.returncode in codes)
        return json.loads(result.stdout) if result.stdout.strip() else None

    def finish(self):
        self.check('binary-identity-unchanged', digest(self.binary) == self.binary_hash)
        self.check('source-identity-unchanged', sources(self.repo) == self.before)
        self.completed = True
        value = self.save()
        print(json.dumps(dict(passed=value['passed'], checks=len(self.checks),
                              receipt=str(self.root / 'receipt.json'))))
