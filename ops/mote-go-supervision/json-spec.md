# Spec: strict JSON decoder coding qualification

## Goal
Create ONLY internal/agent/json.go, a small complete reusable strict JSON decoder. This is a tiny actual coding task, not a copy task. The independent evaluator supplies tests. Do not write tests or other files. Emit exactly one write_file JSON object with complete source content, wait for the tool result, then emit complete in a separate response.

## Context
- Existing module is mote, Go1.21, standard library only. New directory internal/agent already exists; json.go does not exist. Write directly. No reconnaissance or missing-file reads. No original MOTE/SDK source, credentials, network calls, shell/process, installs or other file edits.
- package agent. Export DecodeStrict(data []byte, dst any) error. Reject input over1048576 bytes, invalid UTF8, duplicate object keys at EVERY depth including objects inside arrays, empty/malformed input, trailing JSON, and unknown keys in typed destinations. Decode through encoding/json without coercing strings/bools/floats into integers. Valid maps, arrays, nested objects, strings, booleans, null and numeric values are supported for suitable destinations. json.RawMessage destinations remain supported.
- Detect duplicates by token traversal with a per-object key set, recursing through arrays and objects; then decode into dst with DisallowUnknownFields. Ensure EOF in both passes. Bound errors to short generic messages, never embed raw input. Use pure small helpers, no hidden state or side effects. Stay below150lines. No stubs.
- This slice ONLY implements reusable JSON admission for the future Go runtime. No manifest/provider/action/CLI is requested yet. Preserve every baseline byte. Tests/build/29 legacy CLI comparisons run independently after source review.

## Acceptance Criteria
- [ ] Independent duplicate-key, UTF8, bounds, malformed/trailing JSON, unknown-field and integer-type tests pass; all legacy Go tests/vet/build and 29 exact CLI comparisons remain passing.

## Out of Scope
Other files, candidate-authored tests, provider calls, original source, source copying, publication. Return exactly ONE compact write_file action object, not an array or a batch. After that actual write observation, return complete separately.
