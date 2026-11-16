"""Bounded physical source observations, not execution or universal prose review."""
import ast
import os
from pathlib import Path
import re
import stat
import sys

from task_app_grader.evidence import check_pin, file_pin
from .api import OracleFailure

APP_FILES = frozenset(('server.py', 'storage.py', 'index.html', 'README.md',
                       'ACCEPTANCE.md', '.gitignore', '.gitattributes'))
MAX_FILE_BYTES = 1024 * 1024
MAX_SOURCE_BYTES = 4 * MAX_FILE_BYTES
MAX_ENTRIES = 64
DOC_RULES = {
    'README.md': (
        'Python 3.11 or newer; standard library only.',
        'python server.py --port 0 --db PATH',
        'Replace PATH with the SQLite database file to use.',
        'Open the announced URL in a browser.',
        'Data persists in the SQLite file selected by --db.',
        'GET /api/items', 'POST /api/items', 'GET /api/reservations',
        'POST /api/reservations', 'PATCH /api/reservations/<id>'),
    'ACCEPTANCE.md': ('These journeys describe expected behavior; no test execution is claimed here.',),
    'acceptance_sections': ('Journeys', 'Limitations'),
    'independent_review': ('create/reserve/release and restart journeys',
                           'local-only, non-production scope', 'unsupported execution claims'),
}


def metadata_config(value):
    if (type(value) is not dict or set(value) != {'.gitignore', '.gitattributes'}
            or any(type(digest) is not str or re.fullmatch('[0-9a-f]{64}', digest) is None
                   for digest in value.values())):
        raise OracleFailure('metadata-configuration', 'Two literal operator metadata SHA-256 values required',
                            'infrastructure_failure')
    return dict(value)


def _identity(info):
    return dict(device=info.st_dev, inode=info.st_ino, size=info.st_size,
                mtime_ns=info.st_mtime_ns, links=info.st_nlink, mode=info.st_mode,
                attributes=getattr(info, 'st_file_attributes', 0))


def _linked(info):
    return stat.S_ISLNK(info.st_mode) or bool(getattr(info, 'st_file_attributes', 0) & 0x400)


def source_snapshot(app, metadata_sha256):
    """No imports/spawn/writes; never descend into directories (including root .git).

    Invalid entries are retained as bounded physical observations. Oversized or
    unenumerable trees are not represented as a complete, stable source snapshot.
    """
    metadata = metadata_config(metadata_sha256)
    app = Path(app)
    result = dict(files=[], entries=[], violations=[], complete=True,
                  metadata_sha256=metadata, excluded='root .git metadata only')
    try:
        root = app.lstat()
        result['root'] = _identity(root)
        if _linked(root) or not stat.S_ISDIR(root.st_mode):
            result['violations'].append('app root must be an unlinked directory')
            return result
        with os.scandir(app) as stream:
            entries = []
            for entry in stream:
                if len(entries) == MAX_ENTRIES:
                    result['complete'] = False
                    result['violations'].append('root entry limit exceeded')
                    break
                entries.append(entry.name)
        used = 0
        for name in sorted(entries):
            target = app / name
            info = target.lstat()
            if name == '.git' and not _linked(info) and (
                    stat.S_ISDIR(info.st_mode) or stat.S_ISREG(info.st_mode) and info.st_nlink == 1):
                continue
            result['entries'].append(dict(name=name, **_identity(info)))
            if _linked(info) or not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
                result['violations'].append('non-regular, linked or directory entry: ' + name)
                continue
            if name not in APP_FILES:
                result['violations'].append('unexpected source file: ' + name)
            if info.st_size > MAX_FILE_BYTES or used + info.st_size > MAX_SOURCE_BYTES:
                result['complete'] = False
                result['violations'].append('source byte limit exceeded: ' + name)
                continue
            used += info.st_size
            pin = file_pin(target)
            if _identity(target.lstat()) != _identity(info):
                raise OSError('source changed during snapshot')
            result['files'].append(pin)
            if name in metadata and pin['sha256'] != 'sha256:' + metadata[name]:
                result['violations'].append('operator metadata changed: ' + name)
        names = set(entries) - {'.git'}
        if names != APP_FILES:
            result['violations'].append('exact seven-file source layout required')
    except (OSError, ValueError) as error:
        result['complete'] = False
        result['violations'].append('physical source read failed: ' + type(error).__name__)
    return result


def _read(pin):
    check_pin(pin)
    with Path(pin['path']).open('rb') as stream:
        raw = stream.read(MAX_FILE_BYTES + 1)
    if len(raw) > MAX_FILE_BYTES:
        raise OracleFailure('source-bounds', 'source grew beyond read limit')
    check_pin(pin)
    return raw


def admit(app, snapshot):
    """Return literal documentation/import observations; never execute candidate code."""
    if snapshot['violations'] or not snapshot['complete']:
        raise OracleFailure('source-layout', '; '.join(snapshot['violations']))
    pins = {Path(pin['path']).name: pin for pin in snapshot['files']}
    checks = ['source-layout', 'source-metadata-preserved']
    imports = {}
    for name in ('server.py', 'storage.py'):
        try:
            tree = compile(_read(pins[name]), str(Path(app) / name), 'exec',
                           flags=ast.PyCF_ONLY_AST, dont_inherit=True)
        except (SyntaxError, UnicodeError, ValueError, RecursionError) as error:
            raise OracleFailure('source-python-syntax', name + ': ' + type(error).__name__) from error
        observed = set()
        for node in ast.walk(tree):
            if isinstance(node, ast.Import):
                observed.update(alias.name.split('.')[0] for alias in node.names)
            elif isinstance(node, ast.ImportFrom):
                if node.level:
                    raise OracleFailure('source-stdlib-imports', 'Relative package imports unavailable in script launch')
                observed.add((node.module or '').split('.')[0])
        if observed - (sys.stdlib_module_names | {'storage'}):
            raise OracleFailure('source-stdlib-imports', 'Non-stdlib static imports in ' + name)
        imports[name] = sorted(observed)
    checks += ['source-python-syntax', 'source-stdlib-imports']
    docs = {}
    for name in ('README.md', 'ACCEPTANCE.md'):
        try:
            text = _read(pins[name]).decode('utf-8', 'strict')
        except UnicodeError as error:
            raise OracleFailure('source-documentation', name + ' must be UTF-8') from error
        missing = [token for token in DOC_RULES[name] if token not in text]
        sections = {}
        if name == 'ACCEPTANCE.md':
            for heading in DOC_RULES['acceptance_sections']:
                match = re.search(r'(?m)^## ' + re.escape(heading) + r'\s*\r?\n([\s\S]*?)(?=^## |\Z)', text)
                sections[heading] = bool(match and match[1].strip())
        docs[name] = dict(text=text, missing_literal_tokens=missing, nonempty_sections=sections)
    observations = dict(documents=docs, static_imports=imports, rules=DOC_RULES,
                        semantic_review_required=True,
                        scope='literal selected convention and physical readback; not universal prose judgment',
                        import_scope='static roots in controller stdlib catalogue plus storage; -S -E -B startup checked separately; '
                                     'not universal dynamic-import proof or hostile containment')
    if any(row['missing_literal_tokens'] or not all(row['nonempty_sections'].values()) for row in docs.values()):
        error = OracleFailure('source-documentation', 'Selected literal documentation convention not met')
        error.observations = observations
        raise error
    checks.append('source-documentation')
    return checks, observations
