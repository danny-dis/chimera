"""Live GR-M0 lifecycle conformance, never a scientific-improvement claim."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time


def digest(raw):
    return "sha256:" + hashlib.sha256(raw).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--benchmark-root", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    benchmark = args.benchmark_root.resolve(strict=True)
    root = args.output.resolve()
    root.mkdir(parents=True, exist_ok=False)
    checks = []
    commands = []
    identity = digest(binary.read_bytes())

    def save():
        value = {"status": "passed" if checks and all(c["passed"] for c in checks) else "failed", "scope": "lifecycle fixture conformance only", "binary": str(binary), "binary_sha256": identity, "checks": checks, "check_count": len(checks), "commands": commands, "scientific_discovery_claimed": False}
        (root / "receipt.json").write_text(json.dumps(value, indent=2), encoding="utf-8")

    def check(name, valid):
        checks.append({"name": name, "passed": bool(valid)})
        save()
        if not valid:
            raise AssertionError(name)

    def cli(*parts, env=None, expected=0):
        number = len(commands)
        stdout = root / f"command-{number:03}.stdout"
        stderr = root / f"command-{number:03}.stderr"
        command = [str(binary), *map(str, parts)]
        start = time.monotonic()
        with stdout.open("wb") as out, stderr.open("wb") as err:
            process = subprocess.Popen(command, stdout=out, stderr=err, env=env)
            try:
                code = process.wait(timeout=120)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=10)
                code = -999
        commands.append({"argv": command, "exit_code": code, "elapsed_seconds": time.monotonic() - start, "stdout": stdout.name, "stderr": stderr.name})
        save()
        if expected is not None and code != expected:
            raise AssertionError(f"expected {expected}, got {code}: {command}; {stderr.read_text(errors='replace')}")
        raw = stdout.read_bytes()
        return code, json.loads(raw) if raw.strip() else None

    store = root / "store"
    inputs = root / "original-inputs"
    shutil.copytree(benchmark, inputs)
    _, created = cli("init", "--store", store, "--study-id", "fixture", "--benchmark-root", inputs, "--python", sys.executable)
    check("init_no_trial_dispatch", created["status"] == "created" and created["attempts"] == 0)
    snapshot = (store / "fixture.json").read_bytes()
    cli("run", "--store", store, "--study-id", "fixture", expected=2)
    check("acknowledgement_rejection_preserves_snapshot", snapshot == (store / "fixture.json").read_bytes())
    plan_path = root / "plan.json"
    plan_path.write_text(json.dumps(created["snapshot"]["plan"]), encoding="utf-8")
    before = sorted(str(p.relative_to(store)) for p in store.rglob("*"))
    cli("check", "--manifest", plan_path)
    check("check_read_only", before == sorted(str(p.relative_to(store)) for p in store.rglob("*")) and snapshot == (store / "fixture.json").read_bytes())
    inputs.rename(root / "original-inputs-moved")
    _, report = cli("run", "--store", store, "--study-id", "fixture", "--allow-trusted-local")
    check("retained_bundle_survives_original_move", report["status"] == "completed" and report["reproduction"]["matches"])
    check("fixture_has_no_adoption_authority", report["finding"]["adoption_eligible"] is False)
    check("trial_manifest_complete", len(report["trials"]) == len(report["candidates"]) + 2 and all(t["artifacts"] for t in report["trials"]))
    frozen = (store / "fixture.json").read_bytes()
    code, _ = cli("run", "--store", store, "--study-id", "fixture", "--allow-trusted-local", expected=None)
    check("terminal_not_replayed", code != 0 and frozen == (store / "fixture.json").read_bytes())
    cli("export", "--store", store, "--study-id", "fixture", "--output", root / "export")
    check("bounded_sanitized_export", (root / "export/report.json").is_file() and (root / "export/report.md").is_file() and not (root / "export/artifacts").exists())
    _, replication = cli("reproduce", "--store", store, "--study-id", "fixture", "--replication-id", "manual-replication", "--allow-trusted-local")
    check("manual_replication_is_linked_and_original_immutable", replication["parent_study"] == "fixture" and frozen == (store / "fixture.json").read_bytes())

    # Construct independent KNOWN-WRONG / KNOWN-GOOD conformance controls.
    controls = root / "controls"
    for role in ("exploration", "selection", "confirmation"):
        directory = controls / role
        directory.mkdir(parents=True)
        for name in ("ranker.py", "evaluator.py", "protocol.py"):
            shutil.copyfile(benchmark / name, directory / name)
        text = f"{role} keystone: retain this entire independent obligation.\n"
        positive = {"id": f"{role}-source", "path": f"{role}.txt", "text": text, "digest": digest(text.encode())}
        data = {"schema_version": 1, "context_byte_budget": 512, "sources": [positive], "queries": [{"id": f"{role}-positive", "family": f"{role}-positive-family", "cohort": "positive", "query": "keystone", "obligations": [{"source_id": positive["id"], "start_byte": 0, "end_byte": len(text.encode())}]}, {"id": f"{role}-negative", "family": f"{role}-negative-family", "cohort": "negative", "query": "unmatchedvoid", "obligations": []}]}
        (directory / "benchmark.json").write_text(json.dumps(data), encoding="utf-8")
        config = {"case_sensitive": False, "path_weight": 0, "body_weight": 1, "min_match_score": 1000000, "chunk_bytes": 512, "overlap_bytes": 0}
        (directory / "baseline.json").write_text(json.dumps(config), encoding="utf-8")
        config["min_match_score"] = 1
        (directory / "search-space.json").write_text(json.dumps({"candidates": [config]}), encoding="utf-8")
    options = ("--benchmark-root", controls / "selection", "--exploration-root", controls / "exploration", "--confirmation-root", controls / "confirmation", "--python", sys.executable)
    cli("init", "--store", store, "--study-id", "paired-control", *options)
    _, paired = cli("run", "--store", store, "--study-id", "paired-control", "--allow-trusted-local")
    check("paired_frozen_confirmation_really_executed", paired["confirmation"] and paired["reproduction"]["matches"] and len(paired["trials"]) == 5)
    check("known_good_control_is_not_a_discovery", paired["finding"]["decision"] == "adopt" and paired["finding"]["adoption_eligible"] is False)
    cli("init", "--store", store, "--study-id", "relabel-attempt", *options)
    code, refused = cli("run", "--store", store, "--study-id", "relabel-attempt", "--allow-trusted-local", expected=None)
    check("registry_blocks_new_campaign_label", code != 0 and refused["finding"]["adoption_eligible"] is False)

    for fault in ("after_begin", "after_reservation", "after_launch_intent", "after_output", "after_receipt", "before_finding", "after_finding"):
        # Each unresolved crash must fence its entire store, including other IDs.
        # Independent cases need independent stores, not a recovery bypass.
        store = root / "fault-stores" / fault
        study = "fault-" + fault.replace("_", "-")
        cli("init", "--store", store, "--study-id", study, "--benchmark-root", benchmark, "--python", sys.executable)
        env = dict(os.environ, GHOST_RESEARCH_TEST_FAILPOINT=fault)
        cli("run", "--store", store, "--study-id", study, "--allow-trusted-local", env=env, expected=86)
        _, state = cli("status", "--store", store, "--study-id", study)
        before = (store / f"{study}.json").read_bytes()
        code, _ = cli("run", "--store", store, "--study-id", study, "--allow-trusted-local", expected=None)
        check(f"crash_{fault}_never_auto_replays", code != 0 and before == (store / f"{study}.json").read_bytes())
        check(f"crash_{fault}_cannot_forge_adoption", state["report"] is None or not state["report"]["finding"]["adoption_eligible"])
        cli("init", "--store", store, "--study-id", "different-study", "--benchmark-root", benchmark, "--python", sys.executable)
        other_before = (store / "different-study.json").read_bytes()
        code, _ = cli("run", "--store", store, "--study-id", "different-study", "--allow-trusted-local",
                      env=dict(os.environ, GHOST_RESEARCH_TEST_FAILPOINT="after_begin"), expected=None)
        if fault == "after_finding":
            check("completed_root_allows_fresh_study", code == 86 and other_before != (store / "different-study.json").read_bytes())
        else:
            check(f"crash_{fault}_fences_other_study", code == 2 and other_before == (store / "different-study.json").read_bytes()
                  and not (store / "runs/different-study").exists())
        check(f"crash_{fault}_preserves_parent", before == (store / f"{study}.json").read_bytes())
    check("binary_unchanged", digest(binary.read_bytes()) == identity)
    check("check_names_unique", len({c["name"] for c in checks}) == len(checks))
    print(json.dumps({"passed": len(checks), "receipt": str(root / "receipt.json"), "scope": "fixture conformance only"}))


if __name__ == "__main__":
    main()
