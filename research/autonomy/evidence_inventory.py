"""Bounded recursive ordinary-file evidence inventory; no writes or repair."""
import os
from pathlib import Path
from bridge_common import file_pin, require, safe_path

MAX_ENTRIES = 4096
MAX_BYTES = 128 * 1024 * 1024


def inventory_files(roots):
    pending = []
    for root in roots:
        require(len(pending) < MAX_ENTRIES, 'evidence root entry limit')
        pending.append(root)
    pins, entries, total = [], 0, 0
    while pending:
        path = safe_path(pending.pop(), must_exist=True)
        entries += 1
        require(entries <= MAX_ENTRIES, 'evidence entry count limit')
        if path.is_dir():
            with os.scandir(path) as children:
                for child in children:
                    require(entries + len(pending) < MAX_ENTRIES, 'evidence pending entry limit')
                    pending.append(Path(child.path))
        else:
            size = path.stat().st_size
            require(total + size <= MAX_BYTES, 'evidence byte limit')
            pin = file_pin(path)
            total += pin['byte_len']
            require(total <= MAX_BYTES, 'evidence grew beyond byte limit')
            pins.append(pin)
    return sorted(pins, key=lambda p: p['path'])
