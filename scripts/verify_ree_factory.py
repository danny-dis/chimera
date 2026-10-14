"""Qualify Factory's real REA-backed investigation and restart read-back (not mocks)."""
import argparse
import hashlib
import json
import pathlib
import subprocess
import sys
import time
from verify_ree import digest


def tree(root):
    return {str(p.relative_to(root)): {"kind": "directory"} if p.is_dir()
            else {"kind": "file", "sha256": digest(p)} for p in sorted(root.rglob("*"))}


def require_build_provenance(root, binary, receipt_path):
    """Validate a local Cargo build record, not a signed attestation."""
    if receipt_path is None:
        raise RuntimeError("build receipt is required")
    root = pathlib.Path(root).resolve()
    binary = pathlib.Path(binary).resolve()
    receipt_path = pathlib.Path(receipt_path).resolve()
    try:
        receipt_bytes = receipt_path.read_bytes()
        receipt = json.loads(receipt_bytes)
        if not isinstance(receipt, dict) or receipt.get("schema") != "ghost-ree-build-v1":
            raise RuntimeError("invalid build receipt schema")
        if not pathlib.Path(receipt["root"]).samefile(root):
            raise RuntimeError("build receipt root does not match")
        expected_command = ["cargo", "build", "--workspace", "--bins", "--locked", "--offline",
                            "--message-format=json"]
        if receipt.get("command") != expected_command or type(receipt.get("returncode")) is not int or receipt["returncode"] != 0:
            raise RuntimeError("build receipt must record a successful locked offline Cargo build")

        # Enumerate current inputs independently; validating only listed entries
        # would let an incomplete or stale receipt qualify newly added sources.
        source_paths = set((root / "crates").rglob("*.rs"))
        source_paths.update((root / "crates").rglob("Cargo.toml"))
        source_paths.update([root / "Cargo.toml", root / "Cargo.lock"])
        source_paths.update(p for p in [root / ".cargo/config", root / ".cargo/config.toml"] if p.exists())
        expected_inventory = {p.relative_to(root).as_posix(): digest(p) for p in sorted(source_paths)}
        if receipt.get("source_sha256") != expected_inventory:
            raise RuntimeError("build receipt source inventory does not match current sources")
        if receipt.get("binary_sha256") != digest(binary):
            raise RuntimeError("build receipt binary digest does not match")
        artifact = receipt["cli_artifact"]
        if (artifact["reason"] != "compiler-artifact" or artifact["target"]["name"] != "ghost-cli"
                or not pathlib.Path(artifact["target"]["src_path"]).samefile(root / "crates/ghost-cli/src/main.rs")
                or not pathlib.Path(artifact["executable"]).samefile(binary)):
            raise RuntimeError("build receipt Cargo CLI artifact does not match")
    except (OSError, ValueError, KeyError, TypeError) as error:
        raise RuntimeError("invalid build receipt: " + str(error)) from error
    return {"path": str(receipt_path), "sha256": hashlib.sha256(receipt_bytes).hexdigest()}


def main():
    if sys.flags.optimize:
        raise RuntimeError("optimized Python execution is unsupported")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--node", required=True)
    parser.add_argument("--rea", required=True)
    parser.add_argument("--factory-root", required=True, help="New isolated Factory record directory")
    parser.add_argument("--build-receipt", help="Required local verified-Cargo build receipt")
    parser.add_argument("--deadline-ms", type=int, default=60000, help="Explicit per-process budget; no automatic retry/fallback")
    args = parser.parse_args()
    if not 1 <= args.deadline_ms <= 300000:
        parser.error("deadline must be in 1..300000 ms")
    root = pathlib.Path(__file__).resolve().parents[1]
    target = (root / "examples/ree/search-app").resolve()
    records = pathlib.Path(args.factory_root).resolve()
    if records.is_relative_to(target) or target.is_relative_to(records):
        raise RuntimeError("records cannot overlap the qualification target")
    if records.exists():
        raise RuntimeError("qualification never overwrites a Factory receipt")
    if not records.parent.is_dir():
        raise RuntimeError("record parent must exist")
    binary = root / "target/debug/ghost-cli.exe"
    if not binary.exists():
        binary = root / "target/debug/ghost-cli"
    build_receipt = require_build_provenance(root, binary, args.build_receipt)
    records.mkdir()
    source_paths = []
    for crate in ["ghost-ree", "ghost-core", "ghost-cli"]:
        source_paths += list((root / "crates" / crate).rglob("*.rs"))
        source_paths += [root / "crates" / crate / "Cargo.toml"]
    source_paths += [root / "Cargo.toml", root / "Cargo.lock", pathlib.Path(__file__).resolve()]
    source_before = {str(p.relative_to(root)): digest(p) for p in sorted(source_paths)}
    fixture_before = tree(target)
    binary_hash = digest(binary)
    node = pathlib.Path(args.node).resolve()
    command = [str(binary), "ree", "inspect", "--repo", str(records), "--node", str(node),
               "--rea", str(pathlib.Path(args.rea).resolve()), "--allowed-root", str(target.parent),
               "--target", str(target), "--trusted-local", "--expected-version", "6.4.0",
               "--deadline-ms", str(args.deadline_ms)]
    start = time.monotonic()
    run = subprocess.run(command, cwd=root, capture_output=True, timeout=4 * args.deadline_ms / 1000 + 30)
    elapsed = time.monotonic() - start
    (records / "cli.stdout").write_bytes(run.stdout)
    (records / "cli.stderr").write_bytes(run.stderr)
    assert run.returncode == 0, run.stderr.decode(errors="replace")
    receipt = json.loads(run.stdout)
    assert receipt["state"] == "complete" and receipt["runtime_verified"] is False
    assert receipt["error"] is None
    output = pathlib.Path(receipt["evidence_dir"])
    assert output.parent.samefile(records / ".ghost/runs")
    manifest = json.loads((output / "manifest.json").read_text(encoding="utf-8"))
    raw = json.loads((output / "analysis.stdout").read_text(encoding="utf-8"))
    report = receipt["report"]
    assert report == json.loads((output / "report.json").read_text(encoding="utf-8"))
    assert manifest["state"] == "complete" and manifest["target_unchanged"] is True
    assert manifest["rea_version"] == "6.4.0"
    assert report["evidence_id"] == receipt["evidence_id"] == raw["evidence_id"]
    assert report["raw_sha256"] == manifest["raw_sha256"] == digest(output / "analysis.stdout")
    names = [a["name"] for a in receipt["artifacts"]]
    assert len(names) == len(set(names))
    assert {"manifest.json", "report.json", "analysis.stdout"}.issubset(names)
    for item in receipt["artifacts"]:
        path = output / item["name"]
        assert item["sha256"] == digest(path) and item["bytes"] == path.stat().st_size
    log = pathlib.Path(receipt["run_log"])
    events = [json.loads(line) for line in log.read_text(encoding="utf-8").splitlines()]
    assert [e["kind"] for e in events] == ["run_created", "investigation_started", "investigation_finished"]
    assert events[0]["job_id"] == receipt["investigation_id"]
    assert events[-1]["state"] == "complete" and events[-1]["artifacts"] == receipt["artifacts"]
    graph = raw["normalized_result"]["graph"]
    assert report["module_count"] == 2 and report["module_paths"] == ["main.js", "search.js"]
    assert report["node_count"] == len(graph["nodes"]) and report["edge_count"] == len(graph["edges"])
    assert report["runtime_verified"] is False
    assert any(e["relation"] == "imports" and e["properties"].get("specifier") == "./search.js"
               and e["properties"].get("resolved_path") == "search.js" for e in graph["edges"])
    contexts = raw["normalized_result"]["semantic_graph"]["evidence_contexts"]
    unknowns = sum(x["state"] in ("unknown", "unavailable") for x in contexts)
    assert unknowns > 0 and report["unknown_evidence_contexts"] == unknowns
    verify_command = [str(binary), "ree", "verify", receipt["investigation_id"], "--repo", str(records)]
    restart = subprocess.run(verify_command, cwd=root, capture_output=True, timeout=60)
    (records / "verify.stdout").write_bytes(restart.stdout)
    (records / "verify.stderr").write_bytes(restart.stderr)
    assert restart.returncode == 0, restart.stderr.decode(errors="replace")
    assert json.loads(restart.stdout) == receipt
    assert tree(target) == fixture_before
    assert {str(p.relative_to(root)): digest(p) for p in sorted(source_paths)} == source_before
    assert digest(binary) == binary_hash
    result = {"status": "passed", "live_provider": True, "seconds": round(elapsed, 3),
              "command": command, "verify_command": verify_command, "binary_sha256": binary_hash,
              "build_receipt": build_receipt,
              "node_sha256": digest(node), "source_sha256": source_before, "fixture_inventory": fixture_before,
              "receipt": receipt, "canonical_evidence_bytes": (output / "analysis.stdout").stat().st_size,
              "report_bytes": (output / "report.json").stat().st_size, "cleanup": manifest["cleanup"]}
    qualification = records / "qualification.json"
    qualification.write_text(json.dumps(result, indent=2), encoding="utf-8")
    print(json.dumps({k: v for k, v in result.items() if k not in
                      ("command", "verify_command", "source_sha256", "fixture_inventory")}, indent=2))
    print("QUALIFICATION_RECEIPT", qualification)


if __name__ == "__main__":
    main()
