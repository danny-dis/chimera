import importlib.util
import json
import pathlib
import sys
import time

import psutil
import pytest


MODULE = pathlib.Path(__file__).parents[2] / "scripts" / "ree_owned_guard.py"
SPEC = importlib.util.spec_from_file_location("ree_owned_guard", MODULE)
guard = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = guard
SPEC.loader.exec_module(guard)


PYTHON = sys.executable
HIGH_DISK = 2**40


def run(tmp_path, code, *, reserve=1, timeout=30, disk_probe=lambda: HIGH_DISK):
    receipt = tmp_path / "receipt.json"
    result = guard.guarded_run([PYTHON, "-c", code], tmp_path, receipt,
                               reserve_bytes=reserve, timeout_seconds=timeout,
                               disk_probe=disk_probe)
    return result, json.loads(receipt.read_text(encoding="utf-8"))


def eventually_gone(entries):
    deadline = time.monotonic() + 3
    while time.monotonic() < deadline:
        live = []
        for entry in entries:
            try:
                item = psutil.Process(entry["pid"])
                if item.create_time() == entry["creation_time"] and item.is_running():
                    live.append(entry)
            except psutil.NoSuchProcess:
                pass
        if not live:
            return
        time.sleep(.05)
    pytest.fail(f"owned processes still live: {live}")


def test_success_requires_cleanup_contract(tmp_path):
    result, receipt = run(tmp_path, "pass")
    assert result == 0
    assert receipt["state"] == "exited"
    assert receipt["cleanup"]["status"] == "passed"
    assert receipt["terminal"] is True


def test_nonzero_root_is_preserved(tmp_path):
    result, receipt = run(tmp_path, "import sys; raise SystemExit(7)")
    assert result == 7
    assert receipt["state"] == "exited"
    assert receipt["cleanup"]["status"] == "passed"


def test_preflight_reserve_refusal_does_not_start_command(tmp_path):
    result, receipt = run(tmp_path, "raise RuntimeError('must not run')", reserve=1,
                          disk_probe=lambda: 0)
    assert result == 70
    assert receipt["state"] == "resource_refused"
    assert "root_pid" not in receipt
    assert receipt["terminal"] is True


def test_low_disk_preserves_resource_stop_reason(tmp_path):
    values = iter((HIGH_DISK, 0))
    result, receipt = run(tmp_path, "import time; time.sleep(30)",
                          disk_probe=lambda: next(values))
    assert result == 70
    assert receipt["state"] == "resource_stopped"
    assert receipt["cleanup"]["status"] == "passed"


def test_timeout_preserves_timeout_stop_reason(tmp_path):
    result, receipt = run(tmp_path, "import time; time.sleep(30)", timeout=.1)
    assert result == 124
    assert receipt["state"] == "timeout_stopped"
    assert receipt["cleanup"]["status"] == "passed"


class ProcessDouble:
    def __init__(self, pid, creation_time, *, running=True, wait_denied=False,
                 identity_denied=False, disappeared=False):
        self.pid = pid
        self._creation_time = creation_time
        self.running = running
        self.wait_denied = wait_denied
        self.identity_denied = identity_denied
        self.disappeared = disappeared
        self.killed = False

    def create_time(self):
        if self.disappeared:
            raise psutil.NoSuchProcess(self.pid)
        if self.identity_denied:
            raise psutil.AccessDenied(self.pid)
        return self._creation_time

    def is_running(self):
        if self.identity_denied:
            raise psutil.AccessDenied(self.pid)
        return self.running

    def kill(self):
        self.killed = True
        # A kill request is not an exit observation. Denied-wait fixtures stay
        # live until an independent observation records their disappearance.
        if not self.wait_denied:
            self.running = False

    def wait(self, timeout=None):
        if self.wait_denied:
            self.running = False
            raise psutil.AccessDenied(self.pid)
        return 0


def clean(doubles):
    owned = {(item.pid, item._creation_time): item for item in doubles}
    record = {"cleanup": {"events": [], "unknown": [], "survivors": []}}
    guard._cleanup(owned, None, record, wait_seconds=.01)
    return record


def test_pid_reuse_is_not_killed_and_counts_as_original_gone():
    item = ProcessDouble(101, 2)
    owned = {(101, 1): item}
    record = {"cleanup": {"events": [], "unknown": [], "survivors": []}}
    guard._cleanup(owned, None, record, wait_seconds=.01)
    assert item.killed is False
    assert record["cleanup"]["status"] == "passed"
    assert any(event["status"] == "pid_reused" for event in record["cleanup"]["events"])


def test_disappeared_process_is_gone():
    record = clean([ProcessDouble(102, 1, disappeared=True)])
    assert record["cleanup"]["status"] == "passed"


def test_access_denied_wait_with_independent_gone_proof_passes():
    item = ProcessDouble(103, 1, wait_denied=True)
    record = clean([item])
    assert item.killed is True
    assert record["cleanup"]["status"] == "passed"
    assert any(event["stage"] == "wait" and event["status"] == "access_denied"
               for event in record["cleanup"]["events"])


def test_access_denied_wait_without_gone_proof_is_not_passed(monkeypatch):
    item = ProcessDouble(107, 1, wait_denied=True)

    def denied(timeout=None):
        raise psutil.AccessDenied(item.pid)

    monkeypatch.setattr(item, "wait", denied)
    record = clean([item])
    assert record["cleanup"]["status"] == "not_passed"
    assert record["cleanup"]["survivors"] == [{"pid": 107, "creation_time": 1}]


def test_access_denied_identity_is_unknown_and_not_passed():
    record = clean([ProcessDouble(104, 1, identity_denied=True)])
    assert record["cleanup"]["status"] == "not_passed"
    assert record["cleanup"]["unknown"]


def test_cleanup_continues_after_one_denied_observation():
    denied = ProcessDouble(105, 1, identity_denied=True)
    other = ProcessDouble(106, 1)
    record = clean([denied, other])
    assert other.killed is True
    assert record["cleanup"]["status"] == "not_passed"


def test_denied_children_discovery_cannot_return_success(tmp_path, monkeypatch):
    def denied_children(self, recursive=False):
        raise psutil.AccessDenied(self.pid)

    monkeypatch.setattr(guard.psutil.Process, "children", denied_children)
    result, receipt = run(tmp_path, "import time; time.sleep(.3)")
    assert result == guard.STOP_CLEANUP_INCOMPLETE
    assert receipt["state"] == "cleanup_incomplete"
    assert receipt["cleanup"]["status"] == "not_passed"
    assert any(item["stage"] == "discover_children" for item in receipt["cleanup"]["unknown"])


def test_successful_parent_cleans_verified_live_child(tmp_path):
    ready = tmp_path / "child.ready"
    release = tmp_path / "parent.release"
    child = "import time; time.sleep(30)"
    code = (
        "import subprocess, sys, pathlib, time; "
        f"child=subprocess.Popen([sys.executable, '-c', {child!r}]); "
        f"pathlib.Path({str(ready)!r}).write_text(str(child.pid)); "
        f"release=pathlib.Path({str(release)!r}); "
        "exec('while not release.exists():\\n time.sleep(.02)')"
    )
    observations = 0

    def disk_probe():
        nonlocal observations
        if ready.exists():
            observations += 1
        if observations >= 3:
            release.write_text("exit only after a live child was discoverable")
        return HIGH_DISK

    result, receipt = run(tmp_path, code, disk_probe=disk_probe)
    assert result == 0
    assert receipt["state"] == "exited"
    assert receipt["cleanup"]["status"] == "passed"
    assert len(receipt["owned_processes"]) >= 2
    assert int(ready.read_text()) in {item["pid"] for item in receipt["owned_processes"]}
    eventually_gone(receipt["owned_processes"])


def test_denied_wait_retains_an_accessible_live_survivor(monkeypatch):
    item = ProcessDouble(108, 1, wait_denied=True)

    def denied(timeout=None):
        raise psutil.AccessDenied(item.pid)

    monkeypatch.setattr(item, "wait", denied)
    record = clean([item])
    assert item.running is True
    assert item.create_time() == 1
    assert record["cleanup"]["status"] == "not_passed"
    assert record["cleanup"]["survivors"] == [{"pid": 108, "creation_time": 1}]


def family_code(ready):
    # The grandchild signals actual startup, not a guessed number of sleeps.
    grandchild = ("import pathlib, os, time; "
                  f"pathlib.Path({str(ready)!r}).write_text(str(os.getpid())); time.sleep(30)")
    child = ("import subprocess, sys, time; "
             f"subprocess.Popen([sys.executable, '-c', {grandchild!r}]); time.sleep(30)")
    return ("import subprocess, sys, time; "
            f"subprocess.Popen([sys.executable, '-c', {child!r}]); time.sleep(30)")


@pytest.mark.parametrize("kind", ["low_disk", "timeout"])
def test_live_child_and_grandchild_are_terminated(tmp_path, kind, monkeypatch):
    from types import SimpleNamespace

    ready = tmp_path / "grandchild.ready"
    ready_observations = 0
    clock_offset = 0.0
    real_monotonic = time.monotonic
    if kind == "timeout":
        # Inject expiry only after an actual live family exists and has had
        # another discovery cycle. The separate timeout test uses wall time.
        monkeypatch.setattr(guard, "time", SimpleNamespace(
            monotonic=lambda: real_monotonic() + clock_offset, sleep=time.sleep))

    def disk_probe():
        nonlocal ready_observations, clock_offset
        if ready.exists():
            ready_observations += 1
        if ready_observations >= 3:
            if kind == "low_disk":
                return 0
            clock_offset = 31.0
        return HIGH_DISK

    result, receipt = run(tmp_path, family_code(ready), timeout=30, disk_probe=disk_probe)
    expected, state = (70, "resource_stopped") if kind == "low_disk" else (124, "timeout_stopped")
    assert ready.is_file(), "all three real processes must start before injecting the stop"
    assert result == expected
    assert receipt["state"] == state
    assert receipt["cleanup"]["status"] == "passed"
    assert len(receipt["owned_processes"]) >= 3
    assert int(ready.read_text()) in {item["pid"] for item in receipt["owned_processes"]}
    eventually_gone(receipt["owned_processes"])
