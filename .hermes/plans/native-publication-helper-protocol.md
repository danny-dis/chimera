# Native publication helper protocol — v1, before implementation

Status: operator-selected native integration contract, not an installed hook or live publication proof. It implements the existing execution design's typed-result/readback gate. Native application acceptance remains separate.

## Controller-owned expectations

The controller supplies the exact accepted source `repo` (absolute path, preserved spelling), `commit` and `tree` (40 lowercase hex characters), admitted policy `target` and `ref_name`, and one fixed absolute readback path below the owned attempt directory. The helper cannot choose another source, destination or evidence path. The native ledger fingerprint separately binds accepted app state and policy; this wire validator does not establish execution authority.

## Helper stdout: exactly one JSON object, at most 64 KiB

```json
{
  "schema_version": 1,
  "passed": true,
  "unknown_effect": false,
  "evidence": {
    "source": {"repo": "CONTROLLER_ABSOLUTE_PATH", "commit": "40_LOWER_HEX", "tree": "40_LOWER_HEX"},
    "target": "zoey-bots/CONTROLLER_PROJECT",
    "ref_name": "refs/heads/CONTROLLER_BRANCH",
    "published": {"commit": "40_LOWER_HEX", "tree": "40_LOWER_HEX"},
    "api_actor_id": 292583889,
    "git_actor_id": 292583889,
    "source_only": true,
    "source_unchanged": true,
    "controls_unchanged": true,
    "identity_preserved": true,
    "defaults_preserved": true,
    "owned_cleanup": true,
    "remote_verified": true
  },
  "readback": {"path": "CONTROLLER_ABSOLUTE_READBACK_PATH", "sha256": "64_LOWER_HEX", "byte_len": 0}
}
```

Placeholder strings and byte_len0 are schema notation, not valid fixtures. Actual byte_len must equal the supplied readback bytes, which must be at most1MiB; SHA is bare lowercase SHA-256, matching the native ledger's FilePin rather than the Python qualification pin prefix.

## Independent readback artifact

Exact JSON object `{ "schema_version": 1, "passed": true, "unknown_effect": false, "evidence": EVIDENCE }`, where EVIDENCE is the same typed object as above. All keys are mandatory; unknown/duplicate fields, wrong JSON leaf types, false required flags, nonfinite/trailing/multiple JSON data, mismatched source/target/ref/actors/path/hash/length and unequal result/readback evidence refuse acceptance. Published commit may differ because publication excludes private history; its tree must equal the accepted source tree for native source-only new-project publication. Both actor IDs must be exactly292583889.

## Scope and ownership

The validator is pure over stdout, readback bytes and controller-owned expectations. Caller opens the predetermined controlled path with existing bounded non-redirected-file admission; this module does not start processes, read files, validate GitHub itself, run a workflow, release markers or write a ledger. A successful validation credits a trusted helper's pinned assertions only; live remote refs/tree/blobs/clone/settings/defaults/source and cleanup must actually be established by the separately qualified mechanical publisher/readback helper. A fixture is not live GitHub acceptance.

Reuse native publication_ledger::FilePin and serde/sha2 already installed. Preserve caller source path spelling, require exact identity equality and absolute paths, and reject targets outside zoey-bots. Do not widen public workflow APIs or register execution in this slice. Use distinct named concrete wire/result structs where they prevent unverified decoded data being mistaken for accepted evidence; no generic protocol framework or extra dependencies.
