# REE streamed application-evidence projection

This reader projects the selected pinned JavaScript application evidence contract; it is not complete upstream semantic authentication, a hostile-input sandbox, or runtime-equivalence evidence. Synthetic test inputs are not live REA captures.

## Interface and resource contract

`summarize_file(path, target, max_bytes)` returns the existing `Report` shape. `page_modules(path, target, offset, limit, max_bytes)` returns a sorted source-module path page; limits above 32 fail closed. Module counts are unique `source-module` paths counted before summary/page truncation, not all JavaScript graph nodes or export projections. Missing semantic evidence remains unknown (`None`), whereas present empty evidence contexts yield zero.

The source byte budget bounds the file-hashing passes and the reader projection. The projection uses serde's reader deserializer, skipping unselected values using `IgnoredAny`. It does not load the complete source, `raw_result`, analysis profile, or whole graph into a `Value`. JSON syntax and trailing values are checked; duplicate-key checks apply to visited projection objects and retained `Bounded` metadata. **Duplicates inside ignored payloads are not checked.** There is no separate whole-source lexical-validation pass.

Retained selected metadata, selected per-node/observation projections, strings and the unique module-path set have quotas. Quota violations fail rather than silently producing partial success. The summary retains the existing 32-path, 64-limitation, 512-character display truncation semantics and 64-KiB report budget. These are selected-projection limits, not a claim that every ignored structure has the same key/item/depth budgets.

## Exact nonclaims

Reader-backed serde may temporarily buffer a selected string token before the bounded visitor rejects it. The source byte budget bounds that token by the admitted file size; this implementation does **not** establish constant memory for all pathological inputs, a hard process RSS ceiling, allocator limits, or CPU/deadline isolation. Large ignored strings are not retained in the result. Parsing and hashing consume work proportional to source size. Paging scans the complete evidence and retains a bounded unique-path set; it is not an indexed constant-time seek or a general unlimited-module solution.

The file is SHA-256 hashed in chunks before and after projection; equality is required before success. The projection reader itself is **not** independently hashed. These before/after checks detect persistent content mutation observed by those scans, but do not establish that projection consumed exactly those bytes under concurrent modify-and-restore races. Filesystem snapshot/locking guarantees, permissions authentication and cryptographic source provenance are not provided. The returned digest is the observed pre-projection file hash, not authentication of provider truth or complete semantic correctness.

No benchmark or reduced peak-RSS claim follows merely from the streaming architecture. Tests exercise selected behavior and boundary integrity checks; real provider evidence and performance qualification belong to separate controller-owned gates.
