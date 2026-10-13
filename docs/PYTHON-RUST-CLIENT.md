# Optional Python → Rust authority client

`python.rust_client` is a standard-library HTTP client for Rust job submission, polling and cancellation. It is **not a Python scheduler or BUILD implementation**. Existing Python operational modes still report unsupported execution honestly.

## Configuration and use

A running, explicitly enabled trusted-local Rust server and a real custom-protocol worker are prerequisites. The worker must implement the factory's request/result protocol; an arbitrary command-line coding agent is not a drop-in protocol worker. Server-side scheduler/lifecycle acceptance remains unfinished; localhost HTTP fixtures are not proof of a working Rust server.

Set these configuration variables for your actual disposable target, specification and worker:
- `GHOST_TARGET_REPO`, `GHOST_SPEC_PATH`, `GHOST_TEST_COMMAND`.
- `GHOST_WORKER_PROGRAM`, `GHOST_WORKER_ARGS_JSON` (a JSON array of literal arguments), `GHOST_CUSTOM_RUNTIME` (a `custom:` runtime label, not `noop`).
- `GHOST_API_URL` (defaults below to loopback), and optionally `GHOST_API_TOKEN`. Keep credentials out of command arguments and logs.

```python
import json
import os
from python.rust_client import RustClient, TrustedLocalJob, ClientError

client = RustClient(
    os.environ.get("GHOST_API_URL", "http://127.0.0.1:3000"),
    token=os.environ.get("GHOST_API_TOKEN"),
    allow_trusted_local=True,
    request_timeout=10,
    total_timeout=600,
    poll_interval=0.25,
)
job = TrustedLocalJob(
    repo=os.environ["GHOST_TARGET_REPO"],
    spec_path=os.environ["GHOST_SPEC_PATH"],
    test_command=os.environ["GHOST_TEST_COMMAND"],
    runtime=os.environ["GHOST_CUSTOM_RUNTIME"],
    worker_program=os.environ["GHOST_WORKER_PROGRAM"],
    worker_args=tuple(json.loads(os.environ["GHOST_WORKER_ARGS_JSON"])),
    worker_timeout_secs=300,
    allow_trusted_local=True,
)
try:
    receipt = client.run(job)
except ClientError as error:
    # Includes failed/cancelled jobs, protocol errors and unknown timeout outcomes.
    raise SystemExit(str(error)) from None
print(receipt.id, receipt.status)
```

For a separately managed job, use `client.submit(job)`, `client.get(job_id)`, `client.wait(job_id)` or `client.cancel(job_id)`. `run()` shares one total budget across submission and polling; individual public calls each receive their own total budget. Failed or cancelled jobs raise explicit exceptions during `wait`/`run`; only a validated succeeded/pass terminal receipt returns successfully. `cancel()` requires a confirmed cancelled receipt, not merely HTTP 200.

## Boundaries

- Trusted-local execution requires explicit opt-in on both the client and job. It is not a filesystem, credential, network or adversarial-code sandbox.
- Bearer credentials require HTTPS except for loopback origins. Plaintext `localhost` is pinned to `127.0.0.1`; environment proxy settings are not used. The native HTTP server needs trusted TLS termination for remote credential transport.
- No redirect following or automatic POST retry. A submission timeout has an **unknown outcome**: the server may have accepted it. Do not blindly resubmit.
- Request/total budgets include bounded local processing, transport and polling. Successful receipts are capped at 64 KiB (or a smaller configured response limit), accept only the documented two-level object schema, and cap decoded string values at 4096 Unicode code points (object keys at 128). Equivalent raw UTF-8 and JSON escapes have the same inclusive decoded limit. Lexical scanning also has a separate bounded source-character limit. Unknown fields, arrays and numeric receipt values are rejected before generic decoding. Only bounded individual string tokens enter the C JSON decoder; Python scanning checks deadlines. Increasing `max_response_bytes` does not waive these schema limits. Deadline checks consistently use the high-resolution monotonic `time.perf_counter` clock. Clock precision is not an OS real-time scheduling guarantee; individual bounded C decoder calls and OS scheduling can still overrun a tiny budget.
- Job strings are plain strings of at most 4096 characters each; at most 128 literal arguments and 65536 aggregate characters are accepted. Validation uses a bounded argument snapshot and precedes incremental, deadline-checked serialization. These are explicit client limits, not truncation/normalization.
- Errors discard hostile HTTP bodies and exception chains; raw tokens and server errors are not reflected.
- Each client permits one active request worker, even if a resolver is still finishing after the caller times out. A caller deadline does not forcibly terminate an OS resolver.
- IDs must be canonical lowercase UUIDs; response IDs/types/status/evidence field types and success semantics are validated. Evidence references are opaque remote paths: do not execute them or treat them as independently downloaded/verified artifacts.

## Local verification

The parent exercised the actual Python-lane code and separate quality boundary tests: **70 passed, zero failures/errors/skips**, in **3.016 seconds**, after reproducing and correcting independent review findings, the escaped-string boundary regression and deadline-clock consistency. This includes real localhost HTTP fixtures for successful/failed/cancelled receipts, malformed or mismatched replies, authentication, hostile response bodies, size limits and deadlines. It is **not** a live Rust-server or live-model acceptance receipt.
