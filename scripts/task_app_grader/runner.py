"""Trusted-local behavior grading; never schedules/retries Factory work."""
from pathlib import Path
import re
import sys
from . import api
from .browser import Browser
from .evidence import ROOT, check_pin, file_pin, new_json, safe_path
from .protocol import Failure, mapping
from .service import Server


def disjoint(a, b):
    if a == b or a.is_relative_to(b) or b.is_relative_to(a):
        raise Failure('grader-paths', 'app and evidence must be disjoint', 'infrastructure_failure')


def checked_path(value, must_exist=False):
    try:
        return safe_path(value, must_exist=must_exist)
    except (ValueError, OSError, TypeError) as error:
        raise Failure('grader-paths', 'invalid or linked grader input path', 'infrastructure_failure') from error


def has_unknown_effect(error):
    pending, seen = [error], set()
    while pending:
        current = pending.pop()
        if id(current) in seen:
            continue
        seen.add(id(current))
        if len(seen) > 64 or isinstance(current, KeyboardInterrupt):
            return True
        if isinstance(current, Failure) and current.status == 'unknown':
            return True
        pending.extend(value for value in (current.__cause__, current.__context__) if isinstance(value, BaseException))
        if isinstance(current, BaseExceptionGroup):
            pending.extend(current.exceptions)
    return False


def run(app, output, *, app_python, browser, nonce, sqlite_mapping=None,
        service_factory=Server, browser_factory=Browser):
    if type(nonce) is not str or not re.fullmatch('[a-f0-9]{32}', nonce):
        raise Failure('grader-nonce', 'literal 32-character lowercase hexadecimal nonce required', 'infrastructure_failure')
    config = mapping(sqlite_mapping)
    app, output = checked_path(app, must_exist=True), checked_path(output)
    disjoint(app, output)
    app_python, browser = checked_path(app_python, must_exist=True), checked_path(browser, must_exist=True)
    if not app.is_dir() or not (app / 'server.py').is_file() or not app_python.is_file() or not browser.is_file():
        raise Failure('grader-inputs', 'app entrypoint and native runtime files required', 'infrastructure_failure')
    modules = list(Path(__file__).parent.glob('*.py')) + [ROOT / 'research/factory-bridge/bridge_common.py']
    for path in [*modules, Path(sys.executable), app_python, browser]:
        disjoint(checked_path(path, must_exist=True), app)
        disjoint(checked_path(path, must_exist=True), output)
    checked_path(app / 'server.py', must_exist=True)
    pins = [file_pin(path) for path in [*modules, Path(sys.executable), app_python, browser]]
    output.mkdir(parents=True, exist_ok=False)
    result = {'schema_version': 1, 'profile': 'task-tracker-stdlib-v1', 'passed': False,
              'status': 'infrastructure_failure', 'failed_check': None, 'checks': [], 'runtime_pins': pins,
              'app': str(app), 'entrypoint': file_pin(app / 'server.py'),
              'scope': 'trusted-local-behavior-checks-only', 'dependency_closure_frozen': False,
              'model_qualified': False, 'sqlite_mapping': config}
    new_json(output / 'intent.json', result)
    uncertain = False
    try:
        with browser_factory(browser, output) as ui:
            with service_factory(app, app_python, output / 'tasks.db', output / 'server-first') as url:
                expected, checks = api.exercise(url, nonce)
                result['checks'] += checks
                record, checks = ui.exercise(url, nonce)
                if record['id'] in expected:
                    raise Failure('ui-api-consistency', 'UI creation reused an existing ID')
                expected[record['id']] = record
                api.same(url, expected, 'ui-record-isolation')
                result['checks'] += checks + ['ui-record-isolation']
            api.sqlite_readback(output / 'tasks.db', expected, config)
            result['checks'].append('sqlite-readback')
            with service_factory(app, app_python, output / 'tasks.db', output / 'server-restart') as url:
                api.same(url, expected, 'restart-persistence')
                ui.resume(url, record)
                result['checks'] += ['restart-persistence', 'ui-restart-fresh-context']
            api.sqlite_readback(output / 'tasks.db', expected, config)
        for pin in pins:
            check_pin(pin)
        if len(result['checks']) != len(set(result['checks'])):
            raise Failure('grader-coverage', 'duplicate check identities', 'infrastructure_failure')
        result.update(passed=True, status='passed')
    except Failure as error:
        uncertain = has_unknown_effect(error)
        result.update(passed=False, status=error.status, failed_check=error.check, error=str(error))
    except KeyboardInterrupt:
        uncertain = True
        result.update(passed=False, status='unknown', failed_check='grader-interrupted')
    except Exception as error:
        uncertain = has_unknown_effect(error)
        result.update(passed=False, status='infrastructure_failure', failed_check='grader-runtime', error=type(error).__name__)
    if uncertain:
        result.update(passed=False, status='unknown')
    try:
        for pin in pins:
            check_pin(pin)
    except Exception:
        if uncertain:
            result.update(passed=False, status='unknown', secondary_failure='checker-drift')
        else:
            result.update(passed=False, status='infrastructure_failure', failed_check='checker-drift')
    result['unknown_effect'] = uncertain or result['status'] == 'unknown'
    new_json(output / 'result.json', result)
    return result
