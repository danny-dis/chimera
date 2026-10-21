"""Passive, project-scoped apk-reverse inventory verification (stdlib only).

No upstream imports, tool execution, device enumeration, downloads or installs.
Tool presence is not execution qualification. Local hashes are not signatures;
this trusted-local reader does not prevent privileged modify/restore races.
"""
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import shutil
import stat

SOURCE_URL = "https://github.com/newliver666/apk-reverse"
SOURCE_COMMIT = "4aaa586725313b4b58b653df72635925fcad2be1"
INVENTORY_SHA256 = "6551043645f433b7f3483a68100ca6f7d880f1bd1c473e24cce2842820e7a373"
VENDOR_ROOT = "third_party/apk-reverse"
LOCK_PATH = "tasks/ree/apk-reverse.lock.json"
MAX_LOCK_BYTES = 1048576
MAX_FILES = 2048
MAX_TOTAL_BYTES = 8388608
TOOLS = ("java", "javac", "adb", "zipalign", "apksigner", "jadx", "apktool", "frida", "rasc", "droidasc", "dexsql")


def _unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate JSON key: " + key)
        result[key] = value
    return result


def _ordinary(path):
    meta = path.lstat()
    if stat.S_ISLNK(meta.st_mode) or getattr(meta, "st_file_attributes", 0) & 0x400:
        raise ValueError("symlink/reparse path rejected: " + str(path))
    if not stat.S_ISREG(meta.st_mode) and not stat.S_ISDIR(meta.st_mode):
        raise ValueError("special path rejected: " + str(path))
    return meta


def _ancestors(path):
    for item in (path, *path.parents):
        _ordinary(item)


def _relative(value):
    if not isinstance(value, str) or not value or len(value) > 512:
        raise ValueError("bounded relative inventory path required")
    parts = value.split("/")
    reserved = {"CON", "PRN", "AUX", "NUL", *("COM" + str(n) for n in range(1, 10)), *("LPT" + str(n) for n in range(1, 10))}
    for part in parts:
        if (part in ("", ".", "..") or not re.fullmatch(r"[A-Za-z0-9_.-]+", part)
                or part.endswith((".", " ")) or part.split(".")[0].upper() in reserved):
            raise ValueError("unsafe inventory path: " + value)
    if PurePosixPath(value).is_absolute():
        raise ValueError("absolute inventory path rejected")
    return value


def _manifest(root):
    lock_path = root / LOCK_PATH
    _ancestors(lock_path)
    meta = _ordinary(lock_path)
    if not stat.S_ISREG(meta.st_mode) or meta.st_size > MAX_LOCK_BYTES:
        raise ValueError("regular bounded inventory lock required")
    with lock_path.open("rb") as stream:
        data = stream.read(MAX_LOCK_BYTES + 1)
    if len(data) > MAX_LOCK_BYTES:
        raise ValueError("inventory lock grew beyond quota")
    lock = json.loads(data, object_pairs_hook=_unique_object)
    keys = {"schema_version", "source", "vendor_root", "tree_mapping", "inventory_sha256", "files"}
    if not isinstance(lock, dict) or set(lock) != keys or type(lock["schema_version"]) is not int or lock["schema_version"] != 1:
        raise ValueError("invalid inventory schema")
    source = {"url": SOURCE_URL, "commit": SOURCE_COMMIT, "skill_tree": "skills/apk-reverse"}
    mapping = {"skills/apk-reverse/": VENDOR_ROOT + "/", "LICENSE": VENDOR_ROOT + "/LICENSE"}
    if lock["source"] != source or lock["vendor_root"] != VENDOR_ROOT or lock["tree_mapping"] != mapping:
        raise ValueError("inventory source pin or mapping mismatch")
    entries = lock["files"]
    if not isinstance(entries, list) or not 1 <= len(entries) <= MAX_FILES:
        raise ValueError("nonempty bounded file inventory required")
    names = set()
    total = 0
    for entry in entries:
        if not isinstance(entry, dict) or set(entry) != {"path", "upstream_path", "bytes", "sha256"}:
            raise ValueError("invalid file inventory entry")
        name = _relative(entry["path"])
        if name.casefold() in names:
            raise ValueError("duplicate/case-alias inventory path: " + name)
        names.add(name.casefold())
        expected_source = "LICENSE" if name == "LICENSE" else "skills/apk-reverse/" + name
        if entry["upstream_path"] != expected_source:
            raise ValueError("upstream path mismatch")
        if type(entry["bytes"]) is not int or not 0 <= entry["bytes"] <= MAX_TOTAL_BYTES:
            raise ValueError("invalid inventory byte count")
        if not isinstance(entry["sha256"], str) or not re.fullmatch(r"[0-9a-f]{64}", entry["sha256"]):
            raise ValueError("invalid inventory digest")
        total += entry["bytes"]
    if total > MAX_TOTAL_BYTES:
        raise ValueError("inventory byte quota exceeded")
    canonical = json.dumps(entries, sort_keys=True, separators=(",", ":"), ensure_ascii=True).encode("ascii")
    if lock["inventory_sha256"] != INVENTORY_SHA256 or hashlib.sha256(canonical).hexdigest() != INVENTORY_SHA256:
        raise ValueError("inventory is not the pinned file set")
    return lock


def _verify_tree(root, lock):
    vendor = root / VENDOR_ROOT
    _ancestors(vendor)
    if not vendor.is_dir():
        raise ValueError("vendor directory required")
    expected_files = {entry["path"] for entry in lock["files"]}
    expected_dirs = {parent.as_posix() for name in expected_files for parent in PurePosixPath(name).parents if parent.as_posix() != "."}
    actual_files, actual_dirs = set(), set()
    pending = [vendor]
    while pending:
        current = pending.pop()
        for child in current.iterdir():
            meta = _ordinary(child)
            name = child.relative_to(vendor).as_posix()
            if stat.S_ISDIR(meta.st_mode):
                actual_dirs.add(name)
                if name not in expected_dirs:
                    raise ValueError("unlisted directory: " + name)
                pending.append(child)
            else:
                actual_files.add(name)
                if name not in expected_files:
                    raise ValueError("unlisted file: " + name)
            if len(actual_files) + len(actual_dirs) > MAX_FILES * 2:
                raise ValueError("vendor entry quota exceeded")
    if actual_files != expected_files or actual_dirs != expected_dirs:
        raise ValueError("missing or unexpected vendor inventory entries")
    total = 0
    for entry in lock["files"]:
        path = vendor / entry["path"]
        meta = _ordinary(path)
        if not stat.S_ISREG(meta.st_mode) or meta.st_size != entry["bytes"]:
            raise ValueError("file size mismatch: " + entry["path"])
        with path.open("rb") as stream:
            data = stream.read(entry["bytes"] + 1)
        if len(data) != entry["bytes"] or hashlib.sha256(data).hexdigest() != entry["sha256"]:
            raise ValueError("content mismatch: " + entry["path"])
        total += len(data)
    return total


def inspect_status(repo):
    """Read the pinned local tree and PATH presence; never run/qualify tools."""
    root = Path(repo).absolute()
    result = {"schema_version": 1, "source": {"url": SOURCE_URL, "commit": SOURCE_COMMIT},
              "integrity": {"ok": False, "files": 0, "bytes": 0, "errors": []},
              "integration": "project-local-knowledge-pack", "android_profile_qualified": False,
              "native_cli_operation": False, "http_api_operation": False,
              "tools": {}, "limits": ["PATH presence is not execution verification or a complete dependency check.",
              "No tool is executed, no upstream module imported, and no device or network contacted.",
              "APK modification/signing/device/runtime/network work requires separate explicit authorization and qualification.",
              "Local content hashes are not signed supply-chain authentication or protection from concurrent privileged writers."]}
    try:
        lock = _manifest(root)
        total = _verify_tree(root, lock)
        result["integrity"].update(ok=True, files=len(lock["files"]), bytes=total)
    except (OSError, ValueError, TypeError, KeyError, RecursionError) as error:
        result["integrity"]["errors"].append(str(error))
        return result
    for name in TOOLS:
        found = shutil.which(name)
        result["tools"][name] = {"present_on_path": found is not None, "path": found, "execution_verified": False}
    return result


def main():
    result = inspect_status(Path(__file__).absolute().parents[1])
    print(json.dumps(result, indent=2))
    return 0 if result["integrity"]["ok"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
