"""Opt-in declared Windows task-grader closure; not an OS image or sandbox."""
import configparser
import importlib.metadata
from pathlib import Path
import platform
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'research/factory-bridge'))
from bridge_common import check_pin, file_pin, read_bytes, read_json, require, safe_path
from frozen_runtime_tree import check_tree, disjoint, tree_inventory

PROFILE = 'task-tracker-stdlib-v1'
JOURNEY_CHECKS = {'api-create-status', 'api-create-types', 'api-update', 'api-record-isolation',
                  'api-title-validation', 'api-done-validation', 'api-missing-id', 'api-validation-preserves-data',
                  'ui-create', 'ui-api-consistency', 'ui-complete-reload', 'ui-safe-title', 'browser-errors',
                  'ui-record-isolation', 'sqlite-readback', 'restart-persistence', 'ui-restart-fresh-context'}
TREE_NAMES = {'python', 'environment', 'browser', 'checkers', 'bridge', 'acceptance_helpers'}


def host_identity():
    return {'system': platform.system(), 'release': platform.release(),
            'version': platform.version(), 'process_bits': 64 if sys.maxsize > 2**32 else 32}


def package_versions(site):
    versions = {}
    for package in importlib.metadata.distributions(path=[str(site)]):
        name = re.sub(r'[-_.]+', '-', package.metadata['Name']).lower()
        require(name not in versions, 'duplicate runtime distribution')
        versions[name] = package.version
    return dict(sorted(versions.items()))


def locked_versions(path):
    versions = {}
    for line in path.read_text(encoding='utf-8').splitlines():
        found = re.fullmatch(r'([A-Za-z0-9_.-]+)==([^ ]+)(?: \\)?', line)
        if found:
            name = re.sub(r'[-_.]+', '-', found[1]).lower()
            require(name not in versions, 'duplicate locked distribution')
            versions[name] = found[2]
    require(versions and 'playwright' in versions and 'psutil' in versions, 'grader lock is incomplete')
    return dict(sorted(versions.items()))


def check_python_home(environment, python_root):
    parser = configparser.ConfigParser(interpolation=None, strict=True)
    try:
        parser.read_string('[runtime]\n' + read_bytes(environment/'pyvenv.cfg', 65536).decode('utf-8'))
        require(parser.sections() == ['runtime'] and not parser.defaults(), 'invalid Python environment configuration')
        home = safe_path(parser.get('runtime', 'home'), must_exist=True)
        require(home == python_root and parser.get('runtime', 'include-system-site-packages') == 'false',
                'Python home must be the exact frozen installation without system site packages')
    except (configparser.Error, UnicodeError) as error:
        raise ValueError('invalid Python environment configuration') from error


def make_manifest(python_root, environment, browser):
    require(platform.system() == 'Windows', 'frozen task runtime currently supports Windows only')
    python_root, environment, browser = [safe_path(p, must_exist=True) for p in (python_root, environment, browser)]
    check_python_home(environment, python_root)
    roots = {'python': python_root, 'environment': environment, 'browser': browser.parent,
             'checkers': ROOT/'scripts', 'bridge': ROOT/'research/factory-bridge',
             'acceptance_helpers': ROOT/'research/autonomy'}
    launch = {'controller': str(environment/'Scripts/python.exe'), 'app_python': str(python_root/'python.exe'),
              'browser': str(browser), 'site_packages': str(environment/'Lib/site-packages'),
              'entrypoint': str(ROOT/'scripts/task_app_frozen.py')}
    lock = ROOT/'requirements-grader.lock'
    require(package_versions(Path(launch['site_packages'])) == locked_versions(lock),
            'installed grader distributions differ from hash lock')
    return {'schema_version': 1, 'profile': PROFILE, 'host': host_identity(),
            'platform_frozen': False, 'launch': launch, 'lock': file_pin(lock),
            'packages': package_versions(Path(launch['site_packages'])),
            'trees': {name: {'root': str(path), 'entries': tree_inventory(path)} for name, path in roots.items()}}


def validate_runtime(pin, source, output):
    manifest_path = check_pin(pin)
    source, output = safe_path(source), safe_path(output)
    disjoint(manifest_path, source)
    disjoint(manifest_path, output)
    manifest = read_json(manifest_path)
    require(type(manifest) is dict and set(manifest) == {'schema_version', 'profile', 'host',
            'platform_frozen', 'launch', 'lock', 'packages', 'trees'}
            and type(manifest['schema_version']) is int and manifest['schema_version'] == 1
            and manifest['profile'] == PROFILE and manifest['platform_frozen'] is False,
            'invalid frozen runtime document')
    require(manifest['host'] == host_identity() and platform.system() == 'Windows', 'runtime host identity changed/unsupported')
    trees = manifest['trees']
    require(type(trees) is dict and set(trees) == TREE_NAMES, 'complete runtime trees required')
    roots = {}
    for name, tree in trees.items():
        require(type(tree) is dict and set(tree) == {'root', 'entries'}, 'invalid frozen runtime tree')
        root = safe_path(tree['root'], must_exist=True)
        disjoint(root, source)
        disjoint(root, output)
        for previous in roots.values():
            disjoint(root, previous)
        roots[name] = root
        check_tree(tree)
    require(roots['checkers'] == ROOT/'scripts' and roots['bridge'] == ROOT/'research/factory-bridge'
            and roots['acceptance_helpers'] == ROOT/'research/autonomy', 'checker roots changed')
    check_python_home(roots['environment'], roots['python'])
    launch = manifest['launch']
    require(type(launch) is dict and set(launch) == {'controller', 'app_python', 'browser', 'site_packages', 'entrypoint'},
            'invalid frozen runtime launch')
    expected = {'controller': roots['environment']/'Scripts/python.exe', 'app_python': roots['python']/'python.exe',
                'site_packages': roots['environment']/'Lib/site-packages', 'entrypoint': ROOT/'scripts/task_app_frozen.py'}
    for name, path in expected.items():
        require(launch[name] == str(path) and safe_path(path, must_exist=True).is_dir() == (name == 'site_packages'),
                'runtime launch path changed/missing')
    browser = safe_path(launch['browser'], must_exist=True)
    require(browser.is_file() and browser.parent == roots['browser'], 'browser outside frozen distribution')
    require((roots['python']/'Lib/encodings/__init__.py').is_file()
            and (roots['python']/'python311.dll').is_file(), 'complete Python 3.11 installation required')
    lock = check_pin(manifest['lock'])
    disjoint(lock, source)
    disjoint(lock, output)
    require(lock == ROOT/'requirements-grader.lock', 'unexpected runtime lock')
    require(manifest['packages'] == package_versions(Path(launch['site_packages'])) == locked_versions(lock),
            'installed grader distributions differ from frozen lock')
    return manifest


def validate_check(check, source, output):
    manifest = validate_runtime(check['runtime'], source, output)
    launch = manifest['launch']
    prefix = [launch['controller'], '-I', '-S', '-B', launch['entrypoint']]
    argv = check['argv']
    require(argv[:5] == prefix and len(argv) == 17, 'exact isolated frozen task checker invocation required')
    options = dict(zip(argv[5::2], argv[6::2]))
    require(len(options) == 6 and set(options) == {'--runtime', '--runtime-sha256', '--repo', '--evidence', '--nonce', '--sqlite-mapping'},
            'exact frozen task checker options required')
    require(options['--runtime'] == check['runtime']['path']
            and options['--runtime-sha256'] == check['runtime']['sha256']
            and options['--repo'] == '{artifact}' and options['--evidence'] == '{evidence}/app',
            'frozen runtime/configuration/export binding changed')
    require(re.fullmatch('[0-9a-f]{32}', options['--nonce']) is not None, 'invalid frozen nonce')
    from task_app_grader.protocol import mapping
    from bridge_common import parse_json
    mapping(parse_json(options['--sqlite-mapping'].encode('utf-8')))
    return manifest


def acceptance_config(runtime_pin, nonce, sqlite_mapping):
    from bridge_common import canonical
    manifest = read_json(check_pin(runtime_pin))
    launch = manifest['launch']
    argv = [launch['controller'], '-I', '-S', '-B', launch['entrypoint'],
            '--runtime', runtime_pin['path'], '--runtime-sha256', runtime_pin['sha256'],
            '--repo', '{artifact}', '--evidence', '{evidence}/app', '--nonce', nonce,
            '--sqlite-mapping', canonical(sqlite_mapping).decode('utf-8')]
    return {'schema_version': 2, 'allow_eol': [], 'checks': [{
        'id': 'task-app-browser-api-sqlite-restart', 'argv': argv,
        'pins': [file_pin(launch['controller']), file_pin(launch['entrypoint']), runtime_pin],
        'timeout_secs': 120, 'runtime': runtime_pin}]}


def read_grade(evidence, runtime_pin, artifact):
    grade = read_json(evidence/'app/result.json')
    require(type(grade) is dict and type(grade.get('passed')) is bool
            and type(grade.get('unknown_effect')) is bool
            and grade.get('status') in {'passed', 'application_failure', 'infrastructure_failure', 'unknown'}
            and grade.get('runtime_manifest') == runtime_pin
            and grade.get('declared_dependency_closure_frozen') is True
            and grade.get('platform_frozen') is False and grade.get('model_qualified') is False,
            'invalid frozen task grader result')
    require((grade['status'] == 'unknown') == grade['unknown_effect']
            and grade['passed'] == (grade['status'] == 'passed'), 'inconsistent frozen task grader status')
    if grade['passed']:
        checks = grade.get('checks')
        require(grade.get('app') == str(artifact) and grade.get('profile') == PROFILE
                and type(checks) is list and all(type(c) is str for c in checks)
                and len(checks) == len(JOURNEY_CHECKS) and set(checks) == JOURNEY_CHECKS
                and grade.get('failed_check') is None, 'incomplete frozen app journey')
    return {key: grade.get(key) for key in ('passed', 'status', 'unknown_effect', 'failed_check')}
