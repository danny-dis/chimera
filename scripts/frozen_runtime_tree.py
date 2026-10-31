"""Bounded exact ordinary-file/directory closure for cooperative local runtimes."""
import hashlib
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import re
import stat
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'research/factory-bridge'))
from bridge_common import MAX_PIN_BYTES, require, safe_path

MAX_ENTRIES = 20000
MAX_BYTES = 2 * 1024 * 1024 * 1024


def member_pin(path, info):
    require(stat.S_ISREG(info.st_mode) and info.st_size <= MAX_PIN_BYTES, 'ordinary bounded runtime file required')
    identity = lambda value: (value.st_dev, value.st_ino, value.st_size, value.st_mtime_ns)
    digest, count = hashlib.sha256(), 0
    with path.open('rb') as stream:
        before = os.fstat(stream.fileno())
        require(identity(before) == identity(info), 'runtime member changed before hashing')
        while chunk := stream.read(1024 * 1024):
            count += len(chunk)
            require(count <= MAX_PIN_BYTES, 'runtime file grew beyond limit')
            digest.update(chunk)
        after = os.fstat(stream.fileno())
    current = path.lstat()
    require(not getattr(current, 'st_file_attributes', 0) & 0x400
            and count == info.st_size and identity(info) == identity(after) == identity(current),
            'runtime member changed during hashing')
    return {'sha256': 'sha256:' + digest.hexdigest(), 'byte_len': count}


def tree_inventory(root, *, max_entries=MAX_ENTRIES, max_bytes=MAX_BYTES):
    root = safe_path(root, must_exist=True)
    require(root.is_dir(), 'runtime tree directory required')
    require(type(max_entries) is int and 0 < max_entries <= MAX_ENTRIES
            and type(max_bytes) is int and 0 <= max_bytes <= MAX_BYTES, 'invalid runtime inventory limits')
    pending, entries, total, members = [root], {}, 0, []
    while pending:
        directory = pending.pop()
        with os.scandir(directory) as children:
            for entry in children:
                require(len(entries) < max_entries, 'runtime tree entry limit')
                path = Path(entry.path)
                info = path.lstat()
                require(not stat.S_ISLNK(info.st_mode) and not getattr(info, 'st_file_attributes', 0) & 0x400,
                        'linked/reparse runtime member')
                name = path.relative_to(root).as_posix()
                if stat.S_ISDIR(info.st_mode):
                    entries[name] = {'directory': True}
                    pending.append(path)
                else:
                    require(stat.S_ISREG(info.st_mode), 'ordinary runtime file required')
                    require(total + info.st_size <= max_bytes, 'runtime tree byte limit')
                    total += info.st_size
                    members.append((name, path, info))
                    entries[name] = None
    def hash_member(member):
        name, path, info = member
        return name, member_pin(path, info)
    with ThreadPoolExecutor(max_workers=8) as pool:
        for name, pin in pool.map(hash_member, members):
            entries[name] = pin
    safe_path(root, must_exist=True)
    return dict(sorted(entries.items()))


def check_tree(tree):
    require(type(tree) is dict and set(tree) == {'root', 'entries'}
            and type(tree['entries']) is dict, 'invalid frozen runtime tree')
    require(len(tree['entries']) <= MAX_ENTRIES, 'runtime tree entry limit')
    total = 0
    for name, entry in tree['entries'].items():
        require(type(name) is str and type(entry) is dict, 'invalid frozen runtime member')
        if set(entry) == {'directory'}:
            require(entry['directory'] is True, 'literal runtime directory marker required')
        else:
            require(set(entry) == {'sha256', 'byte_len'} and type(entry['sha256']) is str
                    and re.fullmatch('sha256:[0-9a-f]{64}', entry['sha256']) is not None
                    and type(entry['byte_len']) is int and 0 <= entry['byte_len'] <= MAX_PIN_BYTES,
                    'invalid frozen runtime member digest/length')
            total += entry['byte_len']
            require(total <= MAX_BYTES, 'runtime tree byte limit')
    require(tree_inventory(tree['root']) == tree['entries'], 'frozen runtime tree changed')
    return safe_path(tree['root'], must_exist=True)


def disjoint(first, second):
    require(first != second and not first.is_relative_to(second) and not second.is_relative_to(first),
            'frozen runtime inputs must be outside candidate/evidence ownership')
