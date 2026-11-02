# Native publication capture — observed integration interface

Static interface observations for the upcoming controller, not a new runtime qualification or source change. The preparer writer owns separate Rust files and the sole Cargo queue.

## Reuse the existing capture path

- `ghost-process/src/lib.rs:14–17` exports `capture`, CaptureReceipt, EvidenceSink, Stream and Termination; `OutputLimits` is at95–107.
- `capture.rs:30–36` accepts a tokio Command, Duration, per-pipe limits, watch cancellation receiver and mutable EvidenceSink. It returns a receipt rather than throwing away failure evidence. The deadline includes pipe draining (`:18–29`); failure cleanup adds bounded reap/drain allowances.
- Use an explicit64KiB stdout cap for the helper result. Set a separately explicit bounded stderr cap. Retain raw bytes and the returned capture receipt before decoding any result. A nonzero exit is still Exited; acceptance must additionally check status success, stream completeness and absence of capture/sink/cleanup errors.
- EvidenceSink writes must be synchronous and bounded. Preserve accepted chunks before returning, including the storage flush required by this controller. Unexpected future drop does not call finish and has no terminal receipt (`receipt.rs:102–120`). Keep Running/Unknown authority conservative instead of promoting partial output.
- Prefer capture over the output convenience wrapper: `CaptureReceipt::into_output` loses failure-specific receipt fields (`receipt.rs:73–99`). File-backed output returns only status/counts on success and preserves partial files on failure; it is not itself the required structured accepted-controller receipt (`file_output.rs:7–11,29–32,50–83`).

## Cleanup claims must match the observed boundary

`CaptureReceipt.cleanup_error` describes failure to kill/reap the direct child (`receipt.rs:49–56`). The existing guard attaches a Windows Job with kill-on-close and closes it after capture (`windows.rs:10–37`, `capture.rs:97–108`, `lib.rs:58–78`). The receipt does NOT expose a separate sampled owned-tree-stopped field. Do not manufacture that stronger observation from exit0 or cleanup_error=None. The helper result's owned_cleanup flag refers to the separately qualified inner controller cleanup, not unlimited outer-process/remote cancellation guarantees.

Exercise outer normal/timeout/overflow/root-exit-with-descendant behavior through the real capture API before controller acceptance and retain actual cleanup evidence. This note identifies an evidence-mapping boundary, not a reproduced process-leak defect or authority to modify ghost-process. If the concrete acceptance contract needs an API extension, reproduce the missing boundary and request a separately scoped minimal change; do not implement another process supervisor.

## Controller obligations unchanged

Use pinned program `-I -B` and script with literal controller-owned request/operation arguments; no shell command. Preserve the qualified profile-location environment metadata needed by trusted publication while excluding coding/provider credentials and inherited overrides. Strictly validate stored original result/readback/qualification pins on accepted resume; never turn local verification into another publication. Keep native internal path containment spelling consistent and wire echoes literal. App acceptance, helper component proof, outer capture proof, actual-controller integration and live GitHub truth remain distinct gates.
