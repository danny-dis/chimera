# REE public behavioral discovery — finite proposal lane

## Purpose and boundary

This additive lane observes an explicitly authorized **trusted-local JavaScript CLI** on a small public input set. It derives **unapproved, input-specific proposed requirements** from retained executions, instead of requiring an operator to write expected outputs or behavioral statements first.

It is not general reverse engineering. Probe inputs are still operator-selected. It does not infer a general algorithm, prove that the original behavior is correct, approve a contract, run a builder, call a model, or replace REA inspection. REA static evidence and this runtime-observation record have different schemas and authority. A source-module location is not used as proof of runtime behavior.

## Workflow

1. Select a trusted local source directory, a relative entry script, an explicit Node executable and an input-only public manifest. Pin the exact source inventory and manifest bytes before execution.
2. Run the separate `ghost-ree-observe` command. Every probe is executed twice in a fresh process through the existing shared process supervisor. Exact stdout, stderr and numeric exit codes are retained. Both matching runs and changing runs remain observations, not correctness verdicts.
3. Independently reread the pinned receipt, original manifest and every exact capture with `scripts/ree_behavior_proposals.py`.
4. Generate a finite proposal only when both exit codes and both output streams match. A changing result is recorded as unknown. The original may have defects; reproducing an observation is not endorsing it.
5. Stop at proposals in this collector. A separate [runtime handoff](REE-RUNTIME-HANDOFF.md) now provides pinned operator selection/approval, optional separately permitted disclosure and exact candidate checking. The collector itself still cannot approve or invoke a builder/model, and runtime evidence is never relabelled as REA static evidence.

The existing static CLI/API and AI reconstruction commands are unchanged. `default-run = "ghost-ree"` preserves the old `cargo run -p ghost-ree` selection after adding a second binary.

## Public input manifest

```json
{
  "schema": "ghost-ree-public-probes-v1",
  "visibility": "public-discovery",
  "probes": [
    {"id": "overlap", "input": {"intervals": [[2, 5], [4, 7]]}}
  ]
}
```

There are no expected values, authored behavior statements or references to protected scenarios in this manifest. `public-discovery` is an explicit operator declaration, not automatic privacy detection. Keep proprietary inputs and holdouts out of this lane. Nothing is transmitted externally.

The checked-in example is `examples/ree/behavior-discovery/probes.json`. The qualifier uses the existing independently authored interval program, **not its contract or protected scenario inventory**.

## Commands

The qualifier runs a controlled, serial, locked/offline build of the observer and exercises the real programs. Supply a fresh output beneath the existing ignored `.agent-work/ree` directory:

```bash
python scripts/verify_ree_behavior_discovery.py \
  --node C:/Users/pc/bin/node.exe \
  --output C:/Users/pc/Documents/projects/ghost-reverse-engineering/.agent-work/ree/behavior-live-001 \
  --trusted-local-execution
```

Direct observation requires explicit lowercase SHA-256 pins. `<SOURCE_INVENTORY_SHA256>` is the existing `ghost_ree::reconstruction::source_digest` inventory hash, **not just the entry-file hash**:

```bash
cargo run -p ghost-ree --bin ghost-ree-observe --locked --offline -- \
  --node C:/path/to/node.exe \
  --source-root C:/path/to/trusted-source \
  --entry main.cjs \
  --probes C:/path/to/public-probes.json \
  --probes-sha256 <EXACT_MANIFEST_SHA256> \
  --source-sha256 <SOURCE_INVENTORY_SHA256> \
  --output C:/path/to/existing-parent/new-observation \
  --trusted-local-execution
```

Derive the proposal document without rerunning the original:

```bash
python scripts/ree_behavior_proposals.py \
  --observations C:/path/to/observation \
  --receipt-sha256 <EXACT_RECEIPT_SHA256>
```

The proposal JSON is written to stdout. Preserve it together with the observation directory. It uses `ghost-ree-behavior-proposals-v1`, not the approved-obligations schema, and cannot be presented as an approved reconstruction handoff.

## Evidence and resource bounds

The observer retains `receipt.json`, an exact `probe-manifest.json` copy, and fixed index/repeat stdout/stderr files. Admission is bounded and rejects invalid authorization, pins, manifest fields, paths and collisions before creating output or spawning the target. Source inventory includes empty directories. Target execution uses argument arrays, a cleared environment, a fixed Node heap limit and the existing owned-process supervisor; there is no shell concatenation or alternate process runner.

The first profile is deliberately narrow: at most 16 public probes, two executions each, 4 KiB per serialized input, a 64 KiB manifest, 64 KiB stdout and 8 KiB stderr per invocation. Probe JSON rejects duplicate keys, unknown manifest fields, fractional/exponent-number notation and numbers outside the JavaScript-safe integer range. Booleans remain distinct from numbers. Per-invocation deadlines interrupt owned process capture; the total deadline is an elapsed **acceptance** deadline checked around synchronous inventory, hashing and publication work, not a hard interruptible filesystem deadline. See the actual receipt for effective bounds.

A nonzero target exit is an observable result, not a collector success/failure synonym. Timeout, capture overflow, unresolved process status or input-identity changes must not produce a complete accepted observation record. Only complete integrity-checked captures are admitted by the proposal reader. The reader independently checks repeatability and does not trust a receipt's `stable` flag alone.

## Verification status

The current Python regression completed with **316 tests and 377 subtests passing** (`.agent-work/ree/observation-dev/parent-python-final.log`). Independent source-hash-bound Rust and Python reviews found no remaining scoped blocker; their reports are `rust-review.json` and `python-final-review.json` in that evidence directory. Source review is not live execution acceptance. The initial Rust RED run reproduced unknown-field admission, source empty-directory mutation and probe-manifest mutation defects (7 passed / 3 failed); the fixes are included in the reviewed source.

Final current-source gates passed: **444 Rust workspace tests**, zero failed/ignored; strict `ghost-ree` all-target Clippy (`-D warnings`); and scoped Rust formatting. Logs are `parent-workspace.log` and `parent-clippy.log` in the same evidence directory.

The actual controlled-build/runtime qualification passed at `.agent-work/ree/behavior-live-001/qualification.json`. Eight public probes produced eight unapproved input-specific proposals from sixteen executions; two changing-output executions and two nonzero-exit executions brought the total to **20 target executions**. Changing output produced zero fixed proposals, exit code 7 was retained, and altered raw output was rejected. The qualifier reread all accepted evidence and rechecked source/helper/runtime/binary identities before acceptance. No REA provider or external model was called.

Before committing, `observation-dev/commit-gates.json` reconciled the persisted qualification and subprocess output, all three retained observation sets, exact capture hashes, current workspace build inputs and reviewed Rust/Python file hashes. This is a local trusted-fixture qualification, not general behavior discovery, equivalence or signed execution authentication. Existing AI reconstruction qualification is unchanged and separate.

## What remains after this slice

- Choosing probes automatically and demonstrating useful coverage on unfamiliar programs.
- Inferring general behavioral rules while keeping observations, hypotheses and unknowns distinct.
- Binding approved runtime-backed proposals into the existing handoff and independent protected comparison path, without pretending they are REA normalized static evidence.
- Separately authorized human approval and external-model disclosure.
- Recovering from an AI's own failed first implementation.
- Broader program families, hostile-code confinement, full semantic authentication, crash/power-loss guarantees and matched-input performance optimization.

Rust integration tests use an explicit `GHOST_REE_TEST_NODE` override; configure it to a real supported Node executable on another machine. The Windows fallback is local to this qualification, not runtime discovery or portable CI provisioning. Missing prerequisites must not be reported as passed runtime checks.

The independent Rust review also records optional follow-ups for additional path/quota/CLI-branch tests and explicit Windows alternate-stream entry exclusion. Neither is represented as qualified broader path support.

Two matching runs do not establish determinism. Hashes and local build receipts are not signed execution authentication. Before/after inventories do not detect every transient restored change, metadata modification or concurrent filesystem race. Guarded cleanup is not independent proof that every descendant exited. Timings are observations, not speedup claims.
