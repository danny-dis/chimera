import hashlib
import re
import subprocess
import sys


def git(*args, data=None):
    return subprocess.check_output(['git', *args], input=data)


package = sys.argv[1]
assert package in ['core', 'cli', 'tools']
assert not git('diff', '--cached', '--name-only').strip(), 'Index must be empty before selecting the next commit'
changed = set(git('diff', '--name-only', '-z').decode().split('\0'))
changed.update(git('ls-files', '--others', '--exclude-standard', '-z').decode().split('\0'))
prefix = f'packages/chimera-{package}/src/'
excluded = {
    'packages/chimera-tools/src/tools/shell.ts',
    'packages/chimera-tools/src/__tests__/shell-orphan-ownership.real.test.ts',
    'packages/chimera-tools/src/__tests__/shell-quoting.real.test.ts',
}
files = sorted(file for file in changed if file.startswith(prefix) and file.endswith(('.ts', '.tsx')) and file not in excluded)
if package == 'cli':
    files.append('packages/chimera-cli/README.md')
if package == 'tools':
    files.append('scripts/test-cli-lazy-startup.cjs')
assert files
subprocess.check_call(['git', 'add', '--', *files])
if package == 'tools':
    file = 'packages/chimera-tools/src/tools/shell.ts'
    source = git('show', f'HEAD:{file}').decode()
    assert source.count("import { execa } from 'execa';") == 1
    source = source.replace("import { execa } from 'execa';", "import type { execa } from 'execa';")
    anchor = "    try {\n      const isWindows = process.platform === 'win32';"
    assert source.count(anchor) == 1
    source = source.replace(anchor, "    try {\n      const { execa } = require('execa') as typeof import('execa');\n      const isWindows = process.platform === 'win32';")
    digest = git('hash-object', '-w', '--stdin', data=source.encode()).decode().strip()
    subprocess.check_call(['git', 'update-index', '--cacheinfo', f'100644,{digest},{file}'])
    files.append(file)
actual = git('diff', '--cached', '--name-only', '-z').decode().strip('\0').split('\0')
assert set(actual) == set(files), 'Unexpected staged paths'
patterns = [
    r'AKIA[0-9A-Z]{16}', r'AIza[0-9A-Za-z_-]{35}',
    r'gh[pousr]_[A-Za-z0-9]{36}', r'github_pat_[A-Za-z0-9_]{70,}',
    r'sk-(?:proj-|ant-api\d+-)?[A-Za-z0-9_-]{40,}',
    r'xox[baprs]-[A-Za-z0-9-]{20,}', r'sk_live_[A-Za-z0-9]{20,}',
    r'-----BEGIN (?:RSA |OPENSSH |EC |PGP )?PRIVATE KEY-----',
]
findings = []
diff = git('diff', '--cached', '--unified=0').decode()
file = ''
for n, line in enumerate(diff.splitlines(), 1):
    if line.startswith('+++ b/'):
        file = line[6:]
    if line.startswith('+') and not line.startswith('+++') and any(re.search(pattern, line) for pattern in patterns):
        findings.append({'path': file, 'diffLine': n})
assert not findings, f'Potential credentials in staged changes (values withheld): {findings}'
print(f'Staged {len(actual)} explicit paths for {package}; credential-format scan found no matches.')
for file in actual:
    print(file)
print('Staged diff SHA256:', hashlib.sha256(git('diff', '--cached', '--binary')).hexdigest())
