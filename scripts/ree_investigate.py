"""Bounded native REE request/run and read-only replay.

Run: python -B scripts/ree_investigate.py run --request C:/evidence/request.json
       --trusted-local --allow-engine-execution --allow-loopback-ipc
Replay: python -B scripts/ree_investigate.py replay --directory C:/evidence/session

See research/investigation/investigation_contract.py for the exact request sample.
No target execution. Executable pins are not Cargo/source proofs; selected native
files do not attest whole installations. Native engine readiness is independent.
"""
import argparse
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'research/investigation'))
from investigation_runner import replay, run
from bridge_common import BridgeError


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='action', required=True)
    execute = sub.add_parser('run', help='Execute a pinned, bounded native request')
    execute.add_argument('--request', required=True)
    execute.add_argument('--resource-policy', required=True)
    execute.add_argument('--resource-policy-sha256', required=True)
    for flag in ('trusted-local', 'allow-engine-execution', 'allow-loopback-ipc'):
        execute.add_argument('--' + flag, action='store_true')
    verify = sub.add_parser('replay', help='Verify retained evidence without dispatching')
    verify.add_argument('--directory', required=True)
    args = parser.parse_args(argv)
    try:
        result = run(args.request, args.trusted_local, args.allow_engine_execution,
                     args.allow_loopback_ipc, resource_policy_path=args.resource_policy,
                     resource_policy_sha256=args.resource_policy_sha256) if args.action == 'run' else replay(args.directory)
        print(json.dumps(result, sort_keys=True, indent=2))
        return 0 if result['status'] == 'completed' else 2
    except (BridgeError, OSError) as error:
        print(json.dumps({'status': 'rejected', 'error': str(error)}), file=sys.stderr)
        return 2


if __name__ == '__main__':
    raise SystemExit(main())
