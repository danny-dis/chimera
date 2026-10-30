"""Run the complete Python test inventory with isolated, bounded pytest children.

Usage: python scripts/verify_python_suite.py --output NEW_EVIDENCE_DIRECTORY
The output directory must be new. Any uncertain or unreconciled stage fails.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import sys
import uuid

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "research/factory-bridge"))
from bridge_common import capture, file_pin, new_json, read_json, safe_path
from python_suite_report import child, reconcile, reconcile_junit

GROUPS = (
    "tests/python", "research/context-selection/tests", "research/proposer/tests",
    "research/benchmarks/tests", "research/qualification/tests", "research/factory-bridge/tests",
)
COUNT_KEYS = ("collected", "executed", "passed", "failed", "errors", "skipped")


def captured(command, directory, timeout, limit):
    result = capture(command, directory, timeout, limit=limit)
    for stream in ("stdout", "stderr"):
        (directory / (stream + ".log")).write_text(
            result[stream].decode("utf-8", "replace"), encoding="utf-8")
    process = read_json(directory / "process.json")
    if not process["valid"] or process["unknown_effect"]:
        raise ValueError("uncertain/limited process; inspect " + str(directory))
    return result


def source_identity(output, label, timeout):
    command = ["git", "-C", str(ROOT), "ls-files", "-z", "--cached", "--others", "--exclude-standard"]
    listing = captured(command, output / (label + "-inventory"), timeout, 24 * 1024 * 1024)
    if listing["exit_code"] != 0:
        raise ValueError("source inventory command failed")
    pins = {}
    for name in sorted(set(listing["stdout"].decode("utf-8").strip("\0").split("\0"))):
        path = ROOT / name
        if not name or path.is_relative_to(output) or any(part in {
            ".git", "__pycache__", ".pytest_cache", ".agent-work", "evidence", "target",
        } for part in Path(name).parts):
            continue
        pin = file_pin(path)
        pins[name] = {key: pin[key] for key in ("sha256", "byte_len")}
    head = captured(["git", "-C", str(ROOT), "rev-parse", "--verify", "HEAD"],
                    output / (label + "-head"), timeout, 4096)
    value = {"head": head["stdout"].decode("ascii").strip() if head["exit_code"] == 0 else None,
             "head_exit_code": head["exit_code"], "files": pins, "sha256": hashlib.sha256(
        json.dumps(pins, sort_keys=True).encode("utf-8")).hexdigest()}
    new_json(output / (label + ".json"), value)
    return value


def test_inventory():
    inventory = {}
    for group in GROUPS:
        directory = ROOT / group
        files = sorted(path.relative_to(ROOT).as_posix() for path in directory.rglob("*.py")
                       if path.name.startswith("test_") or path.name.endswith("_test.py"))
        if not directory.is_dir() or not files:
            raise ValueError("missing or zero static test inventory: " + group)
        inventory[group] = files
    return inventory


def run_group(group, index, inventory, output, timeout, limit):
    directory = output / ("group-%02d" % index)
    command = [sys.executable, str(ROOT / "scripts/verify_python_suite.py"), "--child", group,
               "--stage", str(directory)]
    result = {"root": group, "command": command, "evidence": directory.name,
              "passed": False, "exit_code": None, "counts_reconciled": False,
              "counts": dict.fromkeys(COUNT_KEYS, 0)}
    try:
        process = captured(command, directory, timeout, limit)
        result["exit_code"] = process["exit_code"]
        manifest = read_json(directory / "manifest.json")
        counts, problems = reconcile(manifest, inventory, ROOT, process["exit_code"])
        result["counts_reconciled"] = not any(problem != "pytest failed" for problem in problems)
        if not (directory / "junit.xml").is_file():
            problems.append("missing junit report")
        else:
            problems.extend(reconcile_junit(directory / "junit.xml", manifest))
        result.update(counts=counts, problems=problems, passed=not problems)
    except (ValueError, OSError, KeyError, TypeError) as error:
        result["problems"] = [str(error)]
        result["partial_evidence"] = [file_pin(directory / name) for name in
                                      ("collection.json", "events.ndjson")
                                      if (directory / name).is_file()]
        process_file = directory / "process.json"
        if process_file.is_file():
            process = read_json(process_file)
            result.update(exit_code=process["exit_code"], unknown_effect=process["unknown_effect"],
                          timed_out=process["timed_out"],
                          output_limit_exceeded=process["output_limit_exceeded"])
    return result


def run(output, timeout, limit):
    output = safe_path(output.absolute())
    if output == ROOT or any(output.is_relative_to(ROOT / group) for group in GROUPS):
        raise ValueError("evidence must be outside test roots")
    output.mkdir(parents=True, exist_ok=False)
    scratch = output / "scratch" / uuid.uuid4().hex
    scratch.mkdir(parents=True)
    for key in ("TEMP", "TMP", "TMPDIR"):
        os.environ[key] = str(scratch)
    report = {"passed": False, "groups": [], "counts": dict.fromkeys(COUNT_KEYS, 0),
              "source_before": None, "source_after": None, "problems": [],
              "counts_scope": "reconciled-groups-only", "incomplete_groups": list(GROUPS),
              "command": [sys.executable, *sys.argv], "cwd": str(ROOT)}
    try:
        report["source_before"] = source_identity(output, "source-before", timeout)
        inventory = test_inventory()
        new_json(output / "test-inventory.json", inventory)
        for index, group in enumerate(GROUPS):
            report["groups"].append(run_group(group, index, inventory[group], output, timeout, limit))
        for group in report["groups"]:
            if group["counts_reconciled"]:
                report["incomplete_groups"].remove(group["root"])
                for key in COUNT_KEYS:
                    report["counts"][key] += group["counts"][key]
        report["passed"] = all(group["passed"] for group in report["groups"])
    except (ValueError, OSError, KeyError, TypeError) as error:
        report["problems"].append(str(error))
    finally:
        try:
            report["source_after"] = source_identity(output, "source-after", timeout)
        except (ValueError, OSError) as error:
            report["problems"].append(str(error))
        if report["source_before"] != report["source_after"]:
            report["problems"].append("source drift during suite")
        report["passed"] = report["passed"] and not report["problems"]
        new_json(output / "result.json", report)
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--timeout", type=float, default=900)
    parser.add_argument("--log-limit", type=int, default=1024 * 1024)
    parser.add_argument("--child", choices=GROUPS, help=argparse.SUPPRESS)
    parser.add_argument("--stage", type=Path, help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.child:
        if args.stage is None or args.output is not None:
            parser.error("child requires an evidence stage")
        return child(ROOT, args.child, args.stage)
    if args.output is None or args.stage is not None:
        parser.error("--output NEW_EVIDENCE_DIRECTORY is required")
    try:
        report = run(args.output, args.timeout, args.log_limit)
    except (ValueError, OSError) as error:
        print(str(error), file=sys.stderr)
        return 2
    print(json.dumps({"passed": report["passed"], "counts": report["counts"],
                      "counts_scope": report["counts_scope"], "incomplete_groups": report["incomplete_groups"],
                      "result": str(args.output / "result.json")}))
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
