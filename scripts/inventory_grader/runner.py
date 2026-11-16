"""New inventory composition only; no scheduling, repair or borrowed runtime freeze."""
from contextlib import contextmanager
from pathlib import Path
import re
import socket
import sys

from task_app_grader.evidence import ROOT, check_pin, file_pin, new_json
from task_app_grader.protocol import Failure
from task_app_grader.runner import checked_path, disjoint, has_unknown_effect
from bridge_common import BridgeError, read_bytes, read_json
from . import api
from .admission import admit, metadata_config, source_snapshot
from .browser import InventoryBrowser
from .error_presentation import ErrorPresentation
from .resources import LocalBrowser
from .service import InventoryService


def _control_paths(python, browser, policy):
    packages = [Path(__file__).parent, Path(__file__).parent.parent / 'task_app_grader']
    paths = [path for package in packages for path in package.glob('*.py')]
    if len(paths) > 256:
        raise api.OracleFailure('checker-inventory', 'Checker module inventory exceeds bound', 'infrastructure_failure')
    return sorted(set(paths + [ROOT / 'research/factory-bridge/bridge_common.py',
                              Path(sys.executable), python, browser, policy]), key=str)


def _audit_controls(pins, python, browser, policy):
    if [str(path) for path in _control_paths(python, browser, policy)] != [pin['path'] for pin in pins]:
        raise api.OracleFailure('checker-drift', 'Checker control path set changed', 'infrastructure_failure')
    for pin in pins:
        check_pin(pin)


def _configuration(app, output, python, browser, nonce, policy_path, policy_sha, metadata):
    try:
        if type(nonce) is not str or re.fullmatch('[0-9a-f]{32}', nonce) is None:
            raise ValueError('Literal 32-character lowercase hexadecimal nonce required')
        metadata = metadata_config(metadata)
        app, output = checked_path(app), checked_path(output)
        disjoint(app, output)
        python, browser, policy_path = [checked_path(value, must_exist=True)
                                        for value in (python, browser, policy_path)]
        if output.exists() or not python.is_file() or not browser.is_file() or not policy_path.is_file():
            raise ValueError('Fresh evidence path and native runtime/policy files required')
        if python.suffix.lower() in ('.cmd', '.bat', '.py') or browser.suffix.lower() in ('.cmd', '.bat', '.py'):
            raise ValueError('Native executables required')
        policy = ErrorPresentation(read_bytes(policy_path, 8192), policy_sha)
        paths = _control_paths(python, browser, policy_path)
        for path in paths + [Path(__file__).parent, Path(__file__).parent.parent / 'task_app_grader']:
            path = checked_path(path, must_exist=True)
            disjoint(path, app)
            disjoint(path, output)
        pins = [file_pin(path) for path in paths]
        if next(pin for pin in pins if pin['path'] == str(policy_path))['sha256'] != 'sha256:' + policy.sha256:
            raise ValueError('Policy changed during admission')
        _audit_controls(pins, python, browser, policy_path)
        return app, output, python, browser, policy_path, policy, metadata, pins
    except api.OracleFailure:
        raise
    except (Failure, BridgeError, OSError, TypeError, ValueError) as error:
        raise api.OracleFailure('oracle-configuration', str(error), 'infrastructure_failure') from error


def _failure(error):
    pending, seen, chain = [error], set(), []
    while pending and len(seen) < 64:
        current = pending.pop()
        if id(current) in seen:
            continue
        seen.add(id(current))
        chain.append(current)
        pending.extend(value for value in (current.__cause__, current.__context__) if isinstance(value, BaseException))
        if isinstance(current, BaseExceptionGroup):
            pending.extend(current.exceptions)
    unknown = has_unknown_effect(error) or any(
        isinstance(value, (KeyboardInterrupt, SystemExit)) or
        isinstance(value, (api.OracleFailure, Failure)) and value.status == 'unknown' for value in chain)
    typed = isinstance(error, (api.OracleFailure, Failure))
    result = dict(passed=False, status='unknown' if unknown else error.status if typed else 'infrastructure_failure',
                  failed_check=error.check if typed else 'grader-runtime', error=str(error)[:2048])
    primary = next((value for value in chain if isinstance(value, (api.OracleFailure, Failure))
                    and value.status == 'application_failure'), error)
    result['primary_failure'] = dict(check=getattr(primary, 'check', 'grader-runtime'),
                                     status=getattr(primary, 'status', 'infrastructure_failure'),
                                     error=str(primary)[:2048])
    return result


def _cleanup(directory, result):
    observation = dict(path=str(directory / 'lifecycle.json'), verified=False)
    result['owned_cleanup'].append(observation)
    try:
        receipt = read_json(directory / 'lifecycle.json', 65536)
        observation['receipt'] = receipt
        owned = receipt.get('owned_process_result')
        if (type(owned) is not dict or owned.get('owned_tree_stopped') is not True
                or receipt.get('log_pipes_complete') is not True):
            raise ValueError('owned tree/pipes not verified')
        observation['verified'] = True
    except (OSError, ValueError, TypeError, AttributeError) as error:
        raise api.OracleFailure('process-cleanup', 'Owned service lifecycle receipt unverified', 'unknown') from error


@contextmanager
def _running(factory, app, python, db, directory, result, *, port):
    service = factory(app, python, db, directory, port=port)
    entered = False
    try:
        try:
            with service as url:
                entered = True
                yield url
        finally:
            _cleanup(directory, result)
    except (api.OracleFailure, Failure) as error:
        if port and not entered and error.status == 'application_failure' and error.check == 'startup-protocol':
            try:
                raw = read_bytes(directory / 'stdout.bin', 262144)
                line, separator, _ = raw.partition(b'\n')
                measured = bool(separator) and len(line) + 1 <= 1024
            except (BridgeError, OSError):
                measured = False
            if not measured:
                raise api.OracleFailure('restart-startup', 'Explicit-port bind is unestablished; bind-close race not excluded',
                                        'infrastructure_failure') from error
        raise


def _free_port():
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as probe:
        if hasattr(socket, 'SO_EXCLUSIVEADDRUSE'):
            probe.setsockopt(socket.SOL_SOCKET, socket.SO_EXCLUSIVEADDRUSE, 1)
        probe.bind(('127.0.0.1', 0))
        return probe.getsockname()[1]


def _checks(result, names):
    if type(names) is not list or any(type(name) is not str for name in names) or len(names) != len(set(names)):
        raise api.OracleFailure('grader-coverage', 'Unique literal check identities required', 'infrastructure_failure')
    result['checks'] = list(dict.fromkeys(result['checks'] + names))


def run(app, output, *, app_python, browser, nonce, error_policy_path, error_policy_sha256,
        metadata_sha256, service_factory=InventoryService, browser_factory=LocalBrowser) -> dict:
    app, output, app_python, browser, policy_path, policy, metadata, pins = _configuration(
        app, output, app_python, browser, nonce, error_policy_path, error_policy_sha256, metadata_sha256)
    output.mkdir(parents=True, exist_ok=False)
    result = dict(schema_version=1, profile='inventory-reservations-stdlib-v1', passed=False,
                  status='infrastructure_failure', failed_check=None, checks=[], app=str(app),
                  runtime_pins=pins, source_before=None, source_after=None, source_unchanged=False,
                  controls_unchanged=False, owned_cleanup=[], unknown_effect=False,
                  error_policy_sha256=policy.sha256, metadata_sha256=metadata,
                  dependency_closure_frozen=False, model_qualified=False,
                  behavior_passed=False, source_review_required=True,
                  scope='trusted-local inventory behavior; not hostile containment or universal prose review',
                  evidence_refs={'intent': str(output / 'intent.json'), 'result': str(output / 'result.json'),
                                 'source_before': str(output / 'source-before.json'),
                                 'source_after': str(output / 'source-after.json')})
    new_json(output / 'intent.json', result)
    oracle, browser_observation_started = None, False
    try:
        _audit_controls(pins, app_python, browser, policy_path)
        result['source_before'] = source_snapshot(app, metadata)
        new_json(output / 'source-before.json', result['source_before'])
        try:
            checks, observations = admit(app, result['source_before'])
        except api.OracleFailure as error:
            if hasattr(error, 'observations'):
                new_json(output / 'source-documents.json', error.observations)
                result['evidence_refs']['documents'] = str(output / 'source-documents.json')
            raise
        new_json(output / 'source-documents.json', observations)
        result['evidence_refs']['documents'] = str(output / 'source-documents.json')
        _checks(result, checks)
        db = output / 'inventory.db'
        with browser_factory(browser, output) as ui:
            oracle = InventoryBrowser(ui, error_presentation=policy)
            with _running(service_factory, app, app_python, db, output / 'server-first', result, port=0) as url:
                api._port(url)
                _checks(result, ['startup-literal-loopback', 'startup-port-zero'])
                ui.allow(url)
                expected = api.exercise(url, nonce)
                _checks(result, expected['checks'])
                browser_observation_started = True
                expected = oracle.exercise(url, nonce, expected)
                _checks(result, expected['checks'])
                ui.ensure_local()
            api.sqlite_readback(db, expected)
            _checks(result, ['sqlite-readback', 'storage-supplied-db-path'])
            port = _free_port()
            with _running(service_factory, app, app_python, db, output / 'server-restart', result, port=port) as url:
                if api._port(url) != port:
                    raise api.OracleFailure('startup-explicit-port', 'Restart did not use requested explicit port')
                _checks(result, ['startup-explicit-port'])
                ui.allow(url)
                api.same(url, expected, 'restart-persistence')
                _checks(result, ['restart-persistence'])
                oracle.resume(url, expected)
                _checks(result, ['ui-restart', 'ui-restart-fresh-context'])
                ui.ensure_local()
            api.sqlite_readback(db, expected)
            _checks(result, ['sqlite-restart-readback'])
            ui.ensure_local()
            _checks(result, ['ui-local-resources'])
        result.update(behavior_passed=True, status='review_required', failed_check='independent-source-review')
    except BaseException as error:
        result.update(_failure(error))
    # Browser/service contexts have closed before either independent terminal audit.
    integrity = []
    if browser_observation_started:
        try:
            path = output / 'inventory-browser-events.json'
            new_json(path, dict(schema_version=1, events=list(oracle.events), overflow=oracle.overflow))
            result['evidence_refs']['browser_events'] = str(path)
        except BaseException as error:
            integrity.append(dict(check='browser-evidence', error=type(error).__name__))
            if _failure(error)['status'] == 'unknown':
                result['unknown_effect'] = True
    try:
        _audit_controls(pins, app_python, browser, policy_path)
        result['controls_unchanged'] = True
    except BaseException as error:
        integrity.append(dict(check='checker-drift', error=type(error).__name__))
        if _failure(error)['status'] == 'unknown':
            result['unknown_effect'] = True
    try:
        result['source_after'] = source_snapshot(app, metadata)
        new_json(output / 'source-after.json', result['source_after'])
        before, after = result['source_before'], result['source_after']
        result['source_unchanged'] = bool(before and before['complete'] and after['complete'] and before == after)
        if not result['source_unchanged']:
            integrity.append(dict(check='source-drift', error='Complete physical source stability not established'))
    except BaseException as error:
        integrity.append(dict(check='source-drift', error=type(error).__name__))
        if _failure(error)['status'] == 'unknown':
            result['unknown_effect'] = True
    if integrity:
        result['integrity_failures'] = integrity
        if result['status'] in ('passed', 'review_required', 'application_failure'):
            if result['status'] == 'application_failure' and 'primary_failure' not in result:
                result['primary_failure'] = {key: result.get(key) for key in ('status', 'failed_check', 'error')}
            result.update(passed=False, status='infrastructure_failure', failed_check=integrity[0]['check'])
    result['unknown_effect'] = result['unknown_effect'] or result['status'] == 'unknown'
    if result['unknown_effect']:
        result.update(passed=False, status='unknown')
    for name in ('inventory-resources.json', 'server-first/lifecycle.json', 'server-restart/lifecycle.json'):
        if (output / name).is_file():
            result['evidence_refs'][name] = str(output / name)
    new_json(output / 'result.json', result)
    return result
