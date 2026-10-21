"""Owned Windows process-exit proofs for Ghost Research; no provider/device calls.

Each broker receives a fresh console. Ctrl+C and Ctrl+Break broadcasts stay
inside it; targeted Ctrl+Break uses the owned controller process group.
Process handles are acquired while fixture-published descendants are alive.
Persisted application PIDs are never treated as recovery kill authority.
"""
import argparse
import ctypes
from ctypes import wintypes
import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import time

CASES = ("ranker-break", "evaluator-break", "ranker-ctrlc", "ranker-break-broadcast", "owner-death", "replication-break")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--benchmark-root", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--fixture-python", type=Path, required=True)
    parser.add_argument("--broker", choices=CASES)
    args = parser.parse_args()
    if os.name != "nt":
        raise RuntimeError("Windows-only acceptance; Unix execution is not claimed")
    binary = args.binary.resolve(strict=True)
    benchmark = args.benchmark_root.resolve(strict=True)
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    if args.broker:
        return broker(binary, benchmark, output, args.broker, args.fixture_python.resolve(strict=True))
    identity = hashlib.sha256(binary.read_bytes()).hexdigest()
    results = []
    for case in CASES:
        command = [sys.executable, str(Path(__file__).resolve()), "--binary", str(binary),
                   "--benchmark-root", str(benchmark), "--fixture-python", str(args.fixture_python.resolve(strict=True)),
                   "--output", str(output / case), "--broker", case]
        with (output / (case + ".stdout")).open("xb") as out, (output / (case + ".stderr")).open("xb") as err:
            completed = subprocess.run(command, stdout=out, stderr=err,
                                       creationflags=subprocess.CREATE_NEW_CONSOLE, timeout=180)
        result = {"case": case, "exit_code": completed.returncode}
        if (output / case / "receipt.json").exists():
            result["receipt"] = json.loads((output / case / "receipt.json").read_text())
        results.append(result)
        receipt = {"passed": all(r["exit_code"] == 0 and r.get("receipt", {}).get("passed") for r in results),
                   "complete": len(results) == len(CASES), "cases": results, "binary_sha256": identity,
                   "scope": "isolated Windows fixture engineering; not scientific improvement or hostile isolation"}
        (output / "receipt.json").write_text(json.dumps(receipt, indent=2), encoding="utf-8")
        if completed.returncode:
            raise RuntimeError(f"{case} failed; see {output / (case + '.stderr')}")
    assert hashlib.sha256(binary.read_bytes()).hexdigest() == identity
    print(json.dumps({"passed": len(results), "receipt": str(output / "receipt.json")}))
    return 0


def broker(binary, benchmark, output, case, fixture_python):
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel.OpenProcess.restype = wintypes.HANDLE
    kernel.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
    kernel.WaitForSingleObject.restype = wintypes.DWORD
    kernel.TerminateProcess.argtypes = [wintypes.HANDLE, wintypes.UINT]
    kernel.TerminateProcess.restype = wintypes.BOOL
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
    kernel.GetExitCodeProcess.restype = wintypes.BOOL
    kernel.GenerateConsoleCtrlEvent.argtypes = [wintypes.DWORD, wintypes.DWORD]
    kernel.GenerateConsoleCtrlEvent.restype = wintypes.BOOL
    checks, commands, handles = [], [], []
    child = None

    def save(passed=False):
        (output / "receipt.json").write_text(json.dumps({"passed": passed, "case": case,
            "checks": checks, "commands": commands, "owned_pids": [pid for pid, _ in handles]}, indent=2), encoding="utf-8")

    def check(name, condition):
        checks.append({"name": name, "passed": bool(condition)})
        save()
        if not condition:
            raise AssertionError(name)

    def cli(command, study, *extra, expected=0):
        argv = [str(binary), command, "--store", str(store), "--study-id", study, *map(str, extra)]
        completed = subprocess.run(argv, capture_output=True, timeout=180)
        index = len(commands)
        (output / f"command-{index}.stdout").write_bytes(completed.stdout)
        (output / f"command-{index}.stderr").write_bytes(completed.stderr)
        commands.append({"argv": argv, "exit_code": completed.returncode})
        save()
        if expected is not None and completed.returncode != expected:
            raise AssertionError(f"{command}: {completed.returncode}: {completed.stderr.decode(errors='replace')}")
        return completed.returncode, json.loads(completed.stdout) if completed.stdout.strip() else None

    store = output / "store"
    inputs = output / "inputs"
    inputs.mkdir()
    for name in ("ranker.py", "evaluator.py", "protocol.py", "benchmark.json", "baseline.json", "search-space.json"):
        shutil.copyfile(benchmark / name, inputs / name)
    phase = "evaluator" if case == "evaluator-break" else "ranker"
    # This deliberately instrumented interpreter is a test fixture, not a
    # qualified runtime. Registered scripts remain byte-identical and enforced.
    interpreter = output / "interpreter"
    interpreter.mkdir()
    proxy = interpreter / "fixture-python.exe"
    shutil.copyfile(fixture_python, proxy)
    (interpreter / "real-python.txt").write_text(sys.executable, encoding="utf-8")
    (interpreter / "pause-phase.txt").write_text(phase, encoding="utf-8")
    study = "replica" if case == "replication-break" else "active"
    if case == "replication-break":
        cli("init", "parent", "--benchmark-root", inputs, "--python", proxy)
        cli("run", "parent", "--allow-trusted-local")
        original = (store / "parent.json").read_bytes()
        argv = [str(binary), "reproduce", "--store", str(store), "--study-id", "parent", "--replication-id", study, "--allow-trusted-local"]
    else:
        cli("init", study, "--benchmark-root", inputs, "--python", proxy)
        argv = [str(binary), "run", "--store", str(store), "--study-id", study, "--allow-trusted-local"]
    # Non-ignoring handlers keep only this broker alive during broadcasts in
    # its private console. No inherited CTRL_C ignore flag is set.
    signal.signal(signal.SIGINT, lambda *_: None)
    signal.signal(signal.SIGBREAK, lambda *_: None)
    kernel.SetConsoleCtrlHandler.argtypes = [ctypes.c_void_p, wintypes.BOOL]
    kernel.SetConsoleCtrlHandler.restype = wintypes.BOOL
    if not kernel.SetConsoleCtrlHandler(None, False):
        raise ctypes.WinError(ctypes.get_last_error())
    flags = 0 if case in ("ranker-ctrlc", "ranker-break-broadcast") else subprocess.CREATE_NEW_PROCESS_GROUP
    try:
        with (output / "run.stdout").open("xb") as out, (output / "run.stderr").open("xb") as err:
            child = subprocess.Popen(argv, stdout=out, stderr=err, creationflags=flags)
            trial = store / "runs" / study / "baseline"
            marker = trial / "fixture-ready.json"
            end = time.monotonic() + 25
            while not marker.exists():
                if child.poll() is not None:
                    raise RuntimeError(f"controller exited before owned birth readiness: {child.returncode}")
                if time.monotonic() > end:
                    raise TimeoutError("owned fixture readiness")
                time.sleep(0.01)
            pids = json.loads(marker.read_text())
            birth = json.loads((trial / (phase + "-birth.json")).read_text())
            check("fixture_worker_matches_application_birth", birth["process_id"] == pids["worker"])
            check("application_pid_is_not_recovery_authority", birth["pid_reuse_safe_kill_authority"] is False)
            for pid in pids.values():
                handle = kernel.OpenProcess(0x00100000 | 0x0001 | 0x1000, False, pid)
                if not handle:
                    raise ctypes.WinError(ctypes.get_last_error())
                handles.append((pid, handle))
                check(f"owned_process_{pid}_alive_before_action", kernel.WaitForSingleObject(handle, 0) == 258)
            if case == "owner-death":
                child.kill()  # the Popen-owned controller handle, not a recovered PID
            elif case in ("ranker-ctrlc", "ranker-break-broadcast"):
                event = 0 if case == "ranker-ctrlc" else 1
                if not kernel.GenerateConsoleCtrlEvent(event, 0):
                    raise ctypes.WinError(ctypes.get_last_error())
            else:
                os.kill(child.pid, signal.CTRL_BREAK_EVENT)
            code = child.wait(timeout=30)
            check("controller_exit", code != 0 if case == "owner-death" else code == 3)
            for pid, handle in handles:
                check(f"owned_process_{pid}_exit_handle_signalled", kernel.WaitForSingleObject(handle, 10000) == 0)
                if case in ("ranker-ctrlc", "ranker-break-broadcast") and pid == pids["worker"]:
                    exit_code = wintypes.DWORD()
                    if not kernel.GetExitCodeProcess(handle, ctypes.byref(exit_code)):
                        raise ctypes.WinError(ctypes.get_last_error())
                    # Windows uses STATUS_CONTROL_C_EXIT for either console
                    # broadcast; neither may bypass controller-owned cleanup.
                    name = "worker_not_killed_by_console_ctrlc" if case == "ranker-ctrlc" else "worker_not_killed_by_console_break"
                    check(name, exit_code.value != 0xC000013A)
        _, state = cli("status", study)
        actual_bytes = sum(p.stat().st_size for p in store.rglob("*") if p.is_file())
        check("whole_store_payload_inventory_matches_independent_walk", state["disk_accounting"]["store_inventory"]["payload_bytes"] == actual_bytes)
        check("payload_inside_retained_reservation", actual_bytes <= state["reserved_bytes"])
        if case == "owner-death":
            check("abrupt_death_retains_unknown_effect", state["status"] == "blocked_unknown_effect" and bool(state["unresolved_attempts"]) and state["report"] is None)
            snapshot = (store / (study + ".json")).read_bytes()
            code, _ = cli("run", study, "--allow-trusted-local", expected=None)
            check("same_study_replay_refused_without_mutation", code == 2 and (store / (study + ".json")).read_bytes() == snapshot)
            cli("init", "different", "--benchmark-root", inputs, "--python", proxy)
            different = (store / "different.json").read_bytes()
            code, _ = cli("run", "different", "--allow-trusted-local", expected=None)
            check("root_fences_other_study", code == 2 and (store / "different.json").read_bytes() == different and not (store / "runs/different").exists())
            _, after = cli("status", study)
            check("no_guessed_reconciliation_after_process_exit", after["unresolved_attempts"] == state["unresolved_attempts"] and (store / (study + ".json")).read_bytes() == snapshot)
        else:
            report = json.loads((output / "run.stdout").read_bytes())
            check("durable_cancelled_report", state["status"] == "cancelled" and report["status"] == "cancelled" and state["report"] == report)
            check("cleanup_observation_settled", not state["unresolved_attempts"])
            receipt = json.loads((trial / (phase + "-process.json")).read_text())
            check("process_receipt_records_controller_cancellation", receipt["termination"] == "Cancelled")
            check("cleanup_receipt_retained", receipt["cleanup_error"] is None)
            check("no_later_trial_dispatch", not (store / "runs" / study / "candidate-000").exists())
            if phase == "ranker":
                check("no_evaluator_birth_after_cancellation", not (trial / "evaluator-birth.json").exists())
            cli("export", study, "--output", output / "export")
            exported = json.loads((output / "export/report.json").read_text())
            check("export_equals_authoritative_report", exported == state["report"])
            if case == "replication-break":
                check("original_study_byte_immutable", (store / "parent.json").read_bytes() == original)
                _, parent = cli("status", "parent")
                check("only_replication_cancelled", parent["cancel_requested"] is False and state["cancel_requested"] is True)
        check("check_names_unique", len(checks) == len({c["name"] for c in checks}))
        save(True)
        return 0
    finally:
        if child is not None and child.poll() is None:
            child.kill()
            child.wait(timeout=10)
        for _, handle in handles:
            if kernel.WaitForSingleObject(handle, 0) == 258:
                kernel.TerminateProcess(handle, 99)  # fixture-only retained handle
                kernel.WaitForSingleObject(handle, 10000)
            kernel.CloseHandle(handle)


if __name__ == "__main__":
    raise SystemExit(main())
