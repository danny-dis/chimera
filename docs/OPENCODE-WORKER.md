# OpenCode custom worker

The adapter in `examples/workers/opencode_worker.py` implements Factory's existing
trusted-local custom-worker protocol. It does not decide whether generated code
is correct: independent criterion checks and whole-application acceptance remain
Factory responsibilities.

## Configure explicitly

Pass an absolute native executable and an available model. For example, append
these arguments to the documented `ghost workflow run` invocation:

```text
--worker-program C:/path/to/python.exe
--worker-arg=C:/path/to/ghost-factory/examples/workers/opencode_worker.py
--worker-arg=--program
--worker-arg=C:/path/to/opencode.exe
--worker-arg=--model
--worker-arg=provider/model
--allow-trusted-local
```

Pin the model even though the adapter retains its historical default for
compatibility. Provider inventories change; listing a model does not establish
readiness. Probe an actual file action in a disposable workspace and independently
read its exact absolute path before a larger workflow. Do not configure a paid
fallback implicitly. Windows `.cmd` and `.bat` launchers are rejected because
arbitrary prompt text must not pass through a command processor.

The adapter validates that the requested workspace matches its actual directory,
forwards `--dir`, aligns process-local directory hints, and disables snapshots for
the invocation. These measures are not a filesystem or network sandbox. Factory
must supervise the adapter and its descendants and enforce its own deadlines.

## Completion boundary

Worker execution succeeds only when:

- The final step contains nonblank model text.
- That step explicitly finishes with reason `stop`.
- No malformed/nonobject JSON or stream-level error was observed.
- The child exits zero and no subsequent unfinished activity invalidates the stop.

Intermediate prose, a length-limited reply, or an earlier step's text is not
completion. Recoverable tool failures may be followed by successful work; a
stream-level error is sticky. The emitted final event still says that Factory
verification is required. It is never an application PASS.

## Progress and privacy

Progress messages retain fixed step names, allowlisted tool/status names, and
validated nonnegative integer input/output/reasoning counters when supplied.
Missing counters remain missing, not zero usage or zero billing. These values are
provider observations, not an accounting attestation.

Adapter stdout does not relay raw prompts, tool arguments/results, model text,
arbitrary usage fields, or private error bodies. Child stderr remains inherited;
this stdout policy is not a guarantee about provider logging, credentials,
external configuration, or hostile subprocesses.

## Focused regression checks

From the Factory checkout:

```bash
python -B -m unittest discover -s tests/python -p 'test_opencode*.py' -v
```

Mocked stream tests establish the adapter's decisions, not provider availability.
A native subprocess fixture establishes framing at that process boundary, not AI
coding. A real-model file action establishes that action, not whole-app quality.