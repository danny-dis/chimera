"""Isolated task checker for v2 final-command acceptance. No worker/retry authority."""
import argparse
import json
import os
from pathlib import Path
import sys

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT/'scripts'))
from frozen_check_runtime import validate_runtime
from bridge_common import file_pin, new_json, require


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--runtime', type=Path, required=True)
    parser.add_argument('--runtime-sha256', required=True)
    parser.add_argument('--repo', type=Path, required=True)
    parser.add_argument('--evidence', type=Path, required=True)
    parser.add_argument('--nonce', required=True)
    parser.add_argument('--sqlite-mapping', required=True)
    args = parser.parse_args()
    pin = file_pin(args.runtime)
    require(pin['sha256'] == args.runtime_sha256, 'runtime manifest changed')
    manifest = validate_runtime(pin, args.repo, args.evidence)
    launch = manifest['launch']
    require(sys.flags.isolated and sys.flags.no_site and sys.flags.dont_write_bytecode
            and not sys.flags.optimize and sys.version_info[:2] == (3, 11)
            and sys.implementation.name == 'cpython', 'isolated CPython 3.11 -I -S -B interpreter required')
    require(Path(sys.executable) == Path(launch['controller'])
            and Path(sys.base_prefix) == Path(manifest['trees']['python']['root']),
            'actual interpreter differs from frozen runtime')
    # Add a literal frozen site directory, never execute .pth/site customization.
    sys.path.append(launch['site_packages'])
    for name in list(os.environ):
        if name.upper().startswith(('PYTHON', 'PLAYWRIGHT', 'NODE_')):
            del os.environ[name]
    from task_app_grader import run
    from task_app_grader.runner import has_unknown_effect
    args.evidence.mkdir(exist_ok=False)
    result = {'passed': False, 'status': 'infrastructure_failure', 'unknown_effect': False,
              'failed_check': 'grader-admission'}
    try:
        result = run(args.repo, args.evidence/'journey', app_python=Path(launch['app_python']),
                     browser=Path(launch['browser']), nonce=args.nonce,
                     sqlite_mapping=json.loads(args.sqlite_mapping))
    except (Exception, KeyboardInterrupt) as error:
        uncertain = has_unknown_effect(error)
        result.update(passed=False, status='unknown' if uncertain else 'infrastructure_failure',
                      unknown_effect=uncertain, error=type(error).__name__)
    try:
        validate_runtime(pin, args.repo, args.evidence)
    except (Exception, KeyboardInterrupt) as error:
        uncertain = result.get('unknown_effect') is not False or has_unknown_effect(error)
        result.update(passed=False, status='unknown' if uncertain else 'infrastructure_failure',
                      unknown_effect=uncertain, failed_check='frozen-runtime-drift')
    result.update(runtime_manifest=pin, declared_dependency_closure_frozen=True,
                  platform_frozen=False, model_qualified=False)
    new_json(args.evidence/'result.json', result)
    print(json.dumps(result))
    return 0 if result['passed'] and result.get('unknown_effect') is False else 1


if __name__ == '__main__':
    try:
        raise SystemExit(main())
    except (OSError, ValueError, RuntimeError) as error:
        print(json.dumps({'passed': False, 'status': 'infrastructure_failure',
                          'failed_check': 'frozen-runtime-admission', 'unknown_effect': False,
                          'error': type(error).__name__}))
        raise SystemExit(2)
