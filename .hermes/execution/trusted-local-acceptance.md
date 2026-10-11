# Trusted-local execution acceptance

This batch is not a sandbox or an unattended deployment system. It is the first reliable local execution path.

## Required behavior

- A valid specification is checked before durable run state or worker creation.
- Dry-run remains read-only.
- The default no-op runtime cannot report a verified success.
- Unsupported/unconfigured runtimes are rejected, not substituted with no-op.
- Real execution requires explicit acknowledgement that worktrees are not security isolation.
- A configured custom-protocol worker is invoked in a separate Git worktree.
- An operator-supplied verification command is actually executed; missing/blank commands are rejected.
- Nonzero worker exit, missing changes, failing verification and Git failures cannot produce a passing run.
- Repairs are bounded; exhaustion produces a nonzero CLI exit and an inspectable terminal run record.
- Local success preserves an identifiable commit and evidence. Failed work is retained for inspection.
- The execution path never invokes push or GitHub PR creation, even when origin is configured.
- Evidence reports observed test results, not invented per-criterion acceptance.

## Scope limits

- Custom workers implement the documented stdin JSON / stdout NDJSON protocol. Native vendor adapters must not be advertised as implemented when they are not.
- Verification commands are operator-owned trusted code. They must cover the desired requirements; a zero exit status is not proof of unstated requirements.
- Strong secret/filesystem/network isolation, private holdouts, restart reconciliation, multi-job scheduling, live model demonstrations and publication approval are later gates.
- Existing user work, unrelated formatting, credentials and remote branches are preserved.

## Verification record

The implementation report must name the real RED/GREEN commands, workspace test results, remaining baseline failures, independent review result and exercised CLI examples. Fixture workers are labeled fixtures, never evidence of autonomous coding ability.
