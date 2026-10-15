"""Build the local Rust binaries and bind a Cargo artifact receipt to their source inventory."""
import argparse
import datetime
import json
import os
import pathlib
import subprocess
from verify_ree import digest

COMMAND = ["cargo", "build", "--workspace", "--bins", "--locked", "--offline", "--message-format=json"]


def source_inventory(root):
    paths = set((root / "crates").rglob("*.rs"))
    paths.update((root / "crates").rglob("Cargo.toml"))
    paths.update([root / "Cargo.toml", root / "Cargo.lock"])
    for name in [".cargo/config", ".cargo/config.toml"]:
        path = root / name
        if path.is_file():
            paths.add(path)
    return {p.relative_to(root).as_posix(): digest(p) for p in sorted(paths)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", required=True, help="New receipt file below the ignored REE work directory")
    args = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parents[1]
    receipt = pathlib.Path(args.receipt).resolve()
    allowed = (root / ".agent-work/ree").resolve()
    if not receipt.is_relative_to(allowed) or not receipt.parent.is_dir():
        raise RuntimeError("build receipt must be below existing .agent-work/ree")
    if receipt.exists():
        raise RuntimeError("build receipt already exists")
    stdout_path = receipt.with_suffix(".cargo.stdout")
    stderr_path = receipt.with_suffix(".cargo.stderr")
    if stdout_path.exists() or stderr_path.exists():
        raise RuntimeError("build logs already exist")
    before = source_inventory(root)
    env = os.environ.copy()
    env["CARGO_BUILD_JOBS"] = "1"
    build = subprocess.run(COMMAND, cwd=root, env=env, capture_output=True, timeout=1800)
    stdout_path.write_bytes(build.stdout)
    stderr_path.write_bytes(build.stderr)
    if build.returncode != 0:
        raise RuntimeError(f"Cargo build failed ({build.returncode}); see {stderr_path}")
    if source_inventory(root) != before:
        raise RuntimeError("workspace sources changed during build")
    messages = [json.loads(line) for line in build.stdout.decode("utf-8").splitlines() if line.strip()]
    artifacts = [m for m in messages if m.get("reason") == "compiler-artifact"
                 and m.get("target", {}).get("name") == "ghost-cli" and m.get("executable")]
    if len(artifacts) != 1:
        raise RuntimeError("Cargo did not report exactly one ghost-cli binary")
    artifact = artifacts[0]
    source = pathlib.Path(artifact["target"]["src_path"])
    if not source.samefile(root / "crates/ghost-cli/src/main.rs"):
        raise RuntimeError("Cargo CLI source belongs to another workspace")
    binary = pathlib.Path(artifact["executable"])
    expected = root / "target/debug/ghost-cli.exe"
    if os.name != "nt":
        expected = root / "target/debug/ghost-cli"
    if not binary.samefile(expected):
        raise RuntimeError("Cargo emitted the CLI outside the expected local target directory")
    if not any(m.get("reason") == "build-finished" and m.get("success") is True for m in messages):
        raise RuntimeError("Cargo has no successful build-finished event")
    server_artifacts = [m for m in messages if m.get("reason") == "compiler-artifact"
                        and m.get("target", {}).get("name") == "ghost-server" and m.get("executable")]
    if len(server_artifacts) != 1:
        raise RuntimeError("Cargo did not report exactly one ghost-server binary")
    server_artifact = server_artifacts[0]
    server_binary = pathlib.Path(server_artifact["executable"])
    server_expected = root / ("target/debug/ghost-server.exe" if os.name == "nt" else "target/debug/ghost-server")
    if (not server_binary.samefile(server_expected)
            or not pathlib.Path(server_artifact["target"]["src_path"]).samefile(root / "crates/ghost-server/src/main.rs")):
        raise RuntimeError("Cargo server artifact belongs to another workspace")
    result = {"schema": "ghost-ree-build-v1", "root": str(root), "command": COMMAND,
              "returncode": build.returncode, "source_sha256": before,
              "server_artifact": server_artifact, "server_binary_sha256": digest(server_binary),
              "binary_sha256": digest(binary), "cli_artifact": artifact,
              "cargo_stdout_sha256": digest(stdout_path), "cargo_stderr_sha256": digest(stderr_path),
              "timestamp_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
              "attestation": "local-controlled-Cargo-build-not-signed-supply-chain-attestation"}
    with receipt.open("x", encoding="utf-8") as handle:
        json.dump(result, handle, indent=2)
    print(json.dumps({"receipt": str(receipt), "binary_sha256": result["binary_sha256"],
                      "source_files": len(before), "cargo_returncode": build.returncode}, indent=2))


if __name__ == "__main__":
    main()
