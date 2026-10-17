# Ghost Research durable campaign journey

Status: the remaining Windows cooperative-workload engineering gates passed on the source at `1ec6a28`, with exact source/executable reconciliation. This is not full GR-M0, scientific validation, model autonomy or deployment approval. The final section of `docs/GHOST-RESEARCH-HANDOFF.md` records commands, counts, evidence and limits; earlier pending-verification entries are historical.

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

New initialization uses persisted `configure_scheduled`. Store ownership is acquired before content publication. An immutable `.materialization/<study-id>.json` admission journal precedes content writes and survives failed initialization. Initial accounting includes existing store payload, new captured content, conservative snapshot/registry/staging/termination allowances and final-report capacity. Each trial additionally reserves controlled bundle copies, inputs, generated files, captured streams and duplicated artifact evidence. Inventory includes unreferenced files and partial materialization; reservations are not refunded after failure.

Bundle and trial admission leave `max_output_bytes` available for the final report; conclusion charges its actual serialized bytes. Status exposes that maximum as `report_capacity_bytes`, and `disk_accounting` exposes the whole-store inventory and retained reservation. A report's own `reserved_bytes` is the total before its publication; authoritative status includes the report afterward. This is bounded **regular-file payload** accounting for cooperative registered workloads, not a filesystem-allocation quota or protection against a malicious interpreter. Managed exports must be outside the accounted store root; their own bounded destination is separate.

Historical `configure` records retain report-excluded reservation totals (`report_capacity_bytes: 0`); `configure_budgeted` retains its report-inclusive, pre-schedule interpretation. Both remain readable/exportable without claiming new compliance. The runner refuses old Created accounting/scheduling records before Begin. Initialize a separate new study; an eligible immutable completed parent can instead be used for separately acknowledged linked reproduction. Original history is never rewritten to claim the newer guarantee.

## Frozen final phases

Current-policy campaigns freeze one successful, observed selection finalist before non-selection dispatch. The persisted contract binds finalist, dataset, confirmation session identity, exact attempt IDs, roles and order. Paired runs admit confirmation-baseline, confirmation-finalist and finalist reconstruction in that order; non-paired runs admit only finalist reconstruction. Failed or unresolved phases cannot authorize later access, duplicate roles and arbitrary replay digests are rejected, and selection is closed after freezing. Historical event histories do not retroactively acquire this schedule requirement.

## Cancellation lifecycle

Configured current-policy cancellation first persists the strict, fieldless `cancel_requested` campaign event. Status remains `cancelling` while the active owner performs cleanup. New reservations and launch intents are rejected; only failed cleanup observations and conclusion are admitted afterward. An unstarted study can conclude cancellation without Begin. Repeated control requests do not append duplicate events, including concurrent requests whose owner finishes before another caller acquires ownership.

The owner saves actual cleanup observations and a bounded cancellation report, then atomically publishes campaign Conclude followed by legacy terminal Cancel. Unknown effects remain unknown and continue to fence the store after cancellation; neither a request nor a report proves an unconfirmed process stopped. Direct legacy terminal Cancel remains immutable and does not authorize later report or receipt writes. Abrupt owner death is not silently resumed or declared reconciled.

Ranker and evaluator dispatch each acquire the short record lock and hold it through the first poll of the actual subprocess capture future, which performs spawn. Merely constructing an async future is not dispatch admission. A cancellation request that wins this lock prevents that process from starting; a dispatch that wins first is handled by capture cancellation and cleanup.

Prospective current-policy publication additionally reserves 8 KiB of snapshot metadata and three or four event slots for the complete cancellation suffix, depending on whether cleanup is pending. This is separate from final-report artifact bytes. Reopen and historical inspection do not retroactively impose the new admission reserve; the legacy one-slot terminal-cancel contract remains supported. Neither reserve is a total filesystem quota.

For `run` and `reproduce`, catchable signal listeners register before polling execution. Windows Ctrl+C/Ctrl+Break request durable cancellation; the pinned execution future remains alive through cleanup and report publication. On Windows, non-interactive ranker/evaluator workers launch with `CREATE_NO_WINDOW`, without the controller's console: neither console-wide Ctrl+C nor Ctrl+Break may independently kill a worker and race failed-trial finalization against durable cancellation. A separate process group alone is insufficient because it does not disable Ctrl+Break broadcasts. Captured pipes remain available, and the controller retains responsibility for capture cancellation and owned Job Object cleanup. Reproduction targets the new replication ID, never its parent. Linked lineage fields are included before final report publication, so returned, persisted and exported reports agree. The source also installs Unix SIGINT/SIGTERM listeners; Windows-host execution does not establish Unix acceptance.

If a signal wins before execution is first polled, an existing Created study returns its saved cancellation report without starting work. Pre-initialization reproduction instead returns an explicit interrupted acknowledgement: this invocation created or cancelled no study. It does not create a replication merely to cancel it, nor cancel an existing colliding identity. A command that has already begun execution still drains cleanup and returns the saved terminal cancellation report. The deterministic pre-first-poll test barrier is debug-build-only.

Console signals must actually be delivered: an inherited Windows Ctrl+C-ignore flag can suppress Ctrl+C. Closing a console, logoff, shutdown, task-manager termination and power loss do not have a graceful-completion guarantee. Abrupt death retains unresolved-effect fences even when fixture-owned process handles independently prove process exit; the application never treats saved PIDs as recovery kill authority.

## Evidence and decisions

The candidate changes configuration only. Ranker and evaluator are separate real subprocesses with cleared environments, explicit arguments, bounded raw stream sinks and shared owned-process cleanup. Successful exit alone is insufficient: both streams must be complete, all expected query/cohort identities and denominators must reconcile, summary metrics must match per-case observations, and the frozen inputs/configuration/scripts must still match their captured bytes.

The pure comparator applies negative-policy attribution, evidence authority, complete baseline/coverage/identity, full fidelity, fixed objectives and cohort constraints, paired frozen confirmation and fresh reconstruction in order. Incomplete or incomparable evidence is DEFER, never a fabricated winning score. Fixed-corpus fixture ADOPT results remain adoption-ineligible.

Fresh reconstruction recreates experiment files from captured bytes in a new directory; it must not depend on the original benchmark directory remaining present. The interpreter executable is identity-pinned; the complete OS/standard-library environment is not hermetically reconstructed. This limitation is reported rather than marketed as universal reproducibility.

## Acceptance evidence

The live conformance harness is `scripts/verify_research_run.py`. It preserves every command's stdout/stderr, exit code and runtime under a new output directory, plus a reconciled named-check receipt. It exercises the ordinary journey, moved original inputs, separately acknowledged immutable linked replication, independent known-wrong/known-good paired controls, confirmation-reuse refusal and controller interruption boundaries.

Windows console acceptance additionally uses `scripts/verify_research_interrupt.py` for both pre-admission stages and `scripts/verify_research_interrupt_active.py` for active ranker/evaluator, Ctrl+C, controller death and linked-replication cases. Each signal broker owns a private console. The active harness uses the explicitly instrumented `tests/fixtures/interrupt_python.rs` interpreter proxy, with unchanged registered scripts, and acquires live child/descendant handles before signalling. It is an engineering fixture, not a qualified production Python interpreter. `scripts/verify_research_disk.py` checks interrupted initialization, retained journal payload, independent whole-store inventory and export scope against a frozen executable.

Known-good controls are explicitly synthetic fixtures, not manufactured scientific results. The scorer oracle audit has independent hand-labelled cases and deliberately defective scorer mutations; the source-registration gate rejects substituted evaluator implementations.

Current completion logs and command receipts are under `.agent-work/gr-m0-completion/`. A running command, interrupted log, helper self-report or older executable is not a passing acceptance receipt. See the final handoff addendum for the final verified source inventory, exact commands, counts and remaining gates.
