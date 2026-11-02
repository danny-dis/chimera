"""Prepare source-bound native app evidence; never run an app or publish it."""
import hashlib
import json
import os
from pathlib import Path
import re

from admission import _git_read, _relative, load_qualification, verify_source


def create_native_qualification(output, *, source, source_commit, source_tree,
                                native_state, native_final_stdout, native_final_stderr):
    """Write exclusively, then admit with the shared loader; retain rejected evidence.

    Source commit/tree and evidence pins must come from the trusted native caller,
    not from a candidate's claims. This does not attest model authorship.
    """
    if not all(isinstance(value, str) and re.fullmatch('[0-9a-f]{40}', value)
               for value in (source_commit, source_tree)):
        raise ValueError('expected exact accepted source commit and tree')
    source_path, output = Path(source), Path(output)
    if not source_path.is_absolute() or not output.is_absolute():
        raise ValueError('source and qualification output must be absolute')
    repository = source_path.resolve()
    if output.resolve().is_relative_to(repository):
        raise ValueError('qualification output must be outside accepted source')
    if output.parent.resolve() != output.parent:
        raise ValueError('qualification output parent must not be redirected')
    files = []
    records = _git_read(repository, 'ls-tree', '-r', '-z', '--full-tree', source_commit)
    for record in records.split(b'\0'):
        if not record:
            continue
        header, name = record.split(b'\t', 1)
        mode, kind, blob = header.decode('ascii').split()
        name = name.decode('utf-8')
        if mode not in ('100644', '100755') or kind != 'blob' or not _relative(name):
            raise ValueError('unsupported native source entry')
        path = repository / name
        if path.resolve() != path or not path.is_file():
            raise ValueError('native source path is redirected or missing')
        canonical = _git_read(repository, 'cat-file', 'blob', blob)
        raw = path.read_bytes()
        if raw != canonical:
            raise ValueError('native source bytes differ from accepted canonical blobs')
        digest = hashlib.sha256(canonical).hexdigest()
        files.append(dict(path=name, mode=mode, blob=blob, bytes=len(canonical),
                          sha256=digest, raw_bytes=len(raw), raw_sha256=digest,
                          eol_only_difference=False))
    proof = dict(schema_version=1, passed=True, kind='native_accepted_app',
                 source=str(source_path), source_commit=source_commit, source_tree=source_tree,
                 files=files, whole_app_accepted=True,
                 scope_label='Native accepted app (trusted operator evidence)',
                 native_state=native_state, native_final_stdout=native_final_stdout,
                 native_final_stderr=native_final_stderr)
    verify_source(proof)
    raw = json.dumps(proof, indent=2, ensure_ascii=False).encode('utf-8')
    with output.open('xb') as stream:
        stream.write(raw)
        stream.flush()
        os.fsync(stream.fileno())
    pin = dict(path=str(output), sha256='sha256:' + hashlib.sha256(raw).hexdigest(),
               byte_len=len(raw))
    load_qualification(output, pin)
    return pin
