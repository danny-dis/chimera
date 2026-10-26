"""Read-only resource/file prerequisites; never installs or executes a model."""
import argparse
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'research/autonomy'))
from readiness import assess
from bridge_common import BridgeError, new_json, read_json


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--request', required=True, help='Absolute path to strict request JSON')
    parser.add_argument('--output', help='Optional absolute NEW JSON path, exclusive create only')
    args = parser.parse_args(argv)
    try:
        report = assess(read_json(args.request))
        if args.output is not None:
            new_json(args.output, report)
    except (BridgeError, OSError, ValueError) as error:
        print(json.dumps({'passed': False, 'qualified': False, 'recommended': False,
                          'model_call_performed': False, 'error': str(error)}))
        return 2
    print(json.dumps(report, indent=2, allow_nan=False))
    return 0 if report['passed'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
