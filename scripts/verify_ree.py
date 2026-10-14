"""Qualify the real pinned REA-backed CLI on the authored fixture (no mocks)."""
import argparse
import hashlib
import json
import pathlib
import subprocess
import time


def digest(path):
    with path.open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--node", required=True)
    parser.add_argument("--rea", required=True)
    parser.add_argument("--output", required=True, help="New evidence directory")
    args = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parents[1]
    target = root / "examples/ree/search-app"
    output = pathlib.Path(args.output).resolve()
    assert not output.exists(), "qualification never overwrites a receipt"
    fixture_before = {str(p.relative_to(target)): digest(p) for p in target.rglob("*") if p.is_file()}
    binary = root / "target/debug/ghost-ree.exe"
    if not binary.exists():
        binary = root / "target/debug/ghost-ree"
    source_paths = sorted((root / "crates/ghost-ree").rglob("*.rs"))
    source_paths += [root / "Cargo.toml", root / "Cargo.lock", root / "crates/ghost-ree/Cargo.toml"]
    source_before = {str(p.relative_to(root)): digest(p) for p in source_paths}
    binary_hash = digest(binary)
    node_path = pathlib.Path(args.node).resolve()
    command = [str(binary), "--node", str(node_path), "--rea", str(pathlib.Path(args.rea).resolve()),
               "--allowed-root", str(target.parent), "--target", str(target), "--output", str(output),
               "--trusted-local", "--expected-version", "6.4.0", "--deadline-ms", "60000"]
    start = time.monotonic()
    run = subprocess.run(command, cwd=root, capture_output=True, timeout=300)
    elapsed = time.monotonic() - start
    receipt_parent = output.parent
    receipt_parent.mkdir(parents=True, exist_ok=True)
    (receipt_parent / (output.name + ".cli.stdout")).write_bytes(run.stdout)
    (receipt_parent / (output.name + ".cli.stderr")).write_bytes(run.stderr)
    assert run.returncode == 0, run.stderr.decode(errors="replace")
    report = json.loads(run.stdout)
    manifest = json.loads((output / "manifest.json").read_text())
    raw = json.loads((output / "analysis.stdout").read_text())
    graph = raw["normalized_result"]["graph"]
    assert manifest["state"] == "complete" and manifest["target_unchanged"] is True
    assert manifest["rea_version"] == "6.4.0"
    assert report == json.loads((output / "report.json").read_text())
    assert report["evidence_id"] == raw["evidence_id"]
    assert report["raw_sha256"] == digest(output / "analysis.stdout")
    assert report["node_count"] == len(graph["nodes"]) and report["edge_count"] == len(graph["edges"])
    assert report["runtime_verified"] is False
    assert report["module_paths"] == ["main.js", "search.js"]
    assert any(edge["relation"] == "imports" and edge["properties"].get("specifier") == "./search.js"
               and edge["properties"].get("resolved_path") == "search.js" for edge in graph["edges"])
    contexts = raw["normalized_result"]["semantic_graph"]["evidence_contexts"]
    unknowns = sum(item["state"] in ("unknown", "unavailable") for item in contexts)
    assert unknowns > 0 and report["unknown_evidence_contexts"] == unknowns
    assert {str(p.relative_to(target)): digest(p) for p in target.rglob("*") if p.is_file()} == fixture_before
    assert {str(p.relative_to(root)): digest(p) for p in source_paths} == source_before
    assert digest(binary) == binary_hash
    result = {"status": "passed", "command": command, "seconds": round(elapsed, 3),
              "binary_sha256": binary_hash, "node_sha256": digest(node_path), "source_sha256": source_before,
              "fixture_sha256": fixture_before, "report": report,
              "canonical_evidence_bytes": (output / "analysis.stdout").stat().st_size,
              "report_bytes": (output / "report.json").stat().st_size,
              "cleanup": manifest["cleanup"], "live_provider": True}
    evidence = receipt_parent / (output.name + ".qualification.json")
    evidence.write_text(json.dumps(result, indent=2), encoding="utf-8")
    print(json.dumps({k: v for k, v in result.items() if k not in ("command", "source_sha256", "fixture_sha256")}, indent=2))
    print("QUALIFICATION_RECEIPT", evidence)


if __name__ == "__main__":
    main()
