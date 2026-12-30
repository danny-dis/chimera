import hashlib
import json
import os
from pathlib import Path
import subprocess
import zipfile

repo = Path(__file__).resolve().parents[2]
archive = repo.parent / 'chimera-consolidation-recovery'
archive.mkdir(exist_ok=True)
raw = subprocess.check_output(['git', 'worktree', 'list', '--porcelain'], cwd=repo, text=True)
paths = [Path(line[9:]) for line in raw.splitlines() if line.startswith('worktree ')]
skip = {'.git', 'node_modules', 'dist', '.turbo', '.gitnexus', '.worktrees'}
receipts = []
for root in paths:
    if root.resolve() == repo:
        continue
    target = archive / (root.name + '.zip')
    if target.exists():
        raise RuntimeError(f'Recovery archive already exists: {target}')
    files = {}
    with zipfile.ZipFile(target, 'w', zipfile.ZIP_DEFLATED) as out:
        for base, dirs, names in os.walk(root):
            dirs[:] = [name for name in dirs if name not in skip]
            for name in names:
                file = Path(base) / name
                if name == '.git' or file.is_symlink():
                    continue
                relative = file.relative_to(root).as_posix()
                data = file.read_bytes()
                files[relative] = hashlib.sha256(data).hexdigest()
                out.writestr(relative, data)
        for name, args in [('git-status.txt', ['status', '--porcelain']), ('git-head.txt', ['rev-parse', 'HEAD']), ('git-working.patch', ['diff', '--binary', 'HEAD'])]:
            out.writestr('__recovery__/' + name, subprocess.check_output(['git', *args], cwd=root))
        out.writestr('__recovery__/manifest.json', json.dumps(files, indent=2))
    with zipfile.ZipFile(target) as check:
        for name, digest in files.items():
            if hashlib.sha256(check.read(name)).hexdigest() != digest:
                raise RuntimeError(f'Archive verification failed: {root}/{name}')
    receipts.append({'worktree': str(root), 'archive': str(target), 'files': len(files), 'verified': True})
    print(json.dumps(receipts[-1]), flush=True)
(archive / 'worktree-archive-receipts.json').write_text(json.dumps(receipts, indent=2), encoding='utf-8')
print('ARCHIVE_VERIFIED')
