"""Frozen workflow marker routes one worker to its exact file assignment."""
from pathlib import Path, PurePosixPath
import argparse
import io
import json
import re
import sys
from worker_budget import admit_worker


def select_owned(prompt, scopes):
    matches = [path for marker, path in scopes.items()
               if re.search(r'(?<![A-Za-z0-9_])' + re.escape(marker) + r'(?![A-Za-z0-9_:.-])', prompt)]
    if len(matches) != 1:
        raise ValueError('Exactly one approved workflow assignment required')
    path = PurePosixPath(matches[0])
    if path.is_absolute() or '..' in path.parts or '.git' in (x.lower() for x in path.parts):
        raise ValueError('Invalid assigned relative source path')
    return path.as_posix()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--scopes', type=Path, required=True)
    parser.add_argument('--evidence-root', type=Path, required=True)
    args = parser.parse_args()
    request = json.load(sys.stdin)
    scopes = json.loads(args.scopes.read_text())
    owned = select_owned(request['prompt'], scopes)
    admit_worker(args.evidence_root)
    sys.stdin = io.StringIO(json.dumps(request))
    sys.argv = ['factory_mote_worker.py', '--evidence-root', str(args.evidence_root),
                '--owns', owned, '--seconds', '300', '--require-review', '--reasoning-effort', 'low']
    from factory_mote_worker import main as worker_main
    return worker_main()


if __name__ == '__main__':
    raise SystemExit(main())
