"""Qualify finite authored task-app grader challenges, not model generation."""
import argparse
import hashlib
import importlib.metadata
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / 'scripts'))
sys.path.insert(0, str(ROOT / 'examples/task-tracker/challenges'))
from fixtures import CASES, materialize
from task_app_grader.evidence import check_pin, file_pin, new_json, safe_path
sys.path.insert(0, str(ROOT / 'research/factory-bridge'))
from bridge_common import capture, read_json, require


def inventory(directory):
    return {p.relative_to(directory).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(directory.rglob('*')) if p.is_file()}


def qualify(output, browser, app_python):
    import psutil
    output = safe_path(output)
    browser, app_python = safe_path(browser, must_exist=True), safe_path(app_python, must_exist=True)
    output.mkdir(parents=True, exist_ok=False)
    files = [Path(__file__), ROOT/'scripts/task_app_grade.py', Path(sys.executable), browser, app_python,
             ROOT/'examples/task-tracker/challenges/fixtures.py', ROOT/'research/factory-bridge/bridge_common.py']
    files += list((ROOT/'scripts/task_app_grader').glob('*.py'))
    for directory in ['templates', 'challenges/alternate']:
        files += [p for p in (ROOT/'examples/task-tracker'/directory).rglob('*') if p.is_file()]
    pins = [file_pin(path) for path in sorted(set(files))]
    report = {'passed':False, 'scope':'finite-authored-grader-challenges-not-model-generation',
              'expected_cases':dict(CASES), 'cases':[], 'source_pins':pins,
              'playwright_version':importlib.metadata.version('playwright'), 'dependency_closure_frozen':False}
    new_json(output/'intent.json', report)
    try:
        for name, expected_failure in CASES.items():
            available = psutil.virtual_memory().available
            require(available >= 768*1024*1024, 'browser dispatch memory below operator reserve')
            for pin in pins:
                check_pin(pin)
            case = output/name
            case.mkdir()
            config = materialize(name, case/'app')
            before = inventory(case/'app')
            evidence = case/'process'/'app'
            command = [sys.executable, '-I', '-B', str(ROOT/'scripts/task_app_grade.py'),
                       '--repo', str(case/'app'), '--evidence', str(evidence), '--app-python', str(app_python),
                       '--browser', str(browser), '--nonce', hashlib.sha256(name.encode()).hexdigest()[:32],
                       '--sqlite-mapping', json.dumps(config)]
            captured = capture(command, case/'process', 120)
            process = read_json(case/'process/process.json')
            require(process['valid'] and not captured['unknown_effect'] and not captured['timed_out'],
                    'grader process incomplete/uncertain: ' + name)
            result = read_json(evidence/'result.json')
            require(result['status'] != 'unknown' and result.get('unknown_effect') is False,
                    'grader cleanup effects uncertain: ' + name)
            match = ((expected_failure is None and result['passed'] and captured['exit_code'] == 0)
                     or (expected_failure is not None and not result['passed'] and captured['exit_code'] == 1
                         and result['status'] == 'application_failure' and result['failed_check'] == expected_failure))
            require(before == inventory(case/'app'), 'authored fixture source changed')
            item = {'case':name, 'qualified':match, 'app_passed':result['passed'], 'status':result['status'],
                    'failed_check':result['failed_check'], 'process':file_pin(case/'process/process.json'),
                    'result':file_pin(evidence/'result.json'), 'fixture_source':before,
                    'available_memory_bytes_at_dispatch':available}
            report['cases'].append(item)
            new_json(case/'case.json', item)
            print(json.dumps({key:item[key] for key in ['case','qualified','app_passed','failed_check']}), flush=True)
        require({item['case'] for item in report['cases']} == set(CASES), 'challenge coverage incomplete')
        require(all(item['qualified'] for item in report['cases']), 'one or more grader challenges failed')
        for pin in pins:
            check_pin(pin)
        report['passed'] = True
    except Exception as error:
        report['error'] = type(error).__name__ + ': ' + str(error)
    new_json(output/'result.json', report)
    print(json.dumps({'passed':report['passed'], 'executed_cases':len(report['cases']), 'result':str(output/'result.json')}))
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--browser', type=Path, required=True)
    parser.add_argument('--app-python', type=Path, required=True)
    args = parser.parse_args()
    return 0 if qualify(args.output, args.browser, args.app_python)['passed'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
