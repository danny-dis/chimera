# MOTE Go supervision recovery snapshot

**Unfinished operator checkpoint. Not a production-ready SDK worker, not a new coding authorization, and not a claim of a runnable Go agent.**

Start with `../../docs/MOTE-GO-HANDOFF.md`. Accepted Go components live in the standalone Go XP repository on `checkpoint/verified-file-agent-foundation`; this directory preserves specifications, independent QA, controller fixes and failed-generation recovery material.

## Contents and provenance

`SOURCE-PROVENANCE.json` binds copied files to the preserved mission. `STATUS.md` and `MISSION.md` are historical snapshots: newer handoff/commit information supersedes their pre-closeout statements that the target repository was untouched. All old generations remain closed and must never be replayed.

`rejected/run.go.txt` is a known incorrect model-generated runner, kept only as failure evidence. `prompt_protocol_qa.go.txt` reproduces its `kind`/`action` mismatch. It is not accepted Go product code.

Live API logs, generation worktrees, executable artifacts, profile data, private keys and sealed credentials are intentionally excluded. They remain local at the original mission paths. `credential.py` is an environment-only interface using `INCEPTION_API_KEY`; no private credential adapter bytes were read/copied. Do not configure a new paid service or place a key in source.

## Safe offline checks

Set `TMPDIR`, `TMP` and `TEMP` to an owned scratch directory outside the repository, then run:

```text
python -B -m unittest discover -p test_*.py -v
```

The scope tests use `TMPDIR`; that is the only relocation change to those historical test bodies. Git normalizes archived text to LF; original raw-byte hashes remain in SOURCE-PROVENANCE.json and are not future-checkout byte assertions. Other copied scripts retain their historical machine-bound cache, executable and evidence assumptions. **Do not run prepare/run/live/diagnostic scripts blindly from this snapshot.** They require a fresh approved plan, current ownership, frozen inputs, compatible existing runtime and explicit remaining budget.

## Unresolved before activation

- Enforce authorized disposable-candidate admission before SDK initialization.
- Require valid usage and final artifact identity for worker-completed success.
- Preserve terminal receipts even when imports, counters or SDK close fail.
- Require the specific input read/hash before the output write in qualification.
- Retain provider/model/fallback restrictions without claiming unimplemented account attestation.

The SDK must bootstrap before consuming one-shot stdin or creating exclusive files. Actual Factory-spawned no-model diagnostics established this ordering; a direct import probe did not establish the same boundary. Complete safety reviews within the real deadline, then investigate semantics separately; a late approval cannot revive a failed worker.
