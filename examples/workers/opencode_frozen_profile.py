"""Trusted-local cached overlay qualification, not OS isolation or billing proof.

Discovery freezes safe names only; it cannot prove global config stays unchanged.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import subprocess

from opencode_free_profile import build_profile, free_profile, validate_selection

LIMIT = 64 * 1024
FIELDS = {'schema_version', 'program_sha256', 'git_common_dir', 'model', 'steps', 'profile'}
FAILURES = (OSError, ValueError, TypeError, KeyError, UnicodeError,
            RecursionError, subprocess.SubprocessError)


def _plain_path(value, *, missing_leaf=False):
    path = Path(value)
    if not path.is_absolute() or '..' in path.parts:
        raise ValueError
    for item in (*reversed(path.parents), path):
        try:
            info = item.lstat()
        except FileNotFoundError:
            if missing_leaf and item == path:
                continue
            raise
        if stat.S_ISLNK(info.st_mode) or getattr(info, 'st_file_attributes', 0) & 0x400:
            raise ValueError
    return path


def _hex(value):
    if not isinstance(value, str) or re.fullmatch('[0-9a-f]{64}', value) is None:
        raise ValueError


def _pairs(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError
        result[key] = value
    return result


def _overlay(profile, model, steps):
    if not isinstance(profile, dict) or profile.get('snapshot') is not False:
        raise ValueError
    names = {}
    for field in ('agent', 'mcp'):
        entries = profile.get(field)
        if not isinstance(entries, dict) or len(entries) > 128:
            raise ValueError
        if any(not isinstance(value, dict) for value in entries.values()):
            raise ValueError
        names[field] = {name: {} for name in entries}
    if any(value.get('enabled') is not False for value in profile['mcp'].values()):
        raise ValueError
    actual_steps = profile['agent'].get('build', {}).get('steps')
    if type(actual_steps) is not int or actual_steps != steps:
        raise ValueError
    expected = build_profile(names, model, steps)
    if profile != expected:
        raise ValueError
    return expected


def _envelope(data, model, steps):
    if not isinstance(data, dict) or set(data) != FIELDS:
        raise ValueError
    if type(data['schema_version']) is not int or data['schema_version'] != 1:
        raise ValueError
    if type(data['steps']) is not int or data['steps'] != steps or data['model'] != model:
        raise ValueError
    _hex(data['program_sha256'])
    if not isinstance(data['git_common_dir'], str) or not Path(data['git_common_dir']).is_absolute():
        raise ValueError
    return _overlay(data['profile'], model, steps)


def _program_hash(program):
    digest = hashlib.sha256()
    path = _plain_path(program)
    if not stat.S_ISREG(path.lstat().st_mode):
        raise ValueError
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(chunk)
    return digest.hexdigest()


def _git_common(workspace):
    _plain_path(workspace)
    result = subprocess.run(
        ['git', '-C', str(workspace), 'rev-parse', '--path-format=absolute', '--git-common-dir'],
        stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
        shell=False, timeout=10, text=True, encoding='utf-8', errors='strict')
    if result.returncode != 0:
        raise ValueError
    common = result.stdout.rstrip('\r\n')
    if not Path(common).is_absolute():
        raise ValueError
    return common


def prepare_profile(program, model, steps, workspace, env, output_path):
    """Discover once with an operator-only 120s bound, exclusively write safe data."""
    try:
        validate_selection(model, steps)
        target = _plain_path(output_path, missing_leaf=True)
        if target.exists():
            raise ValueError
        program_hash = _program_hash(program)
        common = _git_common(workspace)
        profile = free_profile(program, model, steps, workspace, env, discovery_timeout=120)
        profile = _overlay(profile, model, steps)
        if program_hash != _program_hash(program) or Path(common) != Path(_git_common(workspace)):
            raise ValueError
        envelope = {'schema_version': 1, 'program_sha256': program_hash,
                    'git_common_dir': common, 'model': model,
                    'steps': steps, 'profile': profile}
        raw = json.dumps(envelope, ensure_ascii=True, sort_keys=True).encode('utf-8')
        if len(raw) > LIMIT:
            raise ValueError
        _plain_path(target, missing_leaf=True)
        with target.open('xb') as stream:
            stream.write(raw)
        return hashlib.sha256(raw).hexdigest()
    except FAILURES:
        raise ValueError('Frozen profile preparation failed') from None


def load_profile(path, expected_sha256, program, model, steps, workspace):
    """Read the exact operator-pinned bytes and return the cached safe overlay."""
    try:
        validate_selection(model, steps)
        _hex(expected_sha256)
        target = _plain_path(path)
        info = target.lstat()
        if not stat.S_ISREG(info.st_mode) or info.st_size > LIMIT:
            raise ValueError
        with target.open('rb') as stream:
            if os.fstat(stream.fileno()).st_size > LIMIT:
                raise ValueError
            raw = stream.read(LIMIT + 1)
        if len(raw) > LIMIT:
            raise ValueError
        if hashlib.sha256(raw).hexdigest() != expected_sha256:
            raise ValueError
        data = json.loads(raw, object_pairs_hook=_pairs)
        profile = _envelope(data, model, steps)
        if (data['program_sha256'] != _program_hash(program)
                or Path(data['git_common_dir']) != Path(_git_common(workspace))):
            raise ValueError
        return profile
    except FAILURES:
        raise ValueError('Frozen profile validation failed') from None
