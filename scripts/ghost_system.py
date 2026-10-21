"""Run the approved REE -> Research -> Factory finite-example journey.

Trusted local execution only. No automatic approvals, model provisioning,
production adoption, merge, push or deployment. See docs/GHOST-SYSTEM.md.
"""
import argparse
from pathlib import Path
import sys

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'research/factory-bridge'))
sys.path.insert(0, str(ROOT / 'research/system'))


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='action', required=True)
    prepare = sub.add_parser('prepare', help='Export REE, run Research, stop for Factory approval')
    prepare.add_argument('--manifest', type=Path, required=True)
    prepare.add_argument('--manifest-sha256', required=True)
    prepare.add_argument('--output', type=Path, required=True)
    prepare.add_argument('--allow-trusted-local', action='store_true')
    execute = sub.add_parser('execute', help='Consume approved Factory task once; independently compare with REE')
    execute.add_argument('--session', type=Path, required=True)
    execute.add_argument('--approval', type=Path, required=True)
    execute.add_argument('--approval-sha256', required=True)
    execute.add_argument('--allow-trusted-local', action='store_true')
    for action in ('status', 'verify'):
        command = sub.add_parser(action)
        command.add_argument('--session', type=Path, required=True)
    check = sub.add_parser('check', help='Internal trusted criterion checker, executes public examples')
    check.add_argument('--examples', type=Path, required=True)
    check.add_argument('--examples-sha256', required=True)
    check.add_argument('--criterion', choices=('all', 'syntax', 'examples'), default='all')
    args = parser.parse_args(argv)
    from bridge_common import canonical, require
    require(not sys.flags.optimize, 'optimized Python is unsupported')
    if args.action == 'prepare':
        from system_pipeline import prepare_system
        result = prepare_system(args.manifest, args.manifest_sha256, args.output, args.allow_trusted_local)
    elif args.action == 'execute':
        from system_pipeline import execute_system
        result = execute_system(args.session, args.approval, args.approval_sha256, args.allow_trusted_local)
    elif args.action == 'status':
        from system_pipeline import status_system
        result = status_system(args.session)
    elif args.action == 'verify':
        from system_readback import verify_system
        result = verify_system(args.session)
    else:
        from system_candidate import check_candidate
        result = check_candidate(args.examples, args.examples_sha256, args.criterion)
    sys.stdout.buffer.write(canonical(result) + b'\n')
    return 2 if args.action == 'execute' and result.get('accepted') is not True else 0


if __name__ == '__main__':
    try:
        raise SystemExit(main())
    except (OSError, ValueError, RuntimeError, KeyError, TypeError) as error:
        sys.stderr.write('system refused: ' + type(error).__name__ + ': ' + str(error) + '\n')
        raise SystemExit(2)
