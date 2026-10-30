"""External checker entrypoint for native Factory final_command acceptance."""
import argparse
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from task_app_grader import run
from task_app_grader.protocol import Failure


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', type=Path, required=True)
    parser.add_argument('--evidence', type=Path, required=True)
    parser.add_argument('--app-python', type=Path, required=True)
    parser.add_argument('--browser', type=Path, required=True)
    parser.add_argument('--nonce', required=True)
    parser.add_argument('--sqlite-mapping', required=True, help='Operator-owned table/id/title/done mapping JSON')
    args = parser.parse_args()
    try:
        result = run(args.repo, args.evidence, app_python=args.app_python, browser=args.browser,
                     nonce=args.nonce, sqlite_mapping=json.loads(args.sqlite_mapping))
    except (Failure, ValueError) as error:
        result = {'passed': False, 'status': 'infrastructure_failure', 'failed_check': getattr(error, 'check', 'grader-admission')}
    print(json.dumps(result))
    return 0 if result['passed'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
