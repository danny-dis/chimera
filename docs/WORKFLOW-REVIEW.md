# Local workflow review packets

The review command is a supervised handoff from a completed workflow to a person.
It does not run a worker, rerun checks, apply changes, create a PR, merge or deploy.
Its output describes **recorded trusted-local acceptance**, not a new independent
judgment of code quality or authorization to integrate it.

## Usage

Build `ghost-cli`, then use the same approved plan, clean original repository and
saved state directory used for execution:

```bash
ghost workflow review --plan C:/approved/plan.json --repo C:/approved/input-repo --state-dir C:/approved/app-state
```

The command emits one JSON document after validation succeeds. It requires no
worker program or execution acknowledgement. An error returns nonzero without a
success packet. Shell redirection can retain stdout at an operator-chosen local
path; never overwrite an important existing file.

The packet includes:

- Exact original and candidate commit/tree identities and local repository paths.
- Changed paths and a full-index, binary-capable Git patch in `patch_bytes`.
  This field is a JSON array of byte values, **not a text string**. Preserve its
  bytes when saving or applying the patch; no lossy UTF-8 conversion is necessary.
- Accepted-node evidence references and final stdout evidence.
- `human_review_required: true` and `verification_rerun: false`.

It uses the recorded original commit, not an inferred current upstream branch.
Before manually integrating later, recheck the destination branch and rerun the
appropriate consuming checks. The packet is not permission to apply or publish.

## Refusal boundaries

Review is limited to fully accepted workflows. Each current node's retained evidence
is checked against that node's approved specification, policy, evaluator and check
command; source attempts and integration node identities must agree. A safe `--step` checkpoint is not a
finished app. Partial, failed, running, unknown or aborted work must not appear as a
completed review packet. A mismatched plan, changed inputs, missing retained
acceptance outputs or dirty/moved origin/candidate also prevents export.

Every accepted node repository must share the original repository's Git common
directory. Serial tasks must form one continuous parent chain from the recorded
base to the exact final accepted task repository/commit. Dependency-ready order
is used, not declaration order alone. Intact task evidence cannot justify an
unaccepted tip, omitted first task, spliced chain or foreign repository.

The command opens existing Factory common-directory and state-directory owner
locks and refuses unresolved-effect markers. It never creates/clears markers or
updates saved state. Only cooperating Factory consumers obey these locks;
independent Git processes and arbitrary host programs are not fenced by them.

Node checks and whole-app checks retain their existing scope. A passing command
proves only what it tested. Historical evidence presence and contract/tree checks
are not cryptographic proof that all evidence bytes are immutable. Worktrees and
ownership checks are not filesystem/network/credential sandboxes.

## Toward real repository maintenance

This is one step, not a finished repo manager. A subsequent approved real-repo pilot
must reproduce a specific issue on the base, pass that issue check on the candidate,
retain named existing regression checks, preserve the original work and end in
human review. Scripted-worker acceptance must not be labelled real-model success.
Qualified local inference, automatic planning, multi-repo scheduling, remote PR/CI
delivery and public-user hardening remain separate milestones.

## Verified local build

Current verification is separate from the accepted `691a96d` repair baseline:
409 Rust tests across all 40 expected targets, 132 Python tests with no skips,
format/strict workspace Clippy, both saved-app patch reconstructions, 12 direct
CLI checks and four exact identity cases passed. Fresh independent source review
also passed with no blocking findings. Focused tests overlap the full-suite total.

From the pilot worktree, the copied verified executable is:
`.agent-work/repo-pilot/review-lineage-final-v9-retained-apps/ghost-cli.exe`.
It accepts the `workflow review` arguments shown above. This is a retained local
binary, not an installed or published release. Complete receipts, its SHA-256 and
remaining boundaries are in `docs/SUPERVISED-REPOS-HANDOFF.md`; final evidence
readback is `.agent-work/repo-pilot/review-lineage-final-v9-readback.json`.

Implementation plan: `.hermes/plans/factory-supervised-repos.md`. The review packet
step is verified locally; real-repository/model qualification and integration
authorization remain separate.
