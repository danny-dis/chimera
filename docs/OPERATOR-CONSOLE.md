# Local read-only operator console (Release A)

The console is an **optional local, single-operator read-only surface**. Rust owns job state. Browser requests never submit, retry, cancel, resume or accept work. Research, inspection, workflows, retained activity and artifacts are unavailable rather than rendered as pretend features. This milestone does not provide a hostile-code sandbox or remote/LAN control.

## Build and start

Node is pinned in `.node-version`; use pnpm 9.0.0 and the repository's Rust GNU toolchain. Dependencies belong to the root pnpm/Cargo workspaces; do not introduce another lockfile.

```sh
pnpm install --frozen-lockfile --ignore-scripts
cargo fetch --locked
pnpm --filter @ghost-factory/api-client check-generated
pnpm --filter @ghost-factory/ui build
cargo build -p ghost-server --locked --offline
```

Set these environment variables **out of band in the server process**:

- `GHOST_UI_DIR`: absolute path to `packages/ghost-ui/dist`.
- `GHOST_API_TOKEN`: operator-supplied printable ASCII bearer token. Do not place it in a URL, saved browser storage, command argument, shared log or frontend build variable.
- `HOST=127.0.0.1`; `PORT=3000` (or a selected unused loopback port).
- `JOB_STORE_ROOT`: approved job-store directory, normally the existing server store. Qualification uses a new isolated fixture directory instead.

Run `target/debug/ghost-server` (`.exe` on Windows), then open the **exact numeric loopback authority** printed by the server, such as `http://127.0.0.1:3000`. `localhost` is intentionally not an interchangeable Host alias. Enter the configured token in the connection form; it remains only in that tab's current session. Reload requires re-entry. Disconnect/401 abort reads and discard the query cache.

UI mode requires a token even on loopback and refuses nonnumeric/remote binds. It rejects hostile Host/Origin/Fetch Metadata, all non-GET/HEAD requests and permissive CORS. Without `GHOST_UI_DIR`, existing headless API behavior is preserved. UI mode disables HTTP mutations globally; it does **not** disable an explicitly enabled existing scheduler or independently prove worker readiness. Do not set trusted-local execution flags just to inspect records.

## What the operator can inspect

- Overview: actual recent records, connection and scheduler warning; no synthetic totals.
- Jobs: status-filtered live keyset pages, up to 50 rows, URL cursors and current-page-only search.
- Job detail: exact ID/status/type/timestamps, bounded description/error, truncation flags and result availability. A succeeded record is not independent acceptance; cancelled does not prove cleanup. No unsafe retry affordance.
- System: service/version, scheduler enablement/bounds, unsupported features and reasons.

The client rejects unknown schema versions/statuses, malformed data, unsafe IDs, oversized response streams and redirects. It does not turn errors into valid empty lists. Active data polls only while visible; terminal data is manually refreshed. No background/focus/reconnect refresh storms or persisted credential storage.

## Limits

File-backed bounded list and detail reads share one process-wide admission slot across store instances. Overload fails fast with generic HTTP 503 instead of queuing more parsing work. A started blocking read holds its owned slot until it finishes, even if the browser cancels the request. This limits unfinished console read work, not total process RSS or unrelated legacy reads.

New console routes bound response pages/text and admit storage reads only within 5,000 records / 64 MiB serialized aggregate / 4 MiB per record (20,000 directory entries). Over-budget or unsupported providers return 503 without deleting evidence or capping legacy lists. Pagination is **live, not a snapshot**. Admitted reads still scan/deserialise the bounded store and sort matching records; serialized byte bounds are not a portable heap limit. See `crates/ghost-api/CONSOLE.md` for cursor/null/Unicode semantics. Indexed storage and retained event/artifact readers remain separate milestones.

Static builds are captured at startup with file/count/total-byte caps; they are not a filesystem browser. Restart to load a new build. Candidate applications must not run on the console's privileged origin.

## Repeatable verification

```sh
pnpm --filter @ghost-factory/api-client generate
pnpm --filter @ghost-factory/api-client check-generated
pnpm --filter @ghost-factory/api-client test
pnpm --filter @ghost-factory/ui test
pnpm --filter @ghost-factory/ui typecheck
pnpm --filter @ghost-factory/ui build
cargo test -p ghost-api --locked --offline -- --test-threads=1
cargo test -p ghost-server --locked --offline -- --test-threads=1
python -B scripts/verify_console_boundary.py --server ABSOLUTE_SERVER --output NEW_ABSOLUTE_OUTPUT
python -B scripts/verify_console.py --server ABSOLUTE_SERVER --output NEW_ABSOLUTE_OUTPUT
```

The final harness launches its own server, authors 54 explicitly identified persisted fixture jobs, runs one serial Playwright journey against actual Rust HTTP/static assets, checks 320/768/1024/1440 layouts, axe and keyboard/storage behavior, restarts the server and compares projection/job bytes. It retains receipts/screenshots and reports fixture scope. It invokes no worker/model and downloads no browser. Local tests use installed Chrome by default; an explicit `GHOST_BROWSER_CHANNEL` selects an already installed channel. CI separately provisions its disposable Chromium browser.

Automated axe/keyboard checks do not certify manual screen-reader accessibility. Bundle sizes and interaction/request samples must be measured; passing unit tests is not browser or performance acceptance. Actual execution receipts live under `.agent-work/console/`; CI configuration changes do not establish hosted green status. No commit, push, merge or deployment is implied by building this local slice.
