"""Pinned inputs for the trusted-local, finite-example system journey."""
from pathlib import Path
import re

from bridge_common import (check_pin, file_pin, parse_json, read_bytes, require,
                           safe_path, sha256)

REE_HELPERS = {'build_ree_factory.py', 'ree_behavior_proposals.py',
               'ree_qualification_support.py', 'ree_reconstruction_qualification.py',
               'ree_runtime_handoff.py', 'verify_ree.py', 'verify_ree_behavior_discovery.py',
               'verify_ree_factory.py', 'verify_ree_reconstruction.py'}
WORKLOAD = {'ranker.py', 'evaluator.py', 'protocol.py'}
CONSENT_FIELDS = ('approved', 'disclosure_approved', 'operator_authored_task',
                  'engineering_exercise_acknowledged')
ROOT = Path(__file__).resolve().parents[2]


def fields(value, expected, label):
    require(type(value) is dict and set(value) == set(expected), label + ': invalid fields')


def pinned_document(path, digest):
    require(type(digest) is str and re.fullmatch(r'sha256:[0-9a-f]{64}', digest),
            'literal sha256: digest required')
    raw = read_bytes(path)
    require(sha256(raw) == digest, 'document digest mismatch')
    pin = file_pin(path)
    require(pin['sha256'] == digest, 'document changed during read')
    return parse_json(raw), pin


def require_disjoint(a, b):
    a, b = safe_path(a), safe_path(b)
    require(not a.is_relative_to(b) and not b.is_relative_to(a), 'overlapping protected paths')


def pin_list(value, names=None, parent=None):
    require(type(value) is list and len(value) <= 64, 'bounded pin list required')
    paths = [check_pin(pin) for pin in value]
    require(len(set(paths)) == len(paths), 'duplicate pinned files')
    if names is not None:
        require({p.name for p in paths} == names and len(paths) == len(names),
                'incomplete or unexpected helper files')
    if parent is not None:
        require(all(p.parent == parent for p in paths), 'helper directories differ')
    return paths


def manifest_pins(config):
    ree, research, factory = config['ree'], config['research'], config['factory']
    return [config['component_build'], config['python'], ree['script'], ree['approval'], ree['node'], ree['probes'],
            ree['observer'], *ree['helpers'], research['executable'], *research['workload'],
            research['baseline'], research['search_space'], factory['executable'],
            factory['worker'], *factory['worker_files']]


def validate_manifest(value):
    fields(value, {'schema_version', 'component_build', 'python', 'ree', 'research', 'factory', 'timeout_secs'}, 'system')
    require(type(value['schema_version']) is int and value['schema_version'] == 1,
            'unsupported system schema')
    require(type(value['timeout_secs']) is int and 30 <= value['timeout_secs'] <= 600,
            'timeout must be 30..600 seconds')
    check_pin(value['python'])
    ree, research, factory = value['ree'], value['research'], value['factory']
    fields(ree, {'script', 'helpers', 'observations', 'receipt_sha256', 'approval',
                 'source_root', 'node', 'probes', 'observer'}, 'REE')
    script = check_pin(ree['script'])
    require(script.name == 'ree_runtime_handoff.py', 'expected REE runtime handoff helper')
    pin_list(ree['helpers'], REE_HELPERS - {script.name}, script.parent)
    for name in ('observations', 'source_root'):
        require(safe_path(ree[name], must_exist=True).is_dir(), 'missing REE input directory')
    require(type(ree['receipt_sha256']) is str and
            re.fullmatch(r'[0-9a-f]{64}', ree['receipt_sha256']), 'literal REE receipt digest required')
    for name in ('approval', 'node', 'probes', 'observer'):
        check_pin(ree[name])
    fields(research, {'executable', 'workload', 'baseline', 'search_space'}, 'Research')
    check_pin(research['executable'])
    paths = pin_list(research['workload'], WORKLOAD)
    require(len({p.parent for p in paths}) == 1, 'Research workload directories differ')
    for name in ('baseline', 'search_space'):
        check_pin(research[name])
    fields(factory, {'executable', 'repo', 'worker', 'worker_args', 'worker_files',
                     'worker_timeout_secs'}, 'Factory')
    for name in ('executable', 'worker'):
        check_pin(factory[name])
    require(safe_path(factory['repo'], must_exist=True).is_dir(), 'missing Factory repository')
    for name in ('source_root', 'observations'):
        require_disjoint(factory['repo'], ree[name])
    require(type(factory['worker_args']) is list and len(factory['worker_args']) <= 64 and
            all(type(v) is str and v and '\0' not in v and len(v) <= 8192
                for v in factory['worker_args']), 'invalid literal worker arguments')
    pin_list(factory['worker_files'])
    require(type(factory['worker_timeout_secs']) is int and
            1 <= factory['worker_timeout_secs'] <= 600, 'invalid worker timeout')
    from system_build import verify_component_build
    build_path = check_pin(value['component_build'])
    qualified = verify_component_build(build_path, ROOT)
    require(factory['executable'] == qualified['factory']
            and research['executable'] == qualified['research']
            and ree['observer'] == qualified['observer'], 'component binaries differ from combined build')
    for pin in manifest_pins(value):
        require(not Path(pin['path']).suffix.lower() in ('.cmd', '.bat'), 'batch shell files forbidden')
    return value


def runtime_pins():
    paths = list((ROOT / 'research/system').glob('*.py'))
    paths += list((ROOT / 'research/factory-bridge').glob('*.py'))
    paths += [ROOT / 'scripts/ghost_system.py']
    return [file_pin(p) for p in sorted(paths)]


def check_runtime(expected):
    require(runtime_pins() == expected, 'system/bridge runtime source set or bytes changed')


def ree_command(config, action, session, candidate=None):
    ree = config['ree']
    command = [config['python']['path'], '-B', ree['script']['path'], action,
               '--observations', ree['observations'], '--receipt-sha256', ree['receipt_sha256'],
               '--approval', ree['approval']['path'], '--approval-sha256', ree['approval']['sha256'][7:],
               '--source-root', ree['source_root'], '--node', ree['node']['path'],
               '--probes', ree['probes']['path'], '--operator-approved',
               '--output', str(session / ('comparison' if action == 'compare' else 'ree-handoff'))]
    if action == 'compare':
        require(candidate is not None, 'candidate required')
        command += ['--candidate-root', str(candidate), '--observer', ree['observer']['path'],
                    '--observer-sha256', ree['observer']['sha256'][7:], '--trusted-local-execution']
    else:
        require(action in ('export', 'verify'), 'unsupported REE operation')
    return command
