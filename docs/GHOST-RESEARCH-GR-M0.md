# Ghost Research durable campaign journey

Status: GR-M0 remains unfinished. This document describes implemented interfaces, not complete milestone acceptance. The final section of `docs/GHOST-RESEARCH-HANDOFF.md` distinguishes the accepted checkpoint at `8d50c8a` from its cancellation continuation, records current verification, and lists the remaining interruption/recovery, frozen phase-schedule and total materialization-accounting gates. A commit alone does not close those gates.

## Boundary

Ghost Research is a standalone trusted-local, config-only CPU research program. It uses the existing Research snapshot reducer, `FileStudyStore`, content-addressed raw artifact store and shared subprocess capture. It does not require the Factory server, a model, GPU, network service or cloud account.

The current intake is deliberately `fixture_conformance`. A successful control comparison is not a discovery, unseen generalization or evidence of better coding quality. Neither ADOPT nor a completed process grants consumer deployment authority. Arbitrary generated code, hostile-code isolation and model-driven proposal generation remain later milestones.

## Commands

Run the built `ghost-research` binary. Native Windows executable paths must be absolute.

```text
ghost-research init --store <store> --study-id <id> --benchmark-root <benchmark> --python <absolute-python.exe>
ghost-research check --manifest <study-plan.json>
ghost-research run --store <store> --study-id <id> --allow-trusted-local
ghost-research status --store <store> --study-id <id>
ghost-research cancel --store <store> --study-id <id>
ghost-research reproduce --store <store> --study-id <id> --replication-id <new-id> --allow-trusted-local
ghost-research export --store <store> --study-id <id> --output <new-export-directory>
```

Legacy `pilot`, `check-candidate` and `capabilities` remain available. `check` validates only; it does not dispatch or initialize a study. `init` captures actual source/data/configuration identities and rejects workload/evaluator scripts that differ from the registered implementation. It never executes a trial. Output destinations use exclusive creation rather than replacing earlier evidence.

For paired confirmation, `init` additionally accepts `--exploration-root` and `--confirmation-root`. Both are required together. Their benchmarks are captured as raw immutable bundle artifacts. The registry rejects overlapping source content, task families or case identities across splits; relabeling a campaign does not restore consumed confirmation data. Do not split the checked-in shared-source synthetic corpus by query name and call that independent confirmation.

## Durable truth

- `<store>/<study-id>.json` is the authoritative versioned event history, with expected-revision updates. Status and reports derive from this history.
- `<store>/artifacts` holds bounded raw bytes by literal SHA-256 digest and length. Artifact references are verified before snapshot publication and on reopen.
- `<store>/runs/<study-id>/<attempt-id>` retains captured config/input/output and per-process stream receipts, including failure paths. Restricted raw streams are not automatically attached to exports.
- `<store>/confirmation-registry/registry.json` records store-wide one-use confirmation reservations and frozen schedules. Reservation consumes a set before exposure. Started or failed confirmation attempts block later access; no refund/relabel/restart bypass is provided.
- One lifetime campaign lock excludes another executor across the store root; short snapshot locks allow cancellation/status while execution owns the campaign.

The runner persists a reservation and launch intent before process execution. Failure to receive a terminal receipt is an unknown effect, not success and not permission to retry. A later `run` never silently resumes an already-started campaign. Unresolved process effects block manual replication too; the program does not kill a guessed PID or claim abrupt-controller-death cleanup.

Campaign wall accounting starts at initialization and includes downtime. Live monotonic deadlines additionally bound active execution. Attempt and evidence reservations are cumulative, include baseline/failure/verification work, and are not refunded after an uncertain interruption. Discretionary selection preserves final-phase capacity. The trusted workload adapter bounds input/cardinality, captured streams and controller-owned artifacts; it does not enforce arbitrary child RAM, CPU, network or filesystem consumption.

New initialization uses the persisted `configure_budgeted` accounting policy. Bundle and trial admission must leave `max_output_bytes` available for the final report; conclusion charges the report's actual serialized bytes. Status exposes that maximum as `report_capacity_bytes`. A report's own `reserved_bytes` is the reservation total before its publication; the authoritative status total includes the charged report afterward. This is evidence accounting, not a complete on-disk materialization quota.

Historical `configure` records retain their original interpretation, including report-excluded reservation totals (`report_capacity_bytes: 0`), and remain readable/exportable. The runner refuses a fresh legacy-accounting record before Begin rather than silently upgrading or executing it. Initialize a separate new study; an eligible immutable completed parent can instead be used for separately acknowledged linked reproduction. Original history is never rewritten to claim the newer accounting guarantee.

## Cancellation lifecycle

Configured current-policy cancellation first persists the strict, fieldless `cancel_requested` campaign event. Status remains `cancelling` while the active owner performs cleanup. New reservations and launch intents are rejected; only failed cleanup observations and conclusion are admitted afterward. An unstarted study can conclude cancellation without Begin. Repeated control requests do not append duplicate events, including concurrent requests whose owner finishes before another caller acquires ownership.

The owner saves actual cleanup observations and a bounded cancellation report, then atomically publishes campaign Conclude followed by legacy terminal Cancel. Unknown effects remain unknown and continue to fence the store after cancellation; neither a request nor a report proves an unconfirmed process stopped. Direct legacy terminal Cancel remains immutable and does not authorize later report or receipt writes. Abrupt owner death is not silently resumed or declared reconciled.

Ranker and evaluator dispatch each acquire the short record lock and hold it through the first poll of the actual subprocess capture future, which performs spawn. Merely constructing an async future is not dispatch admission. A cancellation request that wins this lock prevents that process from starting; a dispatch that wins first is handled by capture cancellation and cleanup.

Prospective current-policy publication additionally reserves 8 KiB of snapshot metadata and three or four event slots for the complete cancellation suffix, depending on whether cleanup is pending. This is separate from final-report artifact bytes. Reopen and historical inspection do not retroactively impose the new admission reserve; the legacy one-slot terminal-cancel contract remains supported. Neither reserve is a total filesystem quota.

## Evidence and decisions

The candidate changes configuration only. Ranker and evaluator are separate real subprocesses with cleared environments, explicit arguments, bounded raw stream sinks and shared owned-process cleanup. Successful exit alone is insufficient: both streams must be complete, all expected query/cohort identities and denominators must reconcile, summary metrics must match per-case observations, and the frozen inputs/configuration/scripts must still match their captured bytes.

The pure comparator applies negative-policy attribution, evidence authority, complete baseline/coverage/identity, full fidelity, fixed objectives and cohort constraints, paired frozen confirmation and fresh reconstruction in order. Incomplete or incomparable evidence is DEFER, never a fabricated winning score. Fixed-corpus fixture ADOPT results remain adoption-ineligible.

Fresh reconstruction recreates experiment files from captured bytes in a new directory; it must not depend on the original benchmark directory remaining present. The interpreter executable is identity-pinned; the complete OS/standard-library environment is not hermetically reconstructed. This limitation is reported rather than marketed as universal reproducibility.

## Acceptance evidence

The live conformance harness is `scripts/verify_research_run.py`. It preserves every command's stdout/stderr, exit code and runtime under a new output directory, plus a reconciled named-check receipt. It exercises the ordinary journey, moved original inputs, separately acknowledged immutable linked replication, independent known-wrong/known-good paired controls, confirmation-reuse refusal and controller interruption boundaries.

Known-good controls are explicitly synthetic fixtures, not manufactured scientific results. The scorer oracle audit has independent hand-labelled cases and deliberately defective scorer mutations; the source-registration gate rejects substituted evaluator implementations.

Current completion logs and command receipts are under `.agent-work/gr-m0-completion/`. A running command, interrupted log, helper self-report or older executable is not a passing acceptance receipt. See the final handoff addendum for the final verified source inventory, exact commands, counts and remaining gates.
