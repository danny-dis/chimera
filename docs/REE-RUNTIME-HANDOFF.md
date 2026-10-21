# Approved finite runtime-example handoff

## What this adds

`scripts/ree_runtime_handoff.py` connects the separate public-observation lane to the
existing Factory markdown-spec builder interface. It does **not** convert runtime
records into REA normalized static evidence or change the Rust static handoff API.

The operator separately selects exact observed examples and approves their pinned
bytes. The exporter produces a normal `spec.md` containing only those selected
inputs, exit codes and base64-encoded exact stdout/stderr. No original source, local
source path, unselected answers or protected holdouts enter that spec.

A separate independent comparison runs a trusted local candidate with the existing
`ghost-ree-observe` binary, which uses Ghost's existing owned-process supervisor.
Both candidate repeats must match the approved **exact bytes and exit code**. JSON
whitespace differences are failures even when parsed JSON would be equal. A recorded
nonzero exit can be matching observed behavior; it is not reclassified as exit zero.
Changing observations cannot be selected as fixed examples.

## Why this is separate from the static handoff

The existing Rust static handoff requires pointers into `normalized_result` and
independently validates REA identity/coverage. Runtime captures do not have that
authority. Fabricating static evidence to satisfy that API would hide the distinction;
loosening its checks would affect previously qualified callers. This additive operator
bridge therefore reuses the Factory spec interface and existing Rust observation
runner, but keeps a separate approval schema and exact-byte comparison receipt.

Factory ignores unrecognized markdown sections. The selected examples live in a
single quoted JSON-data line inside its supported `## Context` section, not a new
section that would disappear before worker invocation. Qualification checks the
actual normalized worker request, not merely the exported markdown file.

## Approval and disclosure boundaries

1. Deriving proposals does not select or approve them.
2. `template` emits an incomplete declaration: `approved_by` is empty,
   `selected_proposal_ids` is empty and `external_model_disclosure` is false.
3. A separate operator completes that declaration after reviewing the observations.
   Pin the exact resulting file with SHA-256. Export requires that pin **and**
   `--operator-approved`; an edited, stale or incomplete declaration is rejected.
4. Exporting specifically for an external model additionally requires
   `external_model_disclosure: true` in the pinned declaration **and**
   `--for-external-model --allow-external-model` on the invocation. These controls
   authorize only the selected example data. They do not authorize source disclosure.
5. No command in this helper invokes a model. A local-only spec must not be manually
   sent to a model to bypass the disclosure gate. The generic Factory builder is not
   a global information-flow enforcement system; these controls are not OS isolation.

The approval schema is `ghost-ree-runtime-approval-v1`, distinct from
`ghost-ree-obligations-v1`. Its exact fields are:

- `schema`, `approved_by`;
- `receipt_sha256`, `proposals_sha256`, `source_sha256`, `node_sha256`, `probes_sha256`;
- `selected_proposal_ids` (one to sixteen unique available IDs);
- `external_model_disclosure` (a JSON boolean).

Unknown fields, duplicate JSON keys, invalid digests and boolean/numeric substitutions
are not accepted as authority. The proposal digest binds the complete independently
rederived proposal document; changing any retained capture invalidates it. Approval
is a local operator declaration, **not authenticated human identity or a signature**.

## Commands

Use absolute ordinary paths and an explicitly selected Node executable. The narrow
profile requires `main.cjs`. Existing original/Node/probe identities must still match
the pinned observation request. Outputs must be new directories beneath existing
ordinary parents, disjoint from the original, evidence, approvals and candidate.

First review the proposals, then create an incomplete template:

```bash
python scripts/ree_behavior_proposals.py \
  --observations C:/path/to/observations \
  --receipt-sha256 <RECEIPT_SHA256>

python scripts/ree_runtime_handoff.py template \
  --observations C:/path/to/observations \
  --receipt-sha256 <RECEIPT_SHA256> > C:/path/to/approval-template.json
```

Separately review and complete that file. Export after pinning the completed approval:

```bash
python scripts/ree_runtime_handoff.py export \
  --observations C:/path/to/observations \
  --receipt-sha256 <RECEIPT_SHA256> \
  --approval C:/path/to/approval.json \
  --approval-sha256 <APPROVAL_SHA256> \
  --source-root C:/path/to/original \
  --node C:/path/to/node.exe \
  --probes C:/path/to/original-public-probes.json \
  --operator-approved \
  --output C:/path/to/new-handoff
```

Replace `export` with `verify` and use the same output to reread the exact spec,
manifest and selected probe manifest. Additional or changed artifacts are rejected.
The result is `ghost-ree-runtime-handoff-v1`, not a static-evidence handoff. It says
`builder_executed: false` and `general_equivalence: false`.

The generated spec can be passed to the existing `ghost run --spec ...` builder
interface. Preserve the typed Factory log, worktree identity and worker outputs;
worker exit zero alone is not acceptance. Do not include originals or protected
records in the candidate repository. For external use, first make an appropriately
disclosure-authorized export; the local scripted qualifier below never does this.

After the builder, independently compare the actual candidate:

```bash
python scripts/ree_runtime_handoff.py compare \
  --observations C:/path/to/observations \
  --receipt-sha256 <RECEIPT_SHA256> \
  --approval C:/path/to/approval.json \
  --approval-sha256 <APPROVAL_SHA256> \
  --source-root C:/path/to/original \
  --node C:/path/to/node.exe \
  --probes C:/path/to/original-public-probes.json \
  --operator-approved \
  --candidate-root C:/path/to/candidate \
  --observer C:/path/to/ghost-ree-observe.exe \
  --observer-sha256 <OBSERVER_EXECUTABLE_SHA256> \
  --trusted-local-execution \
  --output C:/path/to/new-comparison
```

The comparison retains command streams, candidate observation captures and
`comparison.json`. Exact mismatches return exit 1 with `state: failed` and verified
integrity. Collection/integrity failures leave `state: inconclusive`, never pass.
Original evidence, source, Node, approval, candidate and observer identities are
rechecked before acceptance. A controlled build receipt must separately establish
observer/CLI source provenance; an executable hash supplied by a caller is not that
provenance by itself.

## Bounds and limits

- The source precheck is bounded to 1,024 ordinary entries and 16 MiB, and includes
  empty directories. Symlink/reparse ancestors are rejected. The underlying observer
  also enforces its existing capture/input/deadline limits.
- Approval files are bounded to 64 KiB, and selected spec content to 128 KiB. Large
  observed examples are refused rather than silently omitted or truncated.
- This workflow evaluates **the public examples supplied to the builder**, not unseen
  behavior. A lookup implementation can legitimately pass these finite checks. That
  is useful wiring evidence, not evidence of algorithm discovery or generalization.
- Selected inputs and observed outputs may themselves contain sensitive content.
  `public-discovery` and disclosure permission are operator declarations, not privacy
  classification or a guarantee that model prompts cannot be manipulated by data.
- Two equal original/candidate repeats are not a determinism proof. Before/after
  hashes cannot exclude every transient restored mutation, metadata change or race.
- No hostile-program sandbox, signed execution/semantic evidence, restart resumption,
  power-loss guarantee, broader program family or measured speedup is added here.
- The original REA static handoff, authored protected holdout comparisons and previous
  real AI receipts remain separate and unchanged.

## Repeatable local qualification

```bash
python scripts/verify_ree_runtime_handoff.py \
  --build-receipt C:/path/to/current-source-build.json \
  --node C:/path/to/node.exe \
  --fixture-seed-repo C:/path/to/existing/ignored/readme-only-fixture-repo \
  --output C:/path/to/ghost-reverse-engineering/.agent-work/ree/new-runtime-handoff \
  --trusted-local-execution \
  --allow-fixture-approval
```

The existing seed repository must be local below this worktree's ignored
`.agent-work/ree`, with only `README.md` in HEAD. The qualifier clones that commit
into fresh scratch storage. It does not qualify complete Git history preservation.
`--allow-fixture-approval` permits a clearly labelled **synthetic fixture-only**
declaration; it is not authorization to approve a user's arbitrary observations or
disclose them. No model/disclosure permission is enabled by this qualifier.

The tool checks the source-bound CLI/server build receipt, serially builds the
observer with locked/offline Cargo, records eight original public examples, runs the
existing Factory custom-worker path and independently checks correct/wrong candidates.
The scripted worker builds a finite lookup from the selected examples actually
received in its normalized prompt; it never reads the original source. Failed runs
are retained separately. Run subprocess-heavy qualification and regression stages
serially on this host; a deadline failure is not a passing negative control.

## Verification

Current-source local qualification passed at
`.agent-work/ree/runtime-handoff-live-002/qualification.json`: **eight public examples,
48 actual target executions**. The existing Factory scripted worker received the
selected examples in its actual normalized prompt, built a finite lookup and matched
all eight examples. A candidate differing only by extra stdout whitespace was rejected
on all eight, despite unchanged parsed JSON values. No original implementation was
forwarded to the worker.

The final full Python suite passed **350 tests and 393 subtests**, with source inventories
unchanged during testing. Focused new guards passed **34 tests and 16 subtests**. Final
source-bound independent follow-up review and saved-evidence reconciliation passed;
receipts are under `.agent-work/ree/runtime-handoff-dev/`, including `final-gates.json`.
No Rust/Cargo source changed; prior Rust test/lint results are historical, not fresh runs.

The earlier `runtime-handoff-live-001` remains failed after a subprocess deadline, and
the initial full-suite Node-launch timeout failures remain retained. The successful
serial reruns did not relax deadlines or replace the runtime. Cause is not established.
Real examples in this qualifier use exit-zero JSON and empty stderr; nonzero/stderr/
unstable candidate behavior has synthetic guard coverage, not a new real fixture claim.

Synthetic guard tests are not real provider or AI evidence. This qualifier uses an
explicitly scripted, example-derived worker: there is no external model call, automatic
human approval, unseen-holdout correctness or general-equivalence claim. Final evidence
reconciliation, exact paths, remaining gates and next-session instructions are in
[REE-HANDOVER.md](REE-HANDOVER.md).
