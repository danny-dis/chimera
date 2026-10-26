"""Read-only trusted-local Git export identity, separate from runtime acceptance."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import stat
import subprocess


def _git(repo, *args):
    return subprocess.check_output(['git', '--no-replace-objects', '-C', str(repo), *args], stderr=subprocess.PIPE,
                                   timeout=60)


def _relative_path(name, *, prefix=False):
    if not isinstance(name, str):
        raise ValueError('explicit relative path required')
    parts = (name[:-1] if prefix and name.endswith('/') else name).split('/')
    if any(p in ('', '.', '..', '.git') for p in parts) or ':' in name or '\\' in name or '\0' in name:
        raise ValueError('explicit relative path required')
    return name


def _tree(repo, commit):
    entries = {}
    for row in _git(repo, 'ls-tree', '-rz', '--full-tree', commit).split(b'\0'):
        if row:
            metadata, raw_name = row.split(b'\t', 1)
            mode, kind, oid = metadata.decode('ascii').split()
            name = _relative_path(raw_name.decode('utf-8'))
            if kind != 'blob' or mode not in ('100644', '100755'):
                raise ValueError('only regular tracked files supported')
            entries[name] = (mode, oid)
    return entries


def _same_text(x, y):
    try:
        decoded = (x.decode('utf-8'), y.decode('utf-8'))
    except UnicodeDecodeError:
        return False
    if any(ord(c) < 32 and c not in '\t\r\n' or ord(c) == 127 for text in decoded for c in text):
        return False
    return x.replace(b'\r\n', b'\n') == y.replace(b'\r\n', b'\n')


def _working_file(repo, name, blob, *, allow_eol=False, expected_sha256=None):
    path = repo
    for part in name.split('/'):
        path = path / part
        if path.is_symlink() or getattr(path.lstat(), 'st_reparse_tag', None) == getattr(stat, 'IO_REPARSE_TAG_MOUNT_POINT', -1):
            raise ValueError('linked working path rejected: ' + name)
    if not path.is_file() or not path.resolve(strict=True).is_relative_to(repo):
        raise ValueError('regular in-repository file required: ' + name)
    content = path.read_bytes()
    if expected_sha256 is not None and hashlib.sha256(content).hexdigest() != expected_sha256:
        raise ValueError('frozen source bytes changed: ' + name)
    if content != blob and not _same_text(content, blob):
        raise ValueError('working file differs from accepted blob: ' + name)
    if content != blob and not allow_eol and expected_sha256 is None:
        raise ValueError('working bytes differ: ' + name)
    return content


def compare_export(source, artifact, commit, *, eol_paths=(), expected_source_sha256=None):
    """Require exact commit/trees and bytes, with explicitly allowed EOL-only deltas."""
    if not isinstance(commit, str) or not re.fullmatch(r'[0-9a-f]{40}|[0-9a-f]{64}', commit):
        raise ValueError('full lowercase commit object ID required')
    eol_paths = tuple(_relative_path(p, prefix=True) for p in eol_paths)
    source, artifact = Path(source).resolve(strict=True), Path(artifact).resolve(strict=True)
    for repo in (source, artifact):
        if _git(repo, 'rev-parse', 'HEAD').decode().strip() != commit:
            raise ValueError('HEAD differs from accepted commit')
        if _git(repo, 'status', '--porcelain', '--untracked-files=all'):
            raise ValueError('checkout is not clean')
    tree = _tree(source, commit)
    if tree != _tree(artifact, commit):
        raise ValueError('tracked tree differs')
    if expected_source_sha256 is not None:
        if not isinstance(expected_source_sha256, dict) or set(expected_source_sha256) != set(tree):
            raise ValueError('complete frozen source hash manifest required')
        if any(not isinstance(h, str) or not re.fullmatch('[0-9a-f]{64}', h)
               for h in expected_source_sha256.values()):
            raise ValueError('invalid frozen source SHA256')
    source_hashes, artifact_hashes, differences, blob_differences = {}, {}, [], {}
    for name, (mode, oid) in tree.items():
        blob = _git(source, 'cat-file', 'blob', oid)
        allowed = any(name == p or (p.endswith('/') and name.startswith(p)) for p in eol_paths)
        expected = None if expected_source_sha256 is None else expected_source_sha256[name]
        x = _working_file(source, name, blob, allow_eol=allowed, expected_sha256=expected)
        y = _working_file(artifact, name, blob, allow_eol=allowed or expected is not None)
        if x != blob or y != blob:
            blob_differences[name] = {'source_eol_only': x != blob, 'artifact_eol_only': y != blob}
        source_hashes[name] = hashlib.sha256(x).hexdigest()
        artifact_hashes[name] = hashlib.sha256(y).hexdigest()
        if x != y:
            if not allowed or not _same_text(x, y):
                raise ValueError('working bytes differ: ' + name)
            differences.append(name)
    return {'passed': True, 'runtime_qualified': False, 'commit': commit,
            'source': str(source), 'artifact': str(artifact), 'tracked_files': len(tree),
            'tree': {name: {'mode': row[0], 'object_id': row[1]} for name, row in tree.items()},
            'source_sha256': source_hashes, 'artifact_sha256': artifact_hashes,
            'eol_only_differences': differences, 'blob_eol_differences': blob_differences,
            'source_identity_policy': 'frozen-working-byte-manifest' if expected_source_sha256 is not None else 'accepted-blobs',
            'expected_source_sha256': expected_source_sha256}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source', required=True, type=Path)
    parser.add_argument('--artifact', required=True, type=Path)
    parser.add_argument('--commit', required=True)
    parser.add_argument('--allow-eol', action='append', default=[], metavar='RELATIVE_PATH')
    parser.add_argument('--source-manifest', type=Path,
                        help='Trusted frozen map of every source path to raw SHA256, external to candidate')
    args = parser.parse_args(argv)
    try:
        pins = None if args.source_manifest is None else json.loads(args.source_manifest.read_text(encoding='utf-8'))
        if args.source_manifest is not None and not isinstance(pins, dict):
            raise ValueError('explicit source manifest must be a JSON map')
        report = compare_export(args.source, args.artifact, args.commit, eol_paths=args.allow_eol,
                                expected_source_sha256=pins)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        report = {'passed': False, 'runtime_qualified': False,
                  'error': str(error) if isinstance(error, ValueError) else type(error).__name__}
    print(json.dumps(report, indent=2))
    return 0 if report['passed'] else 2


if __name__ == '__main__':
    raise SystemExit(main())
