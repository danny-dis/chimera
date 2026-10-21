"""Source-bound smoke verification of the INITIAL pilot, not full GR-M0 acceptance."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys


def digest(path):
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--benchmark-root", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    binary, benchmark = args.binary.resolve(strict=True), args.benchmark_root.resolve(strict=True)
    args.output.mkdir(parents=True, exist_ok=False)
    output = args.output.resolve()
    results = []

    def check(name, condition, detail=None):
        results.append({"name": name, "passed": bool(condition), "detail": detail})
        if not condition:
            raise AssertionError(name)

    def invoke(name, cli_args):
        result = subprocess.run([str(binary), *map(str, cli_args)], capture_output=True, timeout=600)
        (output / (name + ".stdout.bin")).write_bytes(result.stdout)
        (output / (name + ".stderr.bin")).write_bytes(result.stderr)
        return result

    command = ["pilot", "--benchmark-root", benchmark, "--python", Path(sys.executable).resolve(),
               "--output", output / "campaign", "--allow-trusted-local"]
    receipt = {"schema_version": 1, "kind": "initial_pilot_smoke", "binary": str(binary),
               "binary_digest": digest(binary), "python": sys.executable, "checks": results,
               "full_m0_accepted": False}
    try:
        caps = invoke("capabilities", ["capabilities"])
        check("capabilities_operation", caps.returncode == 0)
        capabilities = json.loads(caps.stdout)
        check("honest_milestone_boundary", capabilities["full_m0_accepted"] is False
              and capabilities["autonomous_model_research"] is False
              and capabilities["automatic_adoption"] is False
              and capabilities["hostile_code_isolation"] is False)
        no_ack = invoke("missing-ack", command[:-1])
        check("trusted_local_ack_required", no_ack.returncode != 0 and not (output / "campaign").exists())
        run = invoke("pilot", command)
        check("actual_pilot_exited_zero", run.returncode == 0, run.stderr.decode("utf-8", "replace"))
        report_path = output / "campaign/report.json"
        report = json.loads(report_path.read_text(encoding="utf-8"))
        check("persisted_report_matches_cli", report == json.loads(run.stdout))
        check("fixture_not_adoption_evidence", report["finding"]["decision"] == "DEFER"
              and report["finding"]["adoption_eligible"] is False
              and report["evidence_kind"] == "fixture_conformance")
        check("controller_has_no_model_network_calls", report["controller_model_calls"] == 0 and report["controller_network_calls"] == 0
              and report["subprocess_network_model_activity"] == "unmeasured")
        corpus = json.loads((benchmark / "benchmark.json").read_text(encoding="utf-8"))
        expected = {q["id"] for q in corpus["queries"]}
        configurations = json.loads((benchmark / "search-space.json").read_text(encoding="utf-8"))["candidates"]
        check("candidate_count_reconciled", len(report["candidates"]) == len(configurations))
        scores = [report["baseline"], *[row["scores"] for row in report["candidates"]]]
        if report["reproduction"]["executed"]:
            scores.append(report["reproduction"]["scores"])
            check("reproduction_matches", report["reproduction"]["matches"] is True)
        check("exact_case_coverage_every_execution", all(len(s["query_results"]) == len(expected)
              and {q["query_id"] for q in s["query_results"]} == expected for s in scores))
        process_receipts = sorted((output / "campaign").glob("*/**/*-process.json"))
        check("actual_ranker_evaluator_process_count", len(process_receipts) == len(scores) * 2)
        for path in process_receipts:
            p = json.loads(path.read_text(encoding="utf-8"))
            check("process:" + str(path.relative_to(output)), p["termination"] == "Exited"
                  and p["exit_code"] == 0 and p["stdout"]["complete"] and p["stderr"]["complete"])
            for stream in ["stdout", "stderr"]:
                raw = path.with_name(path.name.replace("-process.json", "-" + stream + ".bin"))
                check("stream:" + str(raw.relative_to(output)), digest(raw) == p[stream]["retained_digest"]
                      and raw.stat().st_size == p[stream]["retained_bytes"])
        prior = digest(report_path)
        duplicate = invoke("overwrite-refused", command)
        check("output_reuse_refused", duplicate.returncode != 0 and digest(report_path) == prior)
        invalid = output / "invalid-config.json"
        invalid.write_text('{"case_sensitive":false,"case_sensitive":true}', encoding="utf-8")
        wrong = invoke("duplicate-key", ["check-candidate", "--config", invalid])
        check("duplicate_key_nonzero", wrong.returncode != 0 and b"duplicate" in wrong.stderr)
        fake = output / "nonzero-benchmark"
        shutil.copytree(benchmark, fake)
        (fake / "ranker.py").write_text('import sys\nprint("{\\\"score\\\": 1}")\nsys.exit(3)\n', encoding="utf-8")
        bad_run = invoke("nonzero-score", ["pilot", "--benchmark-root", fake, "--python", sys.executable,
                         "--output", output / "failed-campaign", "--allow-trusted-local"])
        check("perfect_stdout_nonzero_not_success", bad_run.returncode != 0
              and not (output / "failed-campaign/report.json").exists())
        failed_receipt = output / "failed-campaign/baseline/ranker-process.json"
        failure = json.loads(failed_receipt.read_text(encoding="utf-8"))
        raw = output / "failed-campaign/baseline/ranker-stdout.bin"
        check("failed_raw_evidence_retained", failure["exit_code"] == 3
              and raw.stat().st_size > 0 and b"score" in raw.read_bytes()
              and digest(raw) == failure["stdout"]["retained_digest"])
        check("failed_campaign_inspectable", (output / "failed-campaign/failure.json").is_file())
        for mutation, flag, reason in [("config", "--config", "configuration"), ("input", "--input", "workload")]:
            mutated = output / (mutation + "-mutation-benchmark")
            shutil.copytree(benchmark, mutated)
            shutil.copyfile(mutated / "ranker.py", mutated / "original_ranker.py")
            wrapper = '''import json, pathlib, runpy, sys
try:
    runpy.run_path(str(pathlib.Path(__file__).with_name("original_ranker.py")), run_name="__main__")
except SystemExit as error:
    if error.code not in (None, 0):
        raise
path = pathlib.Path(sys.argv[sys.argv.index(FLAG) + 1])
data = json.loads(path.read_text(encoding="utf-8"))
if FLAG == "--config":
    data["case_sensitive"] = not data["case_sensitive"]
else:
    data["queries"][0]["query"] = "changed workload"
path.write_text(json.dumps(data), encoding="utf-8")
'''.replace("FLAG", repr(flag))
            (mutated / "ranker.py").write_text(wrapper, encoding="utf-8")
            destination = output / (mutation + "-mutation-campaign")
            result = invoke(mutation + "-mutation", ["pilot", "--benchmark-root", mutated,
                            "--python", sys.executable, "--output", destination, "--allow-trusted-local"])
            check(mutation + "_mutation_not_admitted", result.returncode != 0
                  and not (destination / "report.json").exists())
            failure = json.loads((destination / "failure.json").read_text(encoding="utf-8"))
            check(mutation + "_mutation_reason_retained", reason in failure["error"])
        root = Path(__file__).resolve().parents[1]
        selected = [root / "Cargo.toml", root / "Cargo.lock", root / "crates/ghost-runtime/Cargo.toml", root / "crates/ghost-runtime/src/store.rs"]
        for folder in ["crates/ghost-research", "crates/ghost-research-cli", "crates/ghost-storage", "crates/ghost-process", "research/context-selection"]:
            selected.extend(p for p in (root / folder).rglob("*") if p.is_file() and p.suffix in {".rs", ".toml", ".py", ".json"})
        receipt["source_manifest"] = {str(p.relative_to(root)): digest(p) for p in sorted(set(selected))}
        receipt["source_manifest"][str(Path(__file__).resolve().relative_to(root))] = digest(Path(__file__).resolve())
        receipt["pilot_result"] = {"baseline": report["baseline"]["summary"],
                                   "candidates": [c["scores"]["summary"] for c in report["candidates"]],
                                   "selected_candidate_index": report["selected_candidate_index"],
                                   "reproduction": report["reproduction"]["executed"]}
        receipt["status"] = "passed"
    except Exception as error:
        receipt["status"] = "failed"
        receipt["error"] = str(error)
    receipt["checks_total"] = len(results)
    receipt["checks_passed"] = sum(row["passed"] for row in results)
    (output / "receipt.json").write_text(json.dumps(receipt, indent=2), encoding="utf-8")
    print(json.dumps({k: v for k, v in receipt.items() if k not in {"checks", "source_manifest"}}, indent=2))
    return 0 if receipt["status"] == "passed" else 1


if __name__ == "__main__":
    sys.exit(main())
