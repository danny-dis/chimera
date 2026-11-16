# Agent checklist — REE readiness audit

## Jack — MOTE executable-only intake (2026-10-18)
- [x] Checked in: use existing qualified artifact-inventory operator on a pinned copy of the user-owned MOTE executable; no MOTE source access or REE implementation changes.
- [x] Checked out: existing `ghost-ree-artifact` completed inventory on pinned MOTE PE bytes (exit 0); evidence at `../ghost-factory/.agent-work/mote-reconstruction-20261018-0042/ree-inventory/`. No semantic recovery/runtime-equivalence claim, MOTE source access, REE source edits or competing REE build.
- Scope: preserve all native-lane WIP and other agents' builds; no competing REE compilation, installs, remote publication or model disclosure of source.

## Jack — ecosystem QA baseline (2026-10-17)
- [x] Checked in: inspect current REE scope and tests; preserve all native-lane WIP.
- [x] Checked out: recorded findings in `../ghost-factory/QA-BACKLOG.md` (QA-002, QA-004, QA-007). Fresh runtime-handoff guard suite: 34 tests passed, exit 0; synthetic guards only. Concurrent `scripts/verify_ree_native.py` drift recorded; native WIP not qualified and no implementation edits by QA.
- Canonical QA queue: `C:/Users/pc/Documents/projects/ghost-factory/QA-BACKLOG.md`. Documentation/safe tests only; no runtime observation/reconstruction of external repositories, competing builds or implementation edits.

- [x] Check in: preserve existing staged REE changes; no implementation edits, commits, or pushes.
- [x] Read required REE docs and repository instructions (no AGENTS.md found).
- [x] Inspect staged runtime handoff/qualification code and tests.
- [x] Run bounded relevant tests and safe local smoke checks; preserve failed qualification receipt.
- [x] Check out: current status inspected; leave REE code and user changes untouched; report audit findings.
