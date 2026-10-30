"""Explicit trusted-local Research-to-Factory operator bridge (stdlib only).

No model calls, automatic adoption, daemon or deployment. See
../docs/GHOST-RESEARCH-FACTORY-BRIDGE.md for the evidence/approval contract.
"""
import argparse
from pathlib import Path
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'research' / 'factory-bridge'))


def bridge_parser():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='action', required=True)
    configure = sub.add_parser('configure', help='Create a separate opt-in bridge/store')
    configure.add_argument('--root', required=True, type=Path)
    configure.add_argument('--research', required=True, type=Path)
    configure.add_argument('--research-sha256', required=True)
    configure.add_argument('--timeout-secs', default=60, type=int)
    for action in ('submit', 'run', 'status', 'cancel', 'collect'):
        cmd = sub.add_parser(action)
        cmd.add_argument('--root', required=True, type=Path)
        cmd.add_argument('--study-id', required=True)
        if action == 'submit':
            cmd.add_argument('--benchmark-root', required=True, type=Path)
            cmd.add_argument('--python', required=True, type=Path)
        elif action == 'run':
            cmd.add_argument('--allow-trusted-local', action='store_true')
        elif action == 'collect':
            cmd.add_argument('--output', required=True, type=Path)
    verify = sub.add_parser('verify', help='Recheck collected report against native state/raw evidence')
    verify.add_argument('--root', required=True, type=Path)
    verify.add_argument('--collection', required=True, type=Path)
    template = sub.add_parser('template', help='Write an UNAPPROVED engineering handoff declaration')
    template.add_argument('--root', required=True, type=Path)
    template.add_argument('--collection', required=True, type=Path)
    template.add_argument('--spec', required=True, type=Path)
    template.add_argument('--factory', required=True, type=Path)
    template.add_argument('--factory-sha256', required=True)
    template.add_argument('--repo', required=True, type=Path)
    template.add_argument('--worker-program', required=True, type=Path)
    template.add_argument('--worker-sha256', required=True)
    template.add_argument('--worker-arg', action='append', default=[])
    template.add_argument('--worker-file', action='append', type=Path, default=[])
    template.add_argument('--allow-path', action='append', required=True)
    template.add_argument('--test-command', required=True)
    template.add_argument('--worker-timeout-secs', type=int, default=30)
    template.add_argument('--output', required=True, type=Path)
    execute = sub.add_parser('execute', help='Consume a separately approved, exact-byte-pinned handoff ONCE')
    execute.add_argument('--root', required=True, type=Path)
    execute.add_argument('--approval', required=True, type=Path)
    execute.add_argument('--approval-sha256', required=True)
    execute.add_argument('--allow-trusted-local', action='store_true')
    return parser


def bridge_main(argv=None):
    args = bridge_parser().parse_args(argv)
    from bridge_common import canonical, file_pin, require
    from bridge_lifecycle import bridge_configure, native
    from bridge_findings import collect_bridge_finding, verify_collected_finding

    def expected_pin(path, digest):
        pin = file_pin(path)
        require(pin['sha256'] == digest, 'executable differs from explicitly supplied literal digest')
        return pin

    if args.action == 'configure':
        value = bridge_configure(args.root, expected_pin(args.research, args.research_sha256),
                                 args.timeout_secs)
    elif args.action == 'submit':
        value = native(args.root, 'init', args.study_id,
                       ('--benchmark-root', str(args.benchmark_root), '--python', str(args.python)))
    elif args.action in ('run', 'status', 'cancel'):
        value = native(args.root, args.action, args.study_id,
                       allow_trusted_local=getattr(args, 'allow_trusted_local', False))
    elif args.action == 'collect':
        value = collect_bridge_finding(args.root, args.study_id, args.output)
    elif args.action == 'verify':
        value = verify_collected_finding(args.root, args.collection)
    elif args.action == 'template':
        from bridge_handoff import handoff_template
        value = handoff_template(
            args.root, args.collection, args.spec,
            expected_pin(args.factory, args.factory_sha256), args.repo,
            expected_pin(args.worker_program, args.worker_sha256), args.worker_arg,
            args.test_command, args.worker_file, args.allow_path, args.output,
            args.worker_timeout_secs)
    else:
        from bridge_handoff import execute_handoff
        value = execute_handoff(args.root, args.approval, args.approval_sha256,
                                allow_trusted_local=args.allow_trusted_local)
    sys.stdout.buffer.write(canonical(value) + b'\n')
    if args.action == 'execute' and value.get('passed') is not True:
        return 2
    if args.action == 'run' and value.get('status') != 'completed':
        return 4 if value.get('status') == 'failed' else 3
    return 0


if __name__ == '__main__':
    try:
        raise SystemExit(bridge_main())
    except (OSError, ValueError, RuntimeError) as error:
        sys.stderr.write('bridge refused: ' + str(error) + '\n')
        raise SystemExit(2)
