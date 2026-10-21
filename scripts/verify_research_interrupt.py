#!/usr/bin/env python3
"""Deliver one Ctrl+Break to a fixture-owned Ghost Research run on Windows."""

import argparse
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", required=True)
    parser.add_argument("--store", required=True)
    parser.add_argument("--study-id", required=True)
    parser.add_argument("--phase", choices=("ranker", "evaluator"), required=True)
    parser.add_argument("--stdout", required=True)
    parser.add_argument("--stderr", required=True)
    parser.add_argument("--deadline-seconds", type=float, default=20.0)
    return parser.parse_args()


def status(binary: str, store: str, study_id: str) -> dict:
    completed = subprocess.run(
        [binary, "status", "--store", store, "--study-id", study_id],
        check=False,
        capture_output=True,
        text=True,
        timeout=5,
    )
    if completed.returncode != 0:
        raise RuntimeError(
            "status command failed: "
            f"exit={completed.returncode} stderr={completed.stderr.strip()}"
        )
    return json.loads(completed.stdout)


def terminate_fixture(child: subprocess.Popen[bytes]) -> None:
    if child.poll() is None:
        child.kill()
        child.wait(timeout=5)


def main() -> int:
    args = parse_args()
    if os.name != "nt":
        raise RuntimeError("the Ctrl+Break broker is Windows-only")

    root = Path(args.store)
    trial = root / "runs" / args.study_id / "baseline"
    ready = trial / f"{args.phase}-admission-ready"
    release = trial / f"{args.phase}-admission-release"
    started = time.monotonic()
    deadline = started + args.deadline_seconds
    environment = os.environ.copy()
    environment["GHOST_RESEARCH_TEST_PAUSE_BEFORE_SPAWN"] = args.phase

    with open(args.stdout, "wb") as stdout, open(args.stderr, "wb") as stderr:
        child = subprocess.Popen(
            [
                args.binary,
                "run",
                "--store",
                args.store,
                "--study-id",
                args.study_id,
                "--allow-trusted-local",
            ],
            env=environment,
            stdout=stdout,
            stderr=stderr,
            creationflags=subprocess.CREATE_NEW_PROCESS_GROUP,
        )
        try:
            while not ready.is_file():
                if child.poll() is not None:
                    raise RuntimeError(
                        f"run exited before {args.phase} admission barrier: {child.returncode}"
                    )
                if time.monotonic() >= deadline:
                    raise TimeoutError(f"{args.phase} admission barrier timed out")
                time.sleep(0.01)

            # This broker owns a dedicated console. The target is in its own process
            # group within that console, so this cannot broadcast to the test runner's
            # or user's console.
            os.kill(child.pid, signal.CTRL_BREAK_EVENT)

            while True:
                observed = status(args.binary, args.store, args.study_id)
                if observed.get("cancel_requested") is True:
                    break
                if child.poll() is not None:
                    raise RuntimeError(
                        "run exited before durable cancellation was observable: "
                        f"{child.returncode}"
                    )
                if time.monotonic() >= deadline:
                    raise TimeoutError("Ctrl+Break did not persist cancellation")
                time.sleep(0.01)

            release.write_bytes(b"release")
            remaining = max(0.1, deadline - time.monotonic())
            exit_code = child.wait(timeout=remaining)
            if exit_code != 3:
                raise RuntimeError(
                    f"Ctrl+Break run exited {exit_code}, expected 3; stderr={Path(args.stderr).read_text(errors='replace')}"
                )
        except BaseException:
            terminate_fixture(child)
            raise

    target_birth = trial / f"{args.phase}-birth.json"
    if target_birth.exists():
        raise RuntimeError(f"{args.phase} process crossed durable cancellation")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:
        print(f"verify_research_interrupt: {error}", file=sys.stderr)
        raise SystemExit(1)
