"""Source-bound cumulative independent Go slice checks."""
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import shutil
import sys
import uuid
from fixture_tests import fixture_contract, verify_coverage

CONTROL = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('shared_gate', CONTROL / 'gate_support.py')
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)


def diagnostics(raw):
    rows = []
    for line in raw.splitlines():
        try:
            rows.append(json.loads(line))
        except (ValueError, TypeError):
            pass
    failed = {row.get('Test') for row in rows if row.get('Action') == 'fail' and row.get('Test')}
    details = [row.get('Output', '').strip() for row in rows if row.get('Test') in failed
               and row.get('Action') == 'output' and row.get('Output', '').startswith('    ')]
    return ('Failed tests: ' + ', '.join(sorted(failed)) + '\n' + '\n'.join(details))[:6000] if failed else raw[-2500:].decode(errors='replace')


def main():
    source = gate.inventory()
    fixtures = sorted(CONTROL.glob('independent_*.go.txt'))
    assert fixtures, 'No independent fixtures'
    expected_tests, selector = fixture_contract(fixtures)
    verifier = {p.name: hashlib.sha256(p.read_bytes()).hexdigest()
                for p in [Path(__file__), CONTROL / 'gate_support.py', CONTROL / 'fixture_tests.py', *fixtures]}
    key = hashlib.sha256(json.dumps({'source': source, 'verifier': verifier}, sort_keys=True).encode()).hexdigest()
    cache = CONTROL / 'passing' / (key + '.json')
    if cache.exists():
        result = json.loads(cache.read_text())
        assert result['passed'] is True and result['source'] == source and result['verifier'] == verifier
        assert hashlib.sha256(Path(result['binary']).read_bytes()).hexdigest() == result['binary_sha256']
        print('SOURCE_BOUND_SLICE_RECEIPT_REUSED', cache)
        return
    output = CONTROL / 'evaluations' / uuid.uuid4().hex
    output.mkdir(parents=True)
    env = {k.upper(): v for k, v in os.environ.items() if k.upper() in {
        'SYSTEMROOT', 'WINDIR', 'COMSPEC', 'PATH', 'PATHEXT', 'PROCESSOR_ARCHITECTURE', 'NUMBER_OF_PROCESSORS'}}
    env.update(TEMP=str(output), TMP=str(output), TMPDIR=str(output), PYTHONDONTWRITEBYTECODE='1',
        GOCACHE='C:/Users/pc/AppData/Local/go-build', GOMODCACHE='C:/Users/pc/go/pkg/mod',
        GOPATH='C:/Users/pc/go', GOMAXPROCS='1', GOFLAGS='-p=1', GOTOOLCHAIN='local',
        GOPROXY='off', GOSUMDB='off', GOTELEMETRY='off')
    result = {'passed': False, 'state': 'running', 'source': source, 'verifier': verifier,
              'workspace': str(gate.ROOT), 'commands': [], 'expected_top_level_tests': expected_tests}
    receipt = output / 'receipt.json'
    receipt.write_text(json.dumps(result, indent=2))
    try:
        legacy = output / 'mote-legacy.exe'
        for label, argv in [('go-test', [gate.GO, 'test', '-json', './...']),
            ('go-vet', [gate.GO, 'vet', './...']),
            ('build-legacy', [gate.GO, 'build', '-o', str(legacy), '.']),
            ('legacy-public', [sys.executable, '-B', 'scripts/check_public.py', '--go', str(legacy)])]:
            code, stdout, stderr = gate.call(argv, output / label, env, timeout=240)
            result['commands'].append({'name': label, 'exit_code': code})
            receipt.write_text(json.dumps(result, indent=2))
            assert code == 0, (label, diagnostics(stdout), stderr[-1500:])
            print('PASS', label, flush=True)
        copy = output / 'independent-module'
        copy.mkdir()
        for name in source:
            dest = copy / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(gate.ROOT / name, dest)
        for fixture in fixtures:
            (copy / 'internal/agent' / fixture.name[:-4]).write_bytes(fixture.read_bytes())
        old = gate.ROOT
        gate.ROOT = copy
        try:
            code, stdout, stderr = gate.call([gate.GO, 'test', '-json', './internal/agent', '-run', selector],
                output / 'independent-slice', env, timeout=240)
        finally:
            gate.ROOT = old
        result['commands'].append({'name': 'independent-slice', 'exit_code': code})
        assert code == 0, ('independent-slice', diagnostics(stdout), stderr[-2000:])
        rows = [json.loads(line) for line in stdout.splitlines() if line.strip()]
        verify_coverage(expected_tests, rows)
        result['independent_test_passes'] = [x['Test'] for x in rows if x.get('Action') == 'pass' and x.get('Test')]
        result['independent_test_skips'] = [x['Test'] for x in rows if x.get('Action') == 'skip' and x.get('Test')]
        assert result['independent_test_passes'] and gate.inventory() == source
        assert {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in [Path(__file__), CONTROL / 'gate_support.py', CONTROL / 'fixture_tests.py', *fixtures]} == verifier
        result.update(passed=True, state='completed', binary=str(legacy), binary_sha256=hashlib.sha256(legacy.read_bytes()).hexdigest())
        cache.parent.mkdir(exist_ok=True)
        cache.write_text(json.dumps(result, indent=2))
        print('PASS independent-slice', len(result['independent_test_passes']), 'skips', len(result['independent_test_skips']), flush=True)
    except BaseException as error:
        result.update(state='failed', error=str(error))
        raise
    finally:
        receipt.write_text(json.dumps(result, indent=2))
        print('EVIDENCE', output, flush=True)


if __name__ == '__main__':
    main()
