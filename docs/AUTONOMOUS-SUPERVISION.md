# Bounded autonomous Factory supervision

## Implemented boundary

Use the existing native `ghost workflow run` for dependencies, isolated coding, bounded repair, ownership, durable state and accepted-checkpoint resume. The additive `scripts/factory_artifact_acceptance.py` is a **final_command**, not another scheduler. It does not invoke a coding model, retry effects, publish, merge or deploy.

Once native coding nodes finish, the final command:

1. Checks the current clean candidate and externally frozen evaluator configuration.
2. Clones a new clean detached export at the exact commit without hardlinks, using command-local `core.autocrlf=false`. It never normalizes existing candidate bytes or changes global Git configuration.
3. Uses the separately qualified export identity checker before executing application checks. Strict application bytes remain the default; explicit EOL exceptions must be justified and frozen before execution.
4. Runs externally pinned independent checks against that export, retaining bounded stdout/stderr, exact commands, exits and uncertainty. Checks run with an evidence directory as cwd; pass `{artifact}` explicitly to the checker. Put databases/logs/installation environments beneath `{evidence}`, not application source.
5. Revalidates candidate/export identity and evaluator/helper bytes after checks. Only all-passing independent checks plus unchanged identity produce `passed:true` and `runtime_qualified:true`.

`runtime_qualified` means **the approved checks passed for this exact artifact**. It is not universal application correctness, hostile-code isolation, model qualification or production deployment. Check contents and sufficient application coverage remain the evaluator owner's responsibility.

## Frozen check configuration

All paths are absolute ordinary local paths. Duplicate JSON keys and malformed pins are refused. The schema is:

```json
{
  "schema_version": 1,
  "allow_eol": [],
  "checks": [{
    "id": "http-and-persistence",
    "argv": ["C:/approved/python.exe", "-I", "-B", "C:/approved/evaluate.py", "--repo", "{artifact}"],
    "pins": [
      {"path":"C:/approved/python.exe","sha256":"sha256:<64 lowercase hex>","byte_len":123},
      {"path":"C:/approved/evaluate.py","sha256":"sha256:<64 lowercase hex>","byte_len":456}
    ],
    "timeout_secs": 120
  }]
}
```

The digest placeholders illustrate format, not valid runnable pins. Generate actual `file_pin` values from the reviewed external files, then freeze the configuration's exact bytes and SHA-256. List every evaluator dependency/input that must stay frozen in `pins`; this is explicit cooperative local provenance, not transitive-import discovery or a signed security boundary. Do not grant candidate ownership over checkers, their dependencies, the configuration or evidence output.

One to sixteen checks are supported. Every executable must be pinned. Python and Node commands additionally require an explicit absolute pinned script; inline code, module execution and opaque interpreter flags are refused. Other absolute file inputs in the argument list must be pinned too. Python supports `-I`, `-B`, `-u`, `-s`, `-S`, `-E`; Node supports `--no-warnings`. Shell command strings/batch launchers are not accepted. Native programs other than these recognized interpreters remain explicit trusted-local executable choices, not arbitrary interpreter discovery or hostile-code containment. Each check has an explicit 1..3600-second deadline. Native Factory's existing final-command ceiling still applies independently; this change does **not** import the separate 4800-second Rust deadline patch. Keep the aggregate final hook within the currently admitted native ceiling or separately qualify that patch.

## Invocation

Set the plan's `final_command` to the equivalent of:

```text
C:/approved/python.exe -B C:/factory/scripts/factory_artifact_acceptance.py run --config C:/frozen/checks.json --config-sha256 sha256:<actual-digest> --output C:/evidence/new-delivery --allow-trusted-local
```

The helper takes the candidate from its native working directory. Output must be new and external/disjoint from candidate and configuration. It remains one-use after failure or interruption. Preserve the native workflow's failed/unknown status and effect markers; a new helper invocation is not permission to bypass those fences.

Later readback launches no app or worker:

```text
C:/approved/python.exe -B C:/factory/scripts/factory_artifact_acceptance.py verify --directory C:/evidence/retained-delivery
```

It reopens retained commands/stream evidence, exact check coverage and frozen inputs, and compares current source/export bytes against the accepted commit. Ordinary nested checker logs are included recursively, bounded to 4096 evidence entries and 128 MiB across process evidence roots. Reparse/symlink and nonregular files are refused; use copied-file environments when retaining an environment here. An inventory admission failure persists a failed, uncertain terminal receipt when the owned output remains writable. Missing terminal results, altered evidence, edited checkers or drifted candidates are refusals. Native `workflow status` alone only reads state; native accepted-resume does not replace this independent delivery readback.

## Source-bound native reuse

`research/autonomy/native_binding.py::verify_native` verifies the original controlled combined Cargo JSON build at its actual producer root, then requires the **complete consuming native inventory** to match that built source exactly. It never rewrites a build receipt, changes its source root or calls a copy a new build. Python helper qualification is separate from native build provenance.

This supports the current isolated checkout without a cold Rust rebuild because no native source changes are required. Any Rust/manifest addition/removal/change invalidates reuse. Native binaries, build log and original source must still be available and unchanged; executable presence or a caller-supplied hash alone is insufficient.

## Runnable end-to-end qualification

```text
python -B scripts/verify_factory_autonomy.py --build-receipt C:/retained/component-build.json --output C:/evidence/new-factory-run --allow-trusted-local-fixtures
```

This actually runs the native Factory workflow with an authored deterministic worker, deliberately seeds an HTTP status defect, requires native bounded repair, then requires the new final hook's clean-export HTTP/restart checks. It verifies accepted-resume does not replay native work and preserves the original repository. It is **not** an AI-generated app or local-model qualification. Existing generated URL-shortener acceptance remains a separate historical real-model demonstration.

## Known open product gates

Natural-language planning/check authoring, generic final-app repair, authenticated policies, full process/egress containment, credential brokering, real-model parallel qualification and publication/deployment remain separate. A final-check failure is retained and blocked rather than automatically re-running potentially effectful checks.
