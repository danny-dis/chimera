"""Run a real model through Ghost; independently check the retained candidate.

Uses a disposable repository. Never passes the held-out checker to the worker.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

from verify_local_api import git

SPEC = """# Spec: ASCII Unicode slug

## Goal
Create slug.py exporting slugify(value: str) -> str using only Python's standard library.
Casefold the input, apply Unicode NFKD, remove combining marks, then replace every
run outside ASCII a-z and 0-9 with one hyphen. Strip leading and trailing hyphens.
Raise TypeError for non-string input. Modify only slug.py; do not commit or push.

## Acceptance Criteria
- [ ] slugify('Hello, World!') returns 'hello-world'
- [ ] slugify('Café déjà vu') returns 'cafe-deja-vu'
- [ ] slugify('Straße') returns 'strasse'
- [ ] slugify('') returns an empty string
- [ ] slugify(123) raises TypeError
"""

VISIBLE = """import importlib.util
from pathlib import Path
module = importlib.util.spec_from_file_location('candidate', Path.cwd() / 'slug.py')
implementation = importlib.util.module_from_spec(module)
module.loader.exec_module(implementation)
f = implementation.slugify
for value, expected in [('Hello, World!', 'hello-world'), ('Café déjà vu', 'cafe-deja-vu'), ('Straße', 'strasse'), ('', '')]:
    assert f(value) == expected, (value, f(value), expected)
try:
    f(123)
except TypeError:
    pass
else:
    raise AssertionError('non-string input accepted')
print('Visible checks passed')
"""

STRING_CASES = [('', ''), ('!!!', ''), (' A---B ', 'a-b'), ('a_b.c', 'a-b-c'),
                ('Cafe\u0301', 'cafe'), ('İstanbul', 'istanbul'), ('ﬃ', 'ffi'),
                ('Ｆｏｏ １２３', 'foo-123'), ('Ⅳ', 'iv'), ('ßẞ', 'ssss'),
                ('Æther', 'ther'), ('hello—world', 'hello-world'), ('a🙂b', 'a-b'),
                ('中文', ''), ('x中文y', 'x-y'), ('0 42', '0-42'),
                ('Crème brûlée', 'creme-brulee'), ('ñandú', 'nandu')]
TYPE_CASES = ['NoneType', 'int', 'list', 'bytes']

HELDOUT = """import importlib.util,json,re
from pathlib import Path
module = importlib.util.spec_from_file_location('candidate', Path.cwd() / 'slug.py')
implementation = importlib.util.module_from_spec(module)
module.loader.exec_module(implementation)
f = implementation.slugify
cases = __STRING_CASES__
checks=[]
for value,expected in cases:
    actual=f(value)
    checks.append({'input': value, 'expected': expected, 'actual': actual,
                   'pass': actual == expected and f(actual) == actual and bool(re.fullmatch(r'[a-z0-9]*(?:-[a-z0-9]+)*', actual))})
for value in [None,123,[],b'a']:
    try:
        f(value)
    except TypeError:
        passed=True
    else:
        passed=False
    checks.append({'input_type': type(value).__name__, 'pass': passed})
print(json.dumps({'checks':checks,'passed':sum(c['pass'] for c in checks),'total':len(checks)},ensure_ascii=True))
raise SystemExit(0 if all(c['pass'] for c in checks) else 1)
""".replace('__STRING_CASES__', repr(STRING_CASES))


def acceptance_pass(report):
    heldout = report.get('heldout', {})
    if not isinstance(heldout, dict):
        return False
    checks = heldout.get('checks', [])
    expected_count = len(STRING_CASES) + len(TYPE_CASES)
    if (not isinstance(checks, list) or len(checks) != expected_count
            or type(heldout.get('passed')) is not int or type(heldout.get('total')) is not int
            or heldout['passed'] != expected_count or heldout['total'] != expected_count
            or any(not isinstance(c, dict) or c.get('pass') is not True for c in checks)):
        return False
    for check, (value, expected) in zip(checks, STRING_CASES):
        if (check.get('input') != value or check.get('expected') != expected
                or check.get('actual') != expected):
            return False
    if [c.get('input_type') for c in checks[len(STRING_CASES):]] != TYPE_CASES:
        return False
    return (report['factory_exit'] == 0 and report['heldout_exit'] == 0
            and report['primary_unchanged'] and report['changed_files'] == ['slug.py']
            and report['verification_inputs_unchanged'] and report['candidate_committed']
            and report['evidence_retained'] and report['run_pass'])


def prepare_worker_profile(program, model, steps, repo, root):
    """One operator preflight; workers consume a pinned names-only overlay."""
    resolved = shutil.which(program)
    if resolved is None or Path(resolved).suffix.lower() in {'.cmd', '.bat'}:
        raise ValueError('Free profile requires a native OpenCode executable')
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'examples/workers'))
    try:
        from opencode_frozen_profile import prepare_profile
    finally:
        del sys.path[0]
    env = dict(os.environ, OPENCODE_CONFIG_CONTENT=json.dumps({'snapshot': False}),
               PWD=repo.as_posix(), TERMINAL_CWD=str(repo))
    path = root / 'free-worker-profile.json'
    return path, prepare_profile(resolved, model, steps, repo, env, path)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--cli', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--model', default='opencode/longcat-2.5-preview-free')
    parser.add_argument('--program', help='OpenCode executable; use a native executable on Windows')
    parser.add_argument('--adapter', choices=['opencode', 'ollama'], default='opencode')
    parser.add_argument('--endpoint', help='Literal loopback Ollama endpoint, without API path')
    parser.add_argument('--expected-digest', help='Pinned installed Ollama model digest')
    parser.add_argument('--free-only', action='store_true', help='Opt in to the bounded free-SKU OpenCode worker profile')
    parser.add_argument('--max-agent-steps', type=int, help='Build agent iterations in free-only mode; worker validates 1..16')
    parser.add_argument('--inference-source', choices=['unverified-local-service', 'scripted-fixture'],
                        default='unverified-local-service', help='Operator-declared provenance, not attestation')
    args = parser.parse_args()
    if args.free_only and args.adapter != 'opencode':
        parser.error('--free-only requires the opencode adapter')
    if args.max_agent_steps is not None and not args.free_only:
        parser.error('--max-agent-steps requires --free-only')
    if args.free_only and not args.program:
        parser.error('--free-only requires an explicit native --program')
    if args.adapter == 'ollama' and (not args.endpoint or not args.expected_digest or args.program):
        parser.error('Ollama requires --endpoint and --expected-digest, and forbids --program')
    root = args.output.resolve()
    root.mkdir(parents=True, exist_ok=False)
    repo = root / 'target'
    repo.mkdir()
    git(repo, 'init')
    git(repo, 'config', 'user.name', 'Ghost model probe')
    git(repo, 'config', 'user.email', 'probe@localhost')
    git(repo, 'config', 'commit.gpgsign', 'false')
    git(repo, 'config', 'core.autocrlf', 'false')
    (repo / '.gitignore').write_text('.ghost/\n__pycache__/\n', encoding='utf-8')
    (repo / 'README.md').write_text('Disposable model acceptance fixture\n', encoding='utf-8')
    git(repo, 'add', '.gitignore', 'README.md')
    git(repo, 'commit', '-qm', 'fixture baseline')
    original_head = git(repo, 'rev-parse', 'HEAD')
    spec = root / 'spec.md'
    spec.write_text(SPEC, encoding='utf-8')
    visible = root / 'visible.py'
    visible.write_text(VISIBLE, encoding='utf-8')
    check_plan = {
        'schema_version': 1, 'policy_id': 'trusted-local-visible-slug-v1',
        'checks': [{'criterion_id': f'criterion-{index + 1}',
                    'criterion_text': line.removeprefix('- [ ] ').strip(),
                    'evaluator_id': f'visible-slug-check-{index + 1}',
                    'command': '"' + sys.executable.replace('\\', '/') + '" "' + visible.as_posix() + '"'}
                   for index, line in enumerate(line for line in SPEC.splitlines()
                                                if line.startswith('- [ ] '))]
    }
    checks = Path(str(spec) + '.checks.json')
    check_bytes = json.dumps(check_plan, indent=2).encode('utf-8')
    checks.write_bytes(check_bytes)
    adapter = Path(__file__).resolve().parents[1] / f'examples/workers/{args.adapter}_worker.py'
    command = [str(args.cli.resolve()), 'run', '--spec', str(spec), '--repo', str(repo),
               '--runtime', 'custom:' + args.adapter, '--worker-program', sys.executable,
               '--worker-arg=' + str(adapter), '--worker-arg=--model', '--worker-arg=' + args.model,
               '--worker-timeout-secs', '240', '--allow-trusted-local',
               '--test-cmd', '"' + sys.executable.replace('\\', '/') + '" "' + visible.as_posix() + '"']
    if args.program:
        command.extend(['--worker-arg=--program', '--worker-arg=' + args.program])
    frozen_profile = None
    frozen_digest = None
    if args.free_only:
        steps = 8 if args.max_agent_steps is None else args.max_agent_steps
        frozen_profile, frozen_digest = prepare_worker_profile(args.program, args.model, steps, repo, root)
        command.extend(['--worker-arg=--free-only', '--worker-arg=--max-agent-steps',
                        '--worker-arg=' + str(steps), '--worker-arg=--frozen-free-profile',
                        '--worker-arg=' + str(frozen_profile), '--worker-arg=--frozen-free-profile-sha256',
                        '--worker-arg=' + frozen_digest])
    if args.adapter == 'ollama':
        command.extend(['--worker-arg=--endpoint', '--worker-arg=' + args.endpoint,
                        '--worker-arg=--expected-digest', '--worker-arg=' + args.expected_digest,
                        '--worker-arg=--file', '--worker-arg=slug.py'])
    env = os.environ.copy()
    env.pop('GHOST_API_TOKEN', None)
    env.pop('GHOST_SERVER_URL', None)
    with (root / 'factory.log').open('wb') as log:
        result = subprocess.run(command, cwd=root, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=1000)
    logs = list((repo / '.ghost/runs').glob('*.jsonl'))
    report = {'model': args.model, 'adapter': args.adapter,
              'inference_source': args.inference_source if args.adapter == 'ollama' else 'external-worker-unverified',
              'inference_attested': False,
              'factory_exit': result.returncode, 'artifact_root': str(root)}
    if len(logs) != 1:
        raise AssertionError('Expected one retained run record')
    events = [json.loads(line) for line in logs[0].read_text(encoding='utf-8').splitlines()]
    candidate = Path(next(e['path'] for e in events if e['kind'] == 'worktree_created'))
    heldout = subprocess.run([sys.executable, '-c', HELDOUT], cwd=candidate,
                             capture_output=True, text=True, timeout=30)
    report.update(run_log=str(logs[0]), candidate=str(candidate), heldout_exit=heldout.returncode,
                  primary_unchanged=git(repo, 'rev-parse', 'HEAD') == original_head and git(repo, 'status', '--porcelain') == '',
                  changed_files=git(candidate, 'diff', '--name-only', original_head).splitlines())
    try:
        report['heldout'] = json.loads(heldout.stdout)
    except json.JSONDecodeError:
        report['heldout_error'] = heldout.stderr
    report.update(
        program=sys.executable if args.adapter == 'ollama' else args.program or 'opencode',
        verification_inputs_unchanged=(spec.read_text(encoding='utf-8') == SPEC
                                       and visible.read_text(encoding='utf-8') == VISIBLE
                                       and checks.read_bytes() == check_bytes
                                       and (frozen_profile is None or hashlib.sha256(frozen_profile.read_bytes()).hexdigest() == frozen_digest)),
        candidate_committed=(git(candidate, 'rev-parse', 'HEAD') != original_head
                             and git(candidate, 'status', '--porcelain') == ''),
        evidence_retained=all(logs[0].with_suffix(suffix).is_file()
                              and logs[0].with_suffix(suffix).stat().st_size > 0
                              for suffix in ['.patch', '.evidence.md']),
        run_pass=events[-1].get('kind') == 'run_finished' and events[-1].get('verdict') == 'pass')
    report['pass'] = acceptance_pass(report)
    (root / 'report.json').write_text(json.dumps(report, indent=2), encoding='utf-8')
    print(json.dumps(report, indent=2))
    return 0 if report['pass'] else 1


if __name__ == '__main__':
    try:
        raise SystemExit(main())
    except subprocess.TimeoutExpired:
        print('Factory verification timed out; inspect retained work before continuing.', file=sys.stderr)
        raise SystemExit(75)
