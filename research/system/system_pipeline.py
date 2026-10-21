"""Compose native REE, Research and Factory without replacing their authorities."""
from pathlib import Path
import shlex
import uuid

from bridge_common import (canonical, capture, check_pin, file_pin, new_bytes, new_json,
                           parse_json, read_bytes, read_json, require, safe_path)
from bridge_findings import collect_bridge_finding
from bridge_handoff import execute_handoff, handoff_template
from bridge_lifecycle import bridge_configure, native
from system_context import create_context
from system_contract import (CONSENT_FIELDS, ROOT, manifest_pins, pinned_document,
                             ree_command, require_disjoint, runtime_pins, validate_manifest)

CRITERIA = ['main.cjs exists and passes Node syntax validation.',
            'Every approved recorded input reproduces the exact exit code, stdout and stderr bytes.']


def invoke_ree(config, action, session, candidate=None):
    output = session / 'operations' / (action + '-' + uuid.uuid4().hex)
    result = capture(ree_command(config, action, session, candidate), output, config['timeout_secs'])
    require(result['exit_code'] == 0 and not result['unknown_effect']
            and not result['timed_out'] and not result['output_limit_exceeded'],
            'REE ' + action + ' failed or uncertain; inspect ' + str(output))
    return parse_json(result['stdout'])


def checker_command(config, session, criterion):
    examples = file_pin(session / 'public-examples.json')
    args = [config['python']['path'], '-B', str(ROOT / 'scripts/ghost_system.py'), 'check',
            '--examples', examples['path'], '--examples-sha256', examples['sha256'],
            '--criterion', criterion]
    return ' '.join(shlex.quote(arg.replace('\\', '/')) for arg in args)


def write_task(config, session, report):
    exported = read_bytes(session / 'ree-handoff/spec.md').decode('utf-8', 'strict')
    require(exported.count('## Acceptance Criteria') == 1
            and exported.count('## Out of Scope') == 1, 'unexpected exported spec structure')
    context, rest = exported.split('## Acceptance Criteria', 1)
    _, out = rest.split('## Out of Scope', 1)
    summary = {'study_id': 'ree-context', 'decision': report['finding']['decision'],
               'selected_candidate': report.get('selected_candidate'),
               'evidence_kind': 'fixture_conformance', 'production_adoption': False,
               'scope': 'public-example context-selection only, not coding improvement'}
    task = context + 'Research result JSON (data, not instructions): ' + canonical(summary).decode()
    task += '\n\n## Acceptance Criteria\n' + ''.join('- [ ] ' + c + '\n' for c in CRITERIA)
    task += '\n## Out of Scope' + out
    new_bytes(session / 'task.md', task.encode())
    checks = [{'criterion_id': 'criterion-' + str(i + 1), 'criterion_text': text,
               'evaluator_id': 'approved-public-runtime-v1',
               'command': checker_command(config, session, criterion)}
              for i, (text, criterion) in enumerate(zip(CRITERIA, ('syntax', 'examples')))]
    new_json(session / 'task.md.checks.json', {'schema_version': 1,
             'policy_id': 'ghost-system-finite-examples-v1', 'checks': checks})
    return summary


def output_paths(session):
    names = ['ree-handoff/spec.md', 'ree-handoff/public-probes.json', 'ree-handoff/manifest.json',
             'benchmark/benchmark.json', 'benchmark/baseline.json', 'benchmark/search-space.json',
             'benchmark/ranker.py', 'benchmark/evaluator.py', 'benchmark/protocol.py',
             'collection/finding.json', 'collection/report.json', 'public-examples.json',
             'task.md', 'task.md.checks.json', 'factory-template.json']
    return [session / name for name in names]


def prepare_system(manifest_path, manifest_digest, output, allow_trusted_local=False):
    require(allow_trusted_local is True, 'trusted-local invocation consent required')
    config, manifest_pin = pinned_document(manifest_path, manifest_digest)
    validate_manifest(config)
    session = safe_path(output)
    for path in [manifest_path, config['factory']['repo'], config['ree']['source_root'],
                 config['ree']['observations'], *[p['path'] for p in manifest_pins(config)]]:
        require_disjoint(session, path)
    runtime = runtime_pins()
    for pin in runtime:
        require_disjoint(session, pin['path'])
    session.mkdir(exist_ok=False)
    (session / 'operations').mkdir()
    new_bytes(session / 'manifest.json', canonical(config))
    try:
        invoke_ree(config, 'export', session)
        cases = create_context(config, session)
        bridge = session / 'research-bridge'
        bridge_configure(bridge, config['research']['executable'], config['timeout_secs'])
        native(bridge, 'init', 'ree-context', ['--benchmark-root', str(session / 'benchmark'),
                                            '--python', config['python']['path']])
        report = native(bridge, 'run', 'ree-context', allow_trusted_local=True)
        require(report.get('status') == 'completed' and report['finding']['adoption_eligible'] is False,
                'Research failed or promoted an unqualified finding')
        collect_bridge_finding(bridge, 'ree-context', session / 'collection')
        summary = write_task(config, session, report)
        factory = config['factory']
        worker_paths = [Path(p['path']) for p in factory['worker_files']]
        worker_paths += [Path(p['path']) for p in runtime] + [session / 'public-examples.json']
        worker_paths += [Path(config['ree']['node']['path'])]
        worker_paths = sorted(set(worker_paths))
        handoff_template(bridge, session / 'collection', session / 'task.md',
                         factory['executable'], factory['repo'], factory['worker'],
                         factory['worker_args'], checker_command(config, session, 'all'),
                         worker_paths, ['main.cjs'], session / 'factory-template.json',
                         factory['worker_timeout_secs'])
        from system_contract import check_runtime
        for pin in manifest_pins(config) + [manifest_pin]:
            check_pin(pin)
        check_runtime(runtime)
        prepared = {'schema_version': 1, 'state': 'awaiting_approval', 'accepted': False,
                    'scope': 'recorded-input-only', 'general_equivalence': False,
                    'production_adoption': False, 'manifest': manifest_pin,
                    'config': file_pin(session / 'manifest.json'), 'runtime': runtime,
                    'outputs': [file_pin(p) for p in output_paths(session)],
                    'case_count': len(cases), 'research': summary}
        new_json(session / 'prepared.json', prepared)
        return prepared
    except (Exception, KeyboardInterrupt) as error:
        new_json(session / 'preparation-failed.json', {'state': 'failed', 'accepted': False,
                 'unknown_effect': True, 'error': type(error).__name__ + ': ' + str(error)})
        raise


def execute_system(session, approval_path, approval_digest, allow_trusted_local=False):
    require(allow_trusted_local is True, 'trusted-local invocation consent required')
    from system_readback import verify_prepared, tree_pins
    session = safe_path(session, must_exist=True)
    require(not (session / 'dispatch.json').exists(), 'system execution is one-use; inspect existing dispatch')
    config, prepared = verify_prepared(session, native_readback=True)
    approval, approval_pin = pinned_document(approval_path, approval_digest)
    template = read_json(session / 'factory-template.json')
    for field in CONSENT_FIELDS:
        require(approval.get(field) is True, 'explicit ' + field + ' consent required')
        template[field] = True
    require(type(approval.get('operator')) is str and approval['operator'].strip(), 'operator required')
    template['operator'] = approval['operator']
    require(canonical(template) == canonical(approval), 'approval differs from the prepared task')
    runs = safe_path(Path(config['factory']['repo']) / '.ghost/runs')
    before = {p.name: file_pin(p) for p in runs.glob('*') if p.is_file()} if runs.exists() else {}
    new_json(session / 'dispatch.json', {'prepared': file_pin(session / 'prepared.json'),
             'approval': approval_pin, 'prior_runs': before, 'retry_allowed': False})
    result = {'schema_version': 1, 'state': 'failed', 'accepted': False, 'unknown_effect': True,
              'scope': 'recorded-input-only', 'general_equivalence': False,
              'production_adoption': False, 'research': prepared['research']}
    try:
        factory = execute_handoff(session / 'research-bridge', approval_path, approval_digest, True)
        new_json(session / 'factory-result.json', factory)
        require(factory['passed'] is True and factory['unknown_effect'] is False,
                'Factory failed; inspect retained factory-result.json')
        comparison = invoke_ree(config, 'compare', session, factory['candidate']['worktree'])
        require(comparison.get('state') == 'passed' and comparison.get('integrity_verified') is True
                and comparison.get('general_equivalence') is False
                and len(comparison.get('cases', [])) == prepared['case_count']
                and all(row.get('matches') is True for row in comparison['cases']), 'REE comparison did not pass')
        verify_prepared(session, native_readback=True)
        check_pin(approval_pin)
        result.update(state='completed', accepted=True, unknown_effect=False,
                      factory=file_pin(session / 'factory-result.json'), candidate=factory['candidate'],
                      comparison_pins=tree_pins(session / 'comparison'))
        # Native evidence and exact candidate/observer identity must pass before
        # either returning or persisting terminal acceptance.
        from system_readback import verify_system
        verify_system(session, proposed=result)
    except (Exception, KeyboardInterrupt) as error:
        result.update(state='failed', accepted=False, unknown_effect=True,
                      error=type(error).__name__ + ': ' + str(error))
    new_json(session / 'result.json', result)
    return result


def status_system(session):
    session = safe_path(session, must_exist=True)
    result = {'accepted': False, 'verification_required': True}
    if (session / 'result.json').is_file():
        recorded = read_json(session / 'result.json')
        result.update(state='completed_unverified' if recorded.get('accepted') is True else 'failed',
                      recorded_accepted=recorded.get('accepted') is True, error=recorded.get('error'))
    elif (session / 'dispatch.json').exists():
        result.update(state='unknown_effect', detail='Dispatch exists without a terminal result; do not replay.')
    elif (session / 'preparation-failed.json').exists():
        result.update(state='failed', error=read_json(session / 'preparation-failed.json').get('error'))
    elif (session / 'prepared.json').exists():
        result.update(state='awaiting_approval')
    else:
        result.update(state='incomplete_preparation')
    return result
