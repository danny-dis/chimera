"""Fail-closed shared support for local REE expansion qualification.

These guards bind local execution receipts, not signed supply-chain attestations.
They do not convert synthetic unit-test artifacts into live-provider evidence.
"""
import json
from pathlib import Path
import subprocess
from verify_ree import digest


def qualification_output(root, output):
    """Validate before writes; scratch receipts cannot overlap authored fixtures."""
    root = Path(root).resolve()
    output = Path(output).resolve()
    allowed = (root / '.agent-work/ree').resolve()
    if output == allowed or not output.is_relative_to(allowed):
        raise RuntimeError('qualification output must be below .agent-work/ree')
    if output.exists() or not output.parent.is_dir():
        raise RuntimeError('qualification requires a new output and existing parent')
    return output


def capture_run(command, stdout_path, stderr_path, *, cwd, timeout, env=None):
    """Persist real captured bytes on success, nonzero exit, and timeout."""
    stdout_path, stderr_path = Path(stdout_path), Path(stderr_path)
    try:
        result = subprocess.run(command, cwd=cwd, capture_output=True, timeout=timeout, env=env)
    except subprocess.TimeoutExpired as error:
        stdout_path.write_bytes(error.stdout or b'')
        stderr_path.write_bytes(error.stderr or b'')
        stdout_path.with_suffix('.timeout.json').write_text(json.dumps({
            'status': 'timed_out', 'timeout_seconds': timeout,
            'stdout_sha256': digest(stdout_path), 'stderr_sha256': digest(stderr_path),
        }, indent=2))
        raise
    stdout_path.write_bytes(result.stdout)
    stderr_path.write_bytes(result.stderr)
    return result


def require_server_binary(root, binary, receipt_path, receipt):
    """Additional server binding, after require_build_provenance checks CLI/source."""
    root, binary, receipt_path = Path(root).resolve(), Path(binary).resolve(), Path(receipt_path)
    try:
        if receipt['server_binary_sha256'] != digest(binary):
            raise RuntimeError('build receipt server digest does not match')
        artifact = receipt['server_artifact']
        if (artifact['reason'] != 'compiler-artifact' or artifact['target']['name'] != 'ghost-server'
                or not Path(artifact['target']['src_path']).samefile(root / 'crates/ghost-server/src/main.rs')
                or not Path(artifact['executable']).samefile(binary)):
            raise RuntimeError('build receipt server artifact does not match')
        log = receipt_path.with_suffix('.cargo.stdout')
        if digest(log) != receipt['cargo_stdout_sha256']:
            raise RuntimeError('build receipt Cargo log digest does not match')
        messages = [json.loads(line) for line in log.read_text().splitlines() if line.strip()]
        if artifact not in messages or not any(m.get('reason') == 'build-finished' and m.get('success') is True for m in messages):
            raise RuntimeError('build receipt has no successful server Cargo artifact')
    except (OSError, ValueError, KeyError, TypeError) as error:
        raise RuntimeError('invalid server build receipt: ' + str(error)) from error
