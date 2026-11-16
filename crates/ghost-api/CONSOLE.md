# Read-only console API v1

Additive API surface only; legacy `/api/v1/jobs` handlers and wire responses are unchanged.

- `GET /api/v1/capabilities`: actual attached scheduler enablement and configured bounds, not a health/readiness assertion. All console command and optional integration features are disabled.
- `GET /api/v1/console/jobs`: bounded projections, default limit 50, allowed limits 1–100. Optional exact lowercase status. Unknown or duplicate keys, invalid limits/status/cursors return 400 JSON.
- `GET /api/v1/console/jobs/{id}`: bounded description/error and result availability; never raw input/result or an artifact reader.
- `GET /api/v1/console/openapi.json`: Utoipa-derived OpenAPI 3.1 document, contract version 1. Uses the same bearer authorization as the other console routes.

All fields are emitted, including explicit null description/error/next_cursor. Text limits count Unicode scalar values (Rust `char`): description 512, error 8192. This is not grapheme-aware. Truncation flags distinguish absent/exact-limit strings from truncated ones. Stored error/description text is untrusted operator data, not HTML; truncation is not secret redaction. Store-generated errors return generic JSON without filesystem paths.

## Pagination semantics

Descending `(created_at, id)` keyset, with UUID ordering as tie-breaker. Continuation includes only strictly smaller keys. The cursor carries version, console-list scope, exact status filter (including absence), timestamp and ID; it is encoded as canonical lowercase hexadecimal UTF-8 JSON. Clients treat it as opaque. Maximum encoded length 1024 bytes. Malformed/noncanonical encoding, invalid timestamp/UUID, unknown fields/version/scope or a different status filter are rejected with 400. Limit may change between requests.

The compact JSON field order is `version`, `scope`, `status`, `created_at`, `id`; version is `1` and scope is `"console.jobs"`. `status` is always present (a lowercase status string or null), `created_at` uses Chrono's canonical UTC JSON timestamp serialization, and `id` is a lowercase hyphenated UUID. The server decodes into these types and requires byte-for-byte equality after canonical re-encoding; alternate JSON key order, duplicate/missing fields, whitespace, equivalent noncanonical timestamps/UUIDs, and uppercase hexadecimal are rejected. This encoding is an implementation detail, not a client construction API.

Cursors are positions, not bearer credentials, signed receipts or snapshots. Deleting the anchor does not invalidate a continuation. New records newer than the anchor do not appear on that continuation; older insertions can appear. Status changes can remove records from a filtered continuation or add older records to it. Mutating creation timestamps may move records across page boundaries. Immutable-key records already returned cannot repeat on a forward traversal, including when the anchor is deleted. To see newly inserted/newly matching newer jobs, refresh from the first page. `consistency: "live"` explicitly promises no snapshot isolation or durable history/replay. Cursors are not bound to one server/store and confer no permission; current bearer auth is always checked again.

The console uses optional `JobStore::list_bounded/get_bounded` reads, never an eager fallback to legacy list/get. FileJobStore preflights metadata before JSON parsing and enforces 5,000 records, 64 MiB aggregate serialized bytes, 4 MiB per record and at most 20,000 directory entries. Streaming reads recheck actual bytes to bound growth after preflight. Exceeding admission, or using an unsupported provider, returns generic 503 JSON; no records are truncated/deleted and legacy APIs remain unchanged. Reads run off the async executor in blocking tasks. Each admitted page still scans/deserializes the registered store and sorts matching records (O(N) metadata/memory and O(N log N) ordering); input/results remain internal and bounded even though only projections are returned. Serialized-byte limits are not portable heap/RSS guarantees. Concurrent disappearance/corruption remains a generic store error, not silent omission. Execution `enabled` is attached scheduler configuration, not worker liveness.

File-backed list/detail reads share a single process-wide admission slot. Admission is fail-fast before submitting blocking work; overload uses the same generic 503 envelope. The blocking closure owns the permit until completion, including after caller cancellation. This bounds unfinished bounded-read tasks, not completed responses, total process RSS, unrelated legacy reads or other Tokio blocking work.

## Schema export and qualification

```text
cargo test -p ghost-api --locked --offline --test console_contract -- --test-threads=1
cargo test -p ghost-api --locked --offline --test console_jobs -- --test-threads=1
cargo test -p ghost-api --locked --offline -- --test-threads=1
cargo run -p ghost-api --locked --offline --example export_console_schema
```

The example prints deterministic compact JSON plus a single newline. No clock, hostname, environment/token or store-specific information is included. The HTTP schema serializes the same derived document. Component names consumed by the client are `Capabilities`, `JobSummary`, `JobDetail`, `JobsPage`, `JobStatus`. Nullable fields are explicitly required in the schema.

On Windows qualification uses the native stable GNU toolchain, `C:/msys64/mingw64/bin` on PATH, `CARGO_BUILD_JOBS=1`, `CARGO_INCREMENTAL=0`, and qore scratch for TMP/TEMP. Coordinate one Cargo owner for the shared target directory. API tests/examples do not build or overwrite the server/CLI binaries.

## Official framework sources

The workspace retains Axum 0.7; no integration-driven framework upgrade:

- Query extraction and `try_from_uri` (invoked after authorization so malformed queries cannot bypass the bearer boundary): https://docs.rs/axum/0.7.9/axum/extract/struct.Query.html
- DTO derives, Serde field naming, required nullable override and maxLength: https://docs.rs/utoipa/5.4.0/utoipa/derive.ToSchema.html#field-nullability-and-required-rules
- Framework-independent operation metadata: https://docs.rs/utoipa/5.4.0/utoipa/attr.path.html
- Generated document registration: https://docs.rs/utoipa/5.4.0/utoipa/derive.OpenApi.html
- Authorization bearer security scheme: https://docs.rs/utoipa/5.4.0/utoipa/openapi/security/struct.Http.html
