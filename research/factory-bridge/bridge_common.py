"""Strict, bounded local bridge I/O. Cooperative host access, not a sandbox."""
import json
import math
import hashlib
import os
from pathlib import Path
import re
import stat
import subprocess
import threading
import time

MAX_BYTES = 24 * 1024 * 1024
MAX_PIN_BYTES = 512 * 1024 * 1024
MAX_DEPTH = 64
MAX_ITEMS = 100000


def safe_path(path, must_exist=False):
    try:
        text = os.fspath(path)
        require(type(text) is str and text and not any(ord(c) < 32 for c in text), "invalid path")
        require(not text.startswith(("\\\\", "//")), "UNC/device paths forbidden")
        parts = re.split(r"[\\/]", text)
        require(".." not in parts and "." not in parts, "dot path components forbidden")
        for index, part in enumerate(parts):
            if index == 0 and re.fullmatch(r"[A-Za-z]:", part):
                continue
            require(not any(c in part for c in ':<>"|?*'), "unsafe Windows path/ADS")
            require(not part.endswith((" ", ".")), "ambiguous Windows path")
            require(not re.fullmatch(r"(?i)(CON|PRN|AUX|NUL|COM[1-9¹²³]|LPT[1-9¹²³])(?:\..*)?", part),
                    "reserved Windows path")
        result = Path(text)
        require(result.is_absolute(), "absolute path required")
        chain = list(reversed(result.parents)) + [result]
        for ancestor in chain:
            try:
                info = ancestor.lstat()
            except FileNotFoundError:
                continue
            require(not stat.S_ISLNK(info.st_mode) and
                    not getattr(info, "st_file_attributes", 0) & 0x400, "link/reparse ancestor")
            if ancestor != result:
                require(stat.S_ISDIR(info.st_mode), "non-directory ancestor")
        require(not must_exist or result.exists(), "path does not exist")
        return result
    except (OSError, TypeError, ValueError) as error:
        raise BridgeError(str(error)) from error


def read_bytes(path, limit=MAX_BYTES):
    try:
        require(type(limit) is int and 0 <= limit <= MAX_BYTES, "invalid read limit")
        target = safe_path(path, must_exist=True)
        require(stat.S_ISREG(target.stat().st_mode), "regular file required")
        with target.open("rb") as stream:
            before = os.fstat(stream.fileno())
            require(stat.S_ISREG(before.st_mode) and before.st_size <= limit, "file size/type limit")
            raw = stream.read(limit + 1)
            after = os.fstat(stream.fileno())
        require(len(raw) <= limit and len(raw) == before.st_size and
                (before.st_size, before.st_mtime_ns) == (after.st_size, after.st_mtime_ns), "file changed/oversized")
        safe_path(target, must_exist=True)
        return raw
    except OSError as error:
        raise BridgeError(str(error)) from error


def read_json(path, limit=MAX_BYTES):
    return parse_json(read_bytes(path, limit))


def new_bytes(path, raw):
    try:
        require(type(raw) is bytes, "bytes required")
        with safe_path(path).open("xb") as stream:
            stream.write(raw)
            stream.flush()
            os.fsync(stream.fileno())
    except OSError as error:
        raise BridgeError(str(error)) from error


def new_json(path, value):
    new_bytes(path, canonical(value))


def sha256(raw):
    require(type(raw) is bytes, "bytes required")
    return "sha256:" + hashlib.sha256(raw).hexdigest()


def file_pin(path):
    target = safe_path(path, must_exist=True)
    try:
        require(stat.S_ISREG(target.stat().st_mode), "regular pinned file required")
        digest, count = hashlib.sha256(), 0
        with target.open("rb") as stream:
            before = os.fstat(stream.fileno())
            require(stat.S_ISREG(before.st_mode) and before.st_size <= MAX_PIN_BYTES, "pinned file size/type limit")
            while chunk := stream.read(1024 * 1024):
                count += len(chunk)
                require(count <= MAX_PIN_BYTES, "pinned file grew over limit")
                digest.update(chunk)
            after = os.fstat(stream.fileno())
        current = safe_path(target, must_exist=True).stat()
        identity = lambda info: (info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns)
        require(count == before.st_size and identity(before) == identity(after) == identity(current), "pinned file changed during hashing")
        return {"path": str(target), "sha256": "sha256:" + digest.hexdigest(), "byte_len": count}
    except OSError as error:
        raise BridgeError(str(error)) from error


def check_pin(pin):
    require(type(pin) is dict and set(pin) == {"path", "sha256", "byte_len"}, "invalid pin fields")
    require(type(pin["path"]) is str and type(pin["sha256"]) is str and
            re.fullmatch(r"sha256:[0-9a-f]{64}", pin["sha256"]) and
            type(pin["byte_len"]) is int and 0 <= pin["byte_len"] <= MAX_PIN_BYTES, "invalid pin types/digest")
    target = safe_path(pin["path"], must_exist=True)
    require(file_pin(target) == pin, "pinned file drift")
    return target


def capture(command, output, timeout, limit=MAX_BYTES, cancel=None):
    """Capture two bounded streams. Uncertainty/truncation is never valid output.

    `output` must not exist. Deadline/overflow returns invalid, unknown-effect
    metadata; spawn/interrupt errors raise after receipts. Parent kill cannot
    prove descendant termination. Cancellation callbacks get bounded wait only.
    """
    require(type(command) is list and command and all(type(v) is str and v and "\0" not in v for v in command), "literal command list required")
    require(not command[0].lower().endswith((".cmd", ".bat")), "batch shell execution forbidden")
    require(type(timeout) in (int, float) and math.isfinite(timeout) and timeout > 0, "invalid timeout")
    require(type(limit) is int and 0 < limit <= MAX_BYTES, "invalid capture limit")
    output = safe_path(output)
    try:
        output.mkdir(exist_ok=False)
    except OSError as error:
        raise BridgeError(str(error)) from error
    started, proc, failure = time.monotonic(), None, None
    new_json(output / "intent.json", {"command": command, "timeout_secs": timeout, "limit": limit, "status": "intent"})
    streams, threads, overflow, stop = {}, [], threading.Event(), threading.Event()
    lock, errors, completed = threading.Lock(), [], set()
    timed_out = interrupted = killed = False
    cancel_state = {"attempted": False, "completed": False, "error": None}

    def drain(name, pipe):
        size = 0
        try:
            while not stop.is_set():
                chunk = pipe.read(65536)
                if not chunk:
                    completed.add(name)
                    break
                with lock:
                    if stop.is_set():
                        break
                    kept = chunk[:max(0, limit - size)]
                    streams[name].write(kept)
                    size += len(kept)
                    if len(kept) != len(chunk):
                        overflow.set()
        except BaseException as error:
            errors.append(str(error))
            overflow.set()
        finally:
            pipe.close()

    def request_cancel():
        cancel_state["attempted"] = True
        try:
            cancel()
            cancel_state["completed"] = True
        except BaseException as error:
            cancel_state["error"] = str(error)

    try:
        for name in ("stdout", "stderr"):
            streams[name] = (output / (name + ".bin")).open("xb", buffering=0)
        environment = {k: v for k, v in os.environ.items() if k.upper() in
                       {"PATH", "SYSTEMROOT", "WINDIR", "SYSTEMDRIVE", "COMSPEC", "TEMP", "TMP", "TMPDIR", "PATHEXT"}}
        proc = subprocess.Popen(command, shell=False, stdin=subprocess.DEVNULL,
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                env=environment, cwd=output, bufsize=0)
        for name in streams:
            thread = threading.Thread(target=drain, args=(name, getattr(proc, name)), daemon=True)
            thread.start()
            threads.append(thread)
        while proc.poll() is None or any(t.is_alive() for t in threads):
            if overflow.is_set():
                break
            if time.monotonic() - started >= timeout:
                timed_out = True
                break
            time.sleep(.01)
    except KeyboardInterrupt as error:
        interrupted, failure = True, error
    except BaseException as error:
        failure = error
    finally:
        abnormal = timed_out or interrupted or overflow.is_set() or failure is not None
        if abnormal and (proc is not None or interrupted):
            if cancel is not None:
                thread = threading.Thread(target=request_cancel, daemon=True)
                thread.start()
                thread.join(2)
        if abnormal and proc is not None:
            try:
                proc.wait(timeout=.25)
            except subprocess.TimeoutExpired:
                proc.kill()  # Parent only; descendants remain explicitly unknown.
                killed = True
                try:
                    proc.wait(timeout=.5)
                except subprocess.TimeoutExpired:
                    pass
        for thread in threads:
            thread.join(.25)
        with lock:
            stop.set()
            for stream in streams.values():
                stream.flush()
                os.fsync(stream.fileno())
                stream.close()
        raw = {name: read_bytes(output / (name + ".bin"), limit) for name in streams}
        unknown = bool(interrupted or (proc is not None and (abnormal or len(completed) != 2)))
        result = {"exit_code": proc.poll() if proc else None,
                  "stdout": raw.get("stdout", b""), "stderr": raw.get("stderr", b""),
                  "unknown_effect": unknown, "timed_out": timed_out,
                  "output_limit_exceeded": overflow.is_set()}
        receipt = {k: v for k, v in result.items() if k not in ("stdout", "stderr")}
        receipt.update({"command": command, "duration_secs": time.monotonic() - started,
                        "valid": not abnormal and len(completed) == 2,
                        "interrupted": interrupted, "parent_killed": killed,
                        "descendants_stopped": False, "pipes_complete": len(completed) == 2,
                        "cancel": dict(cancel_state), "errors": errors,
                        "status": "failed" if abnormal else "exited", "error": str(failure) if failure else None})
        for name, data in raw.items():
            receipt[name] = {"sha256": sha256(data), "byte_len": len(data)}
        new_json(output / "process.json", receipt)
    if failure is not None:
        raise BridgeError("capture interrupted/failed; inspect " + str(output)) from failure
    return result


class BridgeError(ValueError):
    """Fail-closed bridge boundary violation."""


def require(condition, message):
    if not condition:
        raise BridgeError(message)


def _validate_json(value):
    pending, count = [(value, 0)], 0
    while pending:
        item, depth = pending.pop()
        count += 1
        require(count <= MAX_ITEMS and depth <= MAX_DEPTH, "JSON complexity limit")
        kind = type(item)
        require(kind in (dict, list, str, int, float, bool, type(None)), "non-JSON type")
        if kind is dict:
            require(all(type(k) is str for k in item), "JSON keys must be strings")
            pending.extend((v, depth + 1) for v in item.values())
        elif kind is list:
            pending.extend((v, depth + 1) for v in item)
        elif kind is float:
            require(math.isfinite(item), "nonfinite JSON number")


def canonical(value):
    try:
        _validate_json(value)
        return json.dumps(value, sort_keys=True, ensure_ascii=False,
                          allow_nan=False, separators=(",", ":")).encode("utf-8", "strict")
    except (ValueError, TypeError, UnicodeError, RecursionError) as error:
        raise BridgeError(str(error)) from error


def parse_json(raw):
    def pairs(items):
        result = {}
        for key, value in items:
            require(key not in result, "duplicate JSON key")
            result[key] = value
        return result

    try:
        require(type(raw) is bytes and len(raw) <= MAX_BYTES, "invalid JSON bytes/size")
        value = json.loads(raw.decode("utf-8", "strict"), object_pairs_hook=pairs,
                           parse_constant=lambda _: require(False, "nonfinite JSON constant"))
        _validate_json(value)
        canonical(value)  # Reject unpaired escaped UTF-16 surrogates too.
        return value
    except (ValueError, TypeError, UnicodeError, RecursionError) as error:
        raise BridgeError(str(error)) from error
