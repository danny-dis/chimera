"""Bounded trusted-local child guard; not a sandbox or global process cleaner."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import time

import psutil


STOP_RESOURCE = 70
STOP_TIMEOUT = 124
STOP_CLEANUP_INCOMPLETE = 125
_CLEANUP_WAIT_SECONDS = 2.0


def _event(cleanup, *, pid, creation_time, stage, status, detail=None):
    entry = {"pid": pid, "creation_time": creation_time, "stage": stage,
             "status": status}
    if detail is not None:
        entry["detail"] = detail
    cleanup["events"].append(entry)
    return entry


def _unknown(cleanup, token, stage, detail):
    entry = _event(cleanup, pid=token[0], creation_time=token[1], stage=stage,
                   status="access_denied", detail=detail)
    cleanup["unknown"].append(entry)


def _observe(item, token, cleanup, stage):
    """Return verified, gone, or unknown without trusting a reused PID."""
    try:
        current_creation_time = item.create_time()
    except psutil.NoSuchProcess:
        _event(cleanup, pid=token[0], creation_time=token[1], stage=stage,
               status="gone")
        return "gone"
    except psutil.AccessDenied as exc:
        _unknown(cleanup, token, stage, repr(exc))
        return "unknown"
    if current_creation_time != token[1]:
        _event(cleanup, pid=token[0], creation_time=token[1], stage=stage,
               status="pid_reused", detail="current creation time differs")
        return "gone"
    try:
        running = item.is_running()
    except psutil.NoSuchProcess:
        _event(cleanup, pid=token[0], creation_time=token[1], stage=stage,
               status="gone")
        return "gone"
    except psutil.AccessDenied as exc:
        _unknown(cleanup, token, stage, repr(exc))
        return "unknown"
    if not running:
        _event(cleanup, pid=token[0], creation_time=token[1], stage=stage,
               status="gone")
        return "gone"
    return "verified"


def _remaining(deadline):
    return max(0.0, deadline - time.monotonic())


def _cleanup(owned, root_process, record, *, wait_seconds=_CLEANUP_WAIT_SECONDS):
    """Kill only creation-time-verified processes and retain all uncertainty."""
    cleanup = record.setdefault("cleanup", {"events": [], "unknown": [], "survivors": []})
    cleanup.setdefault("events", [])
    cleanup.setdefault("unknown", [])
    cleanup.setdefault("survivors", [])
    deadline = time.monotonic() + max(0.0, wait_seconds)

    # A denial for one process must never prevent attempts on later verified ones.
    for token, item in reversed(list(owned.items())):
        if _observe(item, token, cleanup, "before_kill") != "verified":
            continue
        try:
            item.kill()
            _event(cleanup, pid=token[0], creation_time=token[1], stage="kill",
                   status="sent")
        except psutil.NoSuchProcess:
            _event(cleanup, pid=token[0], creation_time=token[1], stage="kill",
                   status="gone")
        except psutil.AccessDenied as exc:
            _unknown(cleanup, token, "kill", repr(exc))

    # This is the original, owned Popen handle, never a PID lookup. Its wait is
    # bounded and consequently cannot be redirected to a reused process.
    if root_process is not None:
        try:
            root_process.wait(timeout=_remaining(deadline))
            cleanup["root_wait"] = "returned"
        except subprocess.TimeoutExpired:
            cleanup["root_wait"] = "timeout"
        except OSError as exc:
            cleanup["root_wait"] = "error"
            cleanup["root_wait_error"] = repr(exc)

    for token, item in reversed(list(owned.items())):
        status = _observe(item, token, cleanup, "before_wait")
        if status != "verified":
            continue
        try:
            # psutil.wait_procs is intentionally not used here: in installed
            # psutil it calls Process.wait for each member, where AccessDenied
            # must be handled per owned identity so cleanup can continue.
            item.wait(timeout=_remaining(deadline))
        except psutil.NoSuchProcess:
            _event(cleanup, pid=token[0], creation_time=token[1], stage="wait",
                   status="gone")
        except (psutil.TimeoutExpired, subprocess.TimeoutExpired):
            _event(cleanup, pid=token[0], creation_time=token[1], stage="wait",
                   status="timeout")
        except psutil.AccessDenied as exc:
            _event(cleanup, pid=token[0], creation_time=token[1], stage="wait",
                   status="access_denied", detail=repr(exc))
        status = _observe(item, token, cleanup, "after_wait")
        if status == "verified":
            survivor = {"pid": token[0], "creation_time": token[1]}
            cleanup["survivors"].append(survivor)

    cleanup["status"] = "passed" if not cleanup["unknown"] and not cleanup["survivors"] else "not_passed"
    return cleanup["status"] == "passed"


def guarded_run(command, cwd, receipt, *, reserve_bytes, timeout_seconds, env=None,
                stdout=None, stderr=None, disk_probe=None):
    """Run a local command, stopping its verified process tree on guard failure."""
    cwd = Path(cwd)
    receipt = Path(receipt)
    if receipt.exists():
        raise ValueError("guard receipt must be fresh")
    free = disk_probe or (lambda: shutil.disk_usage(cwd).free)
    started = time.monotonic()
    record = {
        "state": "preflight",
        "command": [str(value) for value in command],
        "cwd": str(cwd),
        "reserve_bytes": reserve_bytes,
        "timeout_seconds": timeout_seconds,
        "owned_processes": [],
        "cleanup": {"events": [], "unknown": [], "survivors": [], "status": "not_started"},
        "disk_free_before": free(),
    }
    owned = {}
    process = None

    def save():
        record["elapsed_seconds"] = time.monotonic() - started
        temporary = receipt.with_name(f".{receipt.name}.{os.getpid()}.tmp")
        temporary.write_text(json.dumps(record, indent=2), encoding="utf-8")
        os.replace(temporary, receipt)

    def remember(candidate):
        try:
            token = (candidate.pid, candidate.create_time())
            if candidate.is_running() and token not in owned:
                owned[token] = candidate
                record["owned_processes"].append({"pid": token[0], "creation_time": token[1]})
        except psutil.NoSuchProcess:
            return
        except psutil.AccessDenied as exc:
            # An inaccessible candidate cannot be safely classified as gone.
            cleanup = record["cleanup"]
            token = (getattr(candidate, "pid", None), None)
            _unknown(cleanup, token, "discover", repr(exc))

    def discover():
        if process is None:
            return
        root = next(((token, item) for token, item in owned.items() if token[0] == process.pid), None)
        if root is None:
            return
        token, item = root
        if _observe(item, token, record["cleanup"], "discover") != "verified":
            return
        try:
            children = item.children(recursive=True)
        except psutil.NoSuchProcess:
            return
        except psutil.AccessDenied as exc:
            _unknown(record["cleanup"], token, "discover_children", repr(exc))
            return
        for child in children:
            remember(child)

    try:
        save()
        if record["disk_free_before"] < reserve_bytes:
            record.update(state="resource_refused", exit_code=STOP_RESOURCE)
            return STOP_RESOURCE
        process = subprocess.Popen([str(value) for value in command], cwd=cwd, env=env,
                                   stdout=stdout, stderr=stderr)
        remember(psutil.Process(process.pid))
        record.update(state="running", root_pid=process.pid)
        save()
        saved_at = time.monotonic()
        while process.poll() is None:
            discover()
            available = free()
            record["disk_free_latest"] = available
            if available < reserve_bytes:
                _cleanup(owned, process, record)
                record.update(state="resource_stopped", exit_code=STOP_RESOURCE)
                return STOP_RESOURCE
            if time.monotonic() - started > timeout_seconds:
                _cleanup(owned, process, record)
                record.update(state="timeout_stopped", exit_code=STOP_TIMEOUT)
                return STOP_TIMEOUT
            if time.monotonic() - saved_at >= 5:
                save()
                saved_at = time.monotonic()
            time.sleep(.05)

        discover()
        cleanup_passed = _cleanup(owned, process, record)
        root_code = process.returncode
        if root_code == 0 and not cleanup_passed:
            record.update(state="cleanup_incomplete", root_exit_code=root_code,
                          exit_code=STOP_CLEANUP_INCOMPLETE, disk_free_after=free())
            return STOP_CLEANUP_INCOMPLETE
        record.update(state="exited", exit_code=root_code, disk_free_after=free())
        return root_code
    except BaseException as exc:
        if process is not None:
            try:
                _cleanup(owned, process, record)
            except BaseException as cleanup_exc:
                record["cleanup_fatal_error"] = repr(cleanup_exc)
        record.update(state="guard_failed", error=repr(exc))
        raise
    finally:
        record["terminal"] = True
        save()
