# Specification intake and requirement preservation

The native Factory slice/workflow parser consumes UTF-8 Markdown. The original file is not rewritten; native acceptance retains its frozen input identity.

## Authoritative sections

Use one `# Spec: Title` and, at most once each:

- `## Goal`
- `## Context`
- `## Acceptance Criteria`
- `## Out of Scope`

Goal and criteria admission remains the responsibility of the existing intake validator. Recognized acceptance items retain the existing plain-text, bullet and unchecked-checkbox forms. Out-of-scope items keep their `OUT OF SCOPE:` prefix in the effective constraints.

Duplicate authoritative sections or title headers are rejected rather than merged into an ambiguous contract. Previously accepted documents containing duplicates need an explicit consolidated version; do not silently rewrite a frozen workflow's inputs to resume it.

## Other content is not silently discarded

Preamble content and unsupported level-two sections, including `## Constraints` and `## Context and constraints`, are retained in context/constraints. Unsupported section headings remain visible alongside their content. This preserves instructions for the worker; it does not infer their semantics, resolve contradictions or automatically author trustworthy acceptance checks.

An unsupported spelling of a mandatory heading does not create a valid goal or criterion section. Existing intake validation still rejects a missing goal or missing criteria.

Fenced Markdown examples using backticks or tildes are retained as context data. Headings inside a fence cannot replace the real title, goal or criterion sections. The matching closing fence must use the same delimiter and at least the opening width; an unclosed fence is rejected rather than allowed to hide later contract structure. Quoted headings remain ordinary content.

## Verification

`crates/ghost-engine/tests/specparse_preservation.rs` covers preamble/unsupported sections, embedded headings, longer fences, ambiguous repeated sections and unclosed fences. Its native slice-runner fixture captures the actual `SliceWorker` request and requires the previously lost instructions to be present in the worker prompt, then checks the retained candidate through ordinary acceptance.

The worker in that regression is deterministic. It proves parser-to-worker requirement transport, not semantic completeness, real-model coding quality or hostile-input isolation.
