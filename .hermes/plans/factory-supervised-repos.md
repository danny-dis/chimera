# Supervised repository use — research and first implementation

## Scope and current baseline

Accepted base: Factory `691a96dc538805d4319948a4a299acc4cde74c1f`.
Implementation worktree: `C:/Users/pc/Documents/projects/ghost-factory-repo-pilot`,
branch `feat/supervised-repo-review`. Primary notes, Research plan and
`agents-checklist.md` are outside scope. No push, PR creation, merge, deployment,
model installation, paid/hosted inference or Research/REE work.

The existing approved-plan runner already owns dependency scheduling, two-builder
worktree execution, bounded repair, exact-tree checks and durable acceptance.
Do not build a second runner. The next deliverable is a review boundary, not a
claim that repo maintenance or public-user readiness is complete.

## Verified completion of the first slice

The local review/export milestone and serial-identity follow-up below passed.
`.agent-work/repo-pilot/review-lineage-final-v9-readback.json` reconciles 409 Rust
tests across all 40 expected targets and 132 Python tests across all 16 discovered
files, zero failures/ignored/skipped; all nine stage logs, 163 source/input/helper
hashes and the frozen CLI identity matched. Both saved app patches recreate the
exact candidate trees; both current packets were regenerated unchanged. All 12
direct CLI checks and four exact retained identity cases passed. Fresh independent
specification/quality review passed with no blocking security/logic findings and
26 file hashes verified before completion-only documentation edits.

The implementation is saved in local source commit
`5dc2db020782db8a80a316a2b69f2714a16644ff` on the pilot branch; completion docs and
the session handoff are saved separately. No merge, push, deployment or real-model
qualification is implied. Earlier failed/blocked/RED evidence stays
preserved. Only the first slice is checked complete; R1–R3 below remain open.
Usage and exact evidence: `docs/WORKFLOW-REVIEW.md` and
`docs/SUPERVISED-REPOS-HANDOFF.md`.

## Research findings and decisions

1. **Separate agent execution from integration authority.** GitHub documents human
   review before merging agent PRs and gated privileged workflows. Adopt a local
   review packet first; defer any remote publication and credentials.
   https://docs.github.com/en/copilot/concepts/security-governance-and-network-settings/risks-and-mitigations
   https://docs.github.com/en/copilot/how-tos/copilot-on-github/use-copilot-agents/review-copilot-output
2. **Judge repair and maintenance separately.** SWE-bench's harness distinguishes
   FAIL_TO_PASS from PASS_TO_PASS and treats missing/invalid execution evidence as
   unqualified. Our future real-repo pilot must reproduce the issue on the base,
   pass the issue check on the candidate, and preserve named existing regressions.
   This slice exposes existing evidence; it does not invent a universal test parser
   or claim that a zero-exit shell command proves broad correctness.
   https://www.swebench.com/SWE-bench/api/harness/
   https://raw.githubusercontent.com/SWE-bench/SWE-bench/main/swebench/harness/grading.py
3. **Use exact Git objects, not a moving branch or text-only summary.** Git's binary
   patch format includes full object identities and supports binary changes. Disable
   external diff/textconv helpers and color; preserve patch bytes as a byte array in
   JSON so non-UTF8 text cannot be silently replaced.
   https://git-scm.com/docs/git-diff
4. **Worktrees are useful separation, not security isolation.** They share repository
   metadata; retain Factory's common-directory execution exclusion and never treat
   an accepted flag as sufficient proof. This command must not create or clear
   execution markers, run checks, invoke workers or alter refs/index/worktree files.
   https://git-scm.com/docs/git-worktree
   Git status can refresh the index; use `--no-optional-locks` in the shared
   cleanliness helper. Its four direct callers/five affected indexed flows are
   CRITICAL reach; a reproduced index-byte regression and consuming workflow tests
   are required. https://git-scm.com/docs/git-status#_background_refresh
   Local boundaries: docs/WORKFLOW-EXECUTION.md, workflow/{candidate,journal,execute}.rs.

## First bounded executable milestone: validated local review packet

Command: `ghost workflow review --plan <plan.json> --repo <origin> --state-dir <state>`.

Output: JSON identifying base/candidate commits and trees, origin/candidate paths,
changed paths, binary-capable patch bytes, node evidence references, final output
references and an explicit `human_review_required: true`. This is recorded-check
acceptance, not approval to merge, a fresh verification run or a signed attestation.

Acceptance:
- [x] Complete serial and parallel workflows yield a packet matching actual Git
      base-to-candidate bytes; text/binary patches reconstruct the candidate tree.
- [x] Reject partial/failed/running/unknown/aborted workflows, changed plans/input
      bytes, missing criterion/final output, dirty/moved candidates or origins,
      invalid identities, unrelated repositories, active ownership and unresolved
      effect markers. No success JSON is printed on error.
- [x] Read the existing locks without creating them; revalidate state/plan/checkpoint
      identity after collection. Do not execute any evaluator/worker or alter state,
      refs, index or candidate bytes. Leave automatic merge/push/deployment absent.

Implementation: additive engine review module/export, additive CLI review variant,
new focused engine/CLI tests, usage documentation. Existing orchestrator and schema
remain unchanged. Existing-symbol edits require upstream impact first; unavailable
or stale graph coverage is recorded, not silently labelled low risk.

## Ordered work

1. [x] Add a CLI test, observe old executable rejecting the missing review command.
2. [x] Implement the additive packet path using existing checkpoint/provenance
       validation and process limits. Test happy path and negative boundaries.
3. [x] Build/probe the actual CLI; consume existing retained serial/parallel app
       workflows read-only and compare their real Git diffs and preserved inputs.
4. [x] Review source, run focused checks and strict engine/CLI lint/format; record
       source/binary/log identities. Any incomplete broad gate stays explicit.

## Quality-review follow-up — bind serial evidence to one actual lineage

Independent quality review returned `passed=false`; preserve
`.agent-work/repo-pilot/review-resume-opencode-quality-v7-result.json` as a real
NEEDS_REVISION result, not superseded by the earlier specification PASS.

The frozen CLI reproduced three invalid-success cases on disposable cloned repos
with an accepted healthy control: an unaccepted current tip, a shifted base that
omits the first accepted task, and a node repository outside the origin's Git
common directory. Receipt: `review-serial-identity-red-v8/receipt.json`. Original
retained evidence and refs remained unchanged. The reproduction corrects the
reviewer's abbreviated setup by rebinding final-state repo/commit too; otherwise
existing final evidence checks already reject the tip substitution.

Narrow implementation scope: `workflow/review_evidence.rs::validate` plus a
read-only serial-order helper and focused tests. Reuse the existing `frontier`
ordering; do not add a scheduler, mutate evidence, change acceptance contracts or
weaken the parallel path. Repository-correct upstream impact for `validate` is
LOW: one direct caller and two indexed execution processes. Source:
`impact-review-evidence-validate-v8.json`.

- [x] Reproduce the gaps in Rust tests, including individually valid attempts
      spliced from different serial executions.
- [x] Require every accepted node repo to belong to the origin common directory.
- [x] Validate serial parents in the existing dependency-ready/declaration-tie order:
      original base -> every accepted task -> exact retained current repo/commit.
- [x] Keep valid out-of-declaration-order dependency plans and parallel workflows
      working; never assume declaration order itself is execution order.
- [x] Rebuild/freeze the corrected CLI, reject the same live malformed records,
      reconstruct both retained app patches, and rerun current-source consuming
      checks and fresh independent review. Earlier 404-test output is a baseline
      for the pre-correction source, not clearance of this follow-up.

The historical v5 queue and final v9 queue are terminal. No gate is still pending
for this slice. Preserve prior red, green, interrupted and blocked evidence; any
future runtime changes require fresh source-bound qualification under new labels.

## Next milestones, not part of this slice

### R1 — supervised existing-repository pilot

- [x] Operator selected Beyond and explicitly approved hosted OpenCode instead of
      the earlier local-model preference. The actual adapter passed bounded
      read/write/run qualification; inspected repair sessions reported cost zero.
- [x] Pinned source base `b92e497b8f9c37d4bdd1616f00d521f0715bedd4`, ownership/spec/check
      inputs and separate issue reproductions/passing preservation controls.
- [x] Actual issue checks failed on the relevant bases while named regressions
      passed. Test-loader setup failures were retained separately, not counted as
      product RED evidence or accepted baselines.
- [x] Renderer, coordinate-units and reentrant-batching repairs pass 28 distinct
      final scoped checks, with the same suite passing on reconstructed source.
      A cancellation regression was personally caught, rejected and corrected in
      a fresh bounded Factory follow-up without weakening earlier frozen checks.
- [x] Validated three exact review packets, linked base/candidate commits and trees,
      reconstructed both the sequential packets and original-to-final rollup,
      confirmed owned-only source changes and preserved the original Beyond branch.
- [x] The operator delegated verification to the controller; the controller read
      the actual diff and executed fresh final checks. Packets retain their human
      review flag; no approval to integrate, push, merge or deploy is inferred.
- [ ] Repeat on further approved tasks before calling the worker/repo combination
      dependable. Fixture qualification and one bounded project trial are not a
      general model capability or public-readiness score.

Final retained candidate: `7763f550717044f83eef915a7fd171ec59328060`, tree
`8d486b4ae1bb4fc953c6173a259e60c0e594f958`. Evidence:
`.agent-work/repo-pilot/r1-beyond-finish-v1/cancel-followup-v1/final-acceptance.json`.
The existing review/export milestone stays closed; Factory runtime/test source
was not changed for this pilot. R2/R3 remain unapproved, separate work.

### R2 — explicit delivery and multi-repo operation

- [ ] Per-repo approved profiles remove repeated setup without inferring authority
      from untrusted repo instructions or weakening protected evaluators.
- [ ] Separately authorize remote draft-PR delivery; bind approval to exact candidate
      and destination, use narrow credentials, preserve default-branch protections.
- [ ] Read CI for the exact delivered commit and keep privileged workflow approval
      separate from code-generation success. Never call a push a passed CI run.
- [ ] Only then admit multiple repos with explicit per-repo ownership/resource caps,
      durable status and escalation. Conflicts/Unknown effects still require inspection.

### R3 — user-facing release gates

Repeatable install/worker onboarding; supported-platform release/CI evidence;
meaningful real-project reliability and failure/restart trials; stronger credential,
filesystem and network isolation before untrusted/multi-user use; auditable access
and human approval; clear support/operational boundaries. Automatic planning and
deployment remain separate approved features rather than prerequisites for a
useful supervised personal tool.

## Risks and honest boundaries

Trusted-local evidence is mutable, not hostile-controller authenticity. Existing
validators establish retained contracts/tree association and evidence presence;
this command must not expand that into cryptographic history or semantic correctness.
Git/process output remains bounded by the existing process layer. A review packet
may contain proprietary code; it is local stdout, not telemetry or a remote upload.
The first disk observation found about 2 GiB free: reuse the established Cargo
cache and check available space before expensive verification; never delete others'
artifacts or change a global toolchain to obtain a passing receipt.
