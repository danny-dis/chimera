"""Freeze a fresh real Factory coding slice; no product source authored here."""
from pathlib import Path
import hashlib
import json
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parent
OLD = ROOT.with_name('mote-factory-night-20261024')
BASE = '70ec4184af2c8e2ab627d824f3b247620a4f0324'
CLI = Path('C:/Users/pc/Documents/projects/ghost-factory/.agent-work/bounded-repair-resume/final-v1-frozen/ghost-cli.exe')
PY = 'C:/Users/pc/AppData/Local/hermes/hermes-agent/venv/Scripts/python.exe'


def prepare(name, source, spec_text, owned, checker_source=None):
    assert not (ROOT / 'active-generation.json').exists(), 'Unresolved active generation'
    gen = ROOT / name
    control = gen / 'control'
    control.mkdir(parents=True, exist_ok=False)
    seed = gen / 'seed'
    subprocess.run(['git', 'clone', '--no-hardlinks', '--local', str(source), str(seed)], check=True)
    assert not subprocess.check_output(['git', '-C', str(seed), 'status', '--porcelain'])
    baseline = {p.relative_to(seed).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
                for p in seed.rglob('*') if p.is_file() and '.git' not in p.parts}
    for key, value in [('baseline.json', baseline), ('owned-files.json', owned)]:
        (control / key).write_text(json.dumps(value, indent=2), encoding='utf-8')
    (control / 'owned.md').write_text(spec_text, encoding='utf-8')
    shutil.copyfile(OLD / 'product04/control/check_product.py', control / 'gate_support.py')
    shutil.copyfile(checker_source or OLD / 'product08/control/check_product.py', control / 'check_product.py')
    if name == 'product01':
        shutil.copyfile(ROOT / 'independent_json_test.go.txt', control / 'independent_manifest_test.go.txt')
    operator = control / 'operator'
    operator.mkdir()
    for filename in ['factory_mote_worker.py', 'mote_runtime.py', 'broker.py', 'credential.py']:
        shutil.copyfile(ROOT / filename, operator / filename)
    command = '"' + PY + '" -B "' + str(control / 'check_product.py').replace('\\', '/') + '"'
    plan = {'schema_version': 1, 'repair': {'max_repairs': 1}, 'nodes': [
        {'id': 'implementation', 'depends_on': [], 'spec': 'owned.md',
         'test_command': command, 'owns': owned}], 'final_command': command}
    (control / 'plan.json').write_text(json.dumps(plan, indent=2))
    criteria = [line[6:] for line in spec_text.splitlines() if line.startswith('- [ ] ')]
    checks = {'schema_version': 1, 'policy_id': 'mote-real-coding-v1', 'checks': [
        {'criterion_id': 'criterion-' + str(i + 1), 'criterion_text': text,
         'evaluator_id': 'independent-source-bound', 'command': command}
        for i, text in enumerate(criteria)]}
    (control / 'owned.md.checks.json').write_text(json.dumps(checks, indent=2))
    argv = [str(CLI), 'workflow', 'run', '--plan', str(control / 'plan.json'),
        '--repo', str(seed), '--state-dir', str(gen / 'factory-state'), '--worker-program', PY,
        '--worker-arg=' + str(operator / 'factory_mote_worker.py'), '--worker-arg=--evidence-root',
        '--worker-arg=' + str(gen / 'worker-logs'), '--worker-arg=--require-review',
        '--worker-arg=--reasoning-effort', '--worker-arg=instant']
    for path in owned:
        argv += ['--worker-arg=--owns', '--worker-arg=' + path]
    argv += ['--worker-arg=--seconds', '--worker-arg=300', '--allow-trusted-local',
             '--max-workers', '1', '--worker-timeout-secs', '900']
    (control / 'dispatch-command.json').write_text(json.dumps(argv, indent=2))
    pins = {str(p.relative_to(control)): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in control.rglob('*') if p.is_file()}
    (control / 'frozen-inputs.json').write_text(json.dumps(pins, indent=2))
    print('PREPARED', gen, flush=True)


if __name__ == '__main__':
    text = (ROOT / 'json-spec.md').read_text(encoding='utf-8')
    assert '\n## Context\n' in text
    assert hashlib.sha256(CLI.read_bytes()).hexdigest() == 'a5c9161482558483e908f73ea5122493a01087970ee481905c69bff26435fe86'
    prepare('product01', OLD / 'product08/seed', text, ['internal/agent/json.go'])
