# Native trusted publication request and local verification — v1

Status: operator-selected integration contract before helper/hook implementation. Existing result/readback v1 is unchanged. This is not installed publishing or live GitHub qualification.

## Fixed CLI

`python -I -B native_publication_helper.py --operation publish|verify --request ABS_PATH --request-sha256 BARE_LOWER_SHA256 [--qualification-pin JSON]`

Only `verify` accepts/requires qualification-pin, a native bare-SHA FilePin supplied from the accepted controller receipt. Reject contradictory/unknown arguments and unsafe/malformed inputs before dispatch. The pinned script establishes imports only from its declared trusted sibling directory and qualified existing lifetime helper. No shell-built command, coding model, account/configuration switching, retries or deployment.

## Immutable request document (at most64KiB)

Exactly these mandatory typed fields; reject duplicate/unknown keys and non-JSON numeric constants:

```json
{
  "schema_version": 1,
  "source": {"repo": "ABS_SOURCE", "commit": "40_LOWER_HEX", "tree": "40_LOWER_HEX"},
  "target": "zoey-bots/PROJECT",
  "ref_name": "refs/heads/main",
  "attempt_dir": "ABS_ALREADY_RESERVED_CONTROLLER_ATTEMPT_DIR",
  "readback_path": "ABS_ATTEMPT_DIR/readback.json",
  "native_state": {"path": "ABS_STATE", "sha256": "64_LOWER_HEX", "byte_len": 0},
  "native_final_stdout": {"path": "ABS_FINAL_STDOUT", "sha256": "64_LOWER_HEX", "byte_len": 0},
  "native_final_stderr": {"path": "ABS_FINAL_STDERR", "sha256": "64_LOWER_HEX", "byte_len": 0}
}
```

The shown hash strings/zero lengths are notation, not valid claims. All three evidence pins are supplied by the native controller, not minted from candidate claims. Translate native bare SHA to the existing Python qualification's `sha256:` representation only after exact type/format validation. Preserve source and readback path spellings in wire echoes; canonical copies are for filesystem checks only.

This helper supports NEW PRIVATE native-accepted applications at refs/heads/main only, matching the existing qualified mechanical publisher. Reject other refs/kinds rather than silently substituting main or treating a new app as a legacy demo/checkpoint. The native policy remains separately responsible for admission and frozen inputs. Attempt directory must already exist, be outside accepted source and not redirected; readback is the predetermined direct child readback.json. Inputs/output metadata remain outside candidate control.

## Fresh publish operation

1. Read/check the exact request SHA before any child dispatch. Prepare `attempt_dir/qualification.json` exclusively using the approved native qualification producer and original state/stream pins; do not overwrite/adopt prior metadata.
2. Invoke the existing pinned mechanical controller once with `--qualification`, its exact SHA, approved repository name, `--authorize-zoey`, and `--output attempt_dir/controller`. Reuse qualified OwnedProcess, scrubbed environment, bounded logs/deadline and verified cleanup. The controller reserves that output exclusively; no glob/timestamp discovery or fresh attempt after uncertain effects. It uses the existing real Factory mechanical prepare/publish/final workflow, not another coding scheduler.
3. Accept only completed native controller acceptance plus the exact independently verified final readback, worker publication receipt, both bot IDs292583889, unchanged source/control pins and preserved personal default. Revalidate the qualification at the end. Source-only new-project tree must match the accepted source; no private history/projections.
4. Write the fixed readback exclusively, then emit only the strict result JSON in native-publication-helper-protocol.md. Do not copy controller progress/raw logs onto result stdout or infer success from child exit alone. Preserve failures/unknown effects; never automatically replay.

The final wire's `remote_verified` means the qualified mechanical independent checker actually completed its ref/tree/blob/clean-clone/settings checks. The new adapter must not invent those results. Tests may use explicitly synthetic controller-output fixtures; they are never live GitHub proof.

## Accepted-resume verify operation — no publication execution

The earlier execution design's no-helper-reexecution wording is refined: no SECOND PUBLISH operation is allowed. A separately qualified local `verify` mode is allowed only for an already accepted ledger, because Git status alone cannot detect hidden raw source edits. Running/Unknown ledgers never obtain permission from this mode.

- Require the exact qualification FilePin recorded by the native accepted receipt, at fixed attempt_dir/qualification.json. Call only the existing read-only qualification loader; bind proof source/commit/tree to the immutable request. Revalidate original state/stream/evidence pins and complete raw/canonical/index/extra-file checks.
- Never run the publisher controller, GitHub/API/credential commands, create a repository/ref, commit, push, rewrite readback/qualification, change ledger/markers or rerun whole-app/model work. Ordinary local Git identity reads used by source admission remain permitted; it never invokes `git status` or user filters.
- Emit exactly `{schema_version:1, passed:true, operation:"verify", source:REQUEST_SOURCE, qualification:NATIVE_QUALIFICATION_PIN}`. All values remain pinned/type checked. This is current local source/evidence validity plus historical publication evidence, not a fresh remote-state assertion.
- Native caller validates stored accepted result/readback pins and current policy/source before releasing only its matching accepted publication marker. Missing/drifted evidence fails without publishing again. Native core records the qualification pin in its controller receipt after fresh publish; adapter must not recompute expected pins on resume.
