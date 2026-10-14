# T10d1 Custom-Worker Conformance Probe (Operator Guide)

## Purpose

`ghost-cli workers probe` is a fixture/conformance tool only. It launches one
custom worker program under a controlled, retained workspace and verifies the
worker speaks the trusted local custom NDJSON protocol. It is **not** adversarial
execution-history attestation, live-model qualification, product authenticity,
OS/network sandbox enforcement, version/config binding, expiry/cached readiness,
or completion of the wider T10b/T10d milestone. No
Unix or hosted-CI execution is claimed.

## Command

```
ghost-cli workers probe \
  --allow-execution \
  --worker-program C:/absolute/approved/python.exe \
  --worker-arg C:/absolute/approved/worker.py \
  --probe-root C:/approved/probes \
  --deadline-secs 30
```

- `--allow-execution` — required explicit opt-in before any filesystem side
  effect. No success JSON on input-validation errors.
- `--worker-program` — absolute local executable file that must exist.
  Windows requires a native `.exe`; shell wrappers are not launched implicitly.
  The operator approves the executable/interpreter and every argument.
- `--worker-arg` — repeatable, one per arg; repeat for more than one. A
  leading-hyphen value uses `--worker-arg=--flag`.
- `--probe-root` — absolute local directory that must already exist.
- `--deadline-secs` — process deadline, default 30, valid range 1..300.

No PATH lookup, no discovery, no auto-selection. Process tree is guarded; retries
are 0. stdout/stderr/event log each bounded ≤ 64 KiB; lines ≤ 16 KiB.

## Behavior

1. Creates a unique `ghost-probe-<UUID>` workspace under `--probe-root`.
2. Writes a random challenge to `ghost-probe-input.txt` (unchanged afterward).
3. Spawns `--worker-program` with `--worker-arg`(s); feeds a JSON object on stdin.
4. Reads worker stdout as NDJSON until exit or deadline fires.
5. Worker must copy input bytes exactly into `ghost-probe-output.txt` by a **real
   file/tool operation** (not an optimistic empty file). Output must be a bounded
   regular non-symlink file; input is left unchanged.

### Worker stdin JSON

```jsonc
{ "prompt": "Read ghost-probe-input.txt and copy its exact bytes to ghost-probe-output.txt ...",
  "workspace": ".../ghost-probe-<UUID>",
  "permissions": { "allowed_tools": ["read", "edit", "write", "bash"],
                   "network": false, "extra_write_dirs": [] } }
```

The worker inherits the host environment. The existing runtime removes
`GHOST_API_TOKEN` only; other credentials are **not** automatically stripped.
`permissions` is **not** an enforced OS/network sandbox.

### Expected stdout (NDJSON)

The stream must contain a `tool_call` record with a typed, nonempty `tool`
(e.g. `"file"`) and nonempty payload describing the copy, then **exactly one**
`final` record as the last record with a nonempty message. Valid unknown
extension events are allowed. Rejected: malformed JSON, error records, nonzero
exit as finished, records after `final`, duplicate `final`.

## Conformance Result

```jsonc
{ "schema_version": 1, "scope": "trusted_local_custom_protocol",
  "conformance_passed": true, "readiness": "unqualified",
  "workspace": ".../ghost-probe-<UUID>",
  "event_log": ".../ghost-probe-event-log.ndjson",
  "exit_code": 0, "failure": null }
```

- `conformance_passed` boolean; CLI exits **nonzero** when false.
- `readiness` always unqualified; no expiry/cached readiness claimed.
- `exit_code` is an integer when the process finished, otherwise null.
- `failure` is a static failure code or null (no worker prose).

## Retention & Security

Probe directories and raw NDJSON are retained and may contain sensitive output.
Operator owns ACL and deletion of `--probe-root` contents. No auth/product
binding performed by this tool. Lexical UNC/device checks do not block junctions
or mapped drives; filesystem calls carry no wall-clock guarantee.

## Minimal Python Worker Example

```python
import json, os, shutil, sys
req = json.load(sys.stdin)                 # stdin: prompt/workspace/permissions
ws  = req["workspace"]
shutil.copyfile(os.path.join(ws, "ghost-probe-input.txt"),
                os.path.join(ws, "ghost-probe-output.txt"))
print(json.dumps({"type": "tool_call", "tool": "file",
  "summary": "copied input to output"}))
print(json.dumps({"type": "final", "message": "fixture complete"}))
sys.stdout.flush()
```

A **deterministic fixture** worker, not a live AI.
