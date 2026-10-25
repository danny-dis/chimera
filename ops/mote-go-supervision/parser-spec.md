# Spec: strict action wire parser

## Goal
Create ONLY internal/agent/actions.go, a PURE action parser. Filesystem execution is a separate downstream files.go task. Package agent, Go standard library, below150lines. Respond with one complete owned write_file action; no coding read/list tools are available.

## Context
- Existing helper DecodeStrict(data []byte, dst any) error performs1MiB limit, UTF8, duplicate keys at every depth, trailing JSON and typed decoding guards. Reuse it; do not duplicate token traversal. No original MOTE/SDK source, credentials, shell/process, filesystem effects, network, new dependencies, baseline changes or candidate-authored tests.
- Define type Action struct with string fields Kind, Path, Content, Summary. Export ParseAction(data []byte) (Action,error). All parser code lives here. Do NOT define FileTools or file execution here.
- Accept ONLY one strict JSON object with exact action-specific keys: {"action":"read_file","path":"relative"}, {"action":"write_file","path":"relative","content":"exact text"}, {"action":"list_dir","path":"."}, {"action":"complete","summary":"text"}. Wire action maps to Kind. Require ALL fields for the selected shape and reject ANY extra fields even if empty. Each value must be an actual JSON string, NOT null/bool/number/array/object. Empty content and summary are valid, empty path is not. Unsupported action names and wrong-case keys are errors.
- Reject empty/nonobject/null input, duplicate/escaped-duplicate keys, bad UTF8, oversized input, markdown, trailing objects and batches. No response repair or prefix extraction. Return zero Action on error. Errors must be short generic constants, never raw input values, body fragments or keys. Suitable approach: DecodeStrict into nonnil map[string]json.RawMessage, validate exact key set based on actual action string, decode each required value as a nonnil *string to reject JSON null. No unsafe casts.
- Private names must use action prefixes to avoid other modules. Existing provider private names include maxResponseBytes/maxCompletionTokens, providerError, buildClient, checkTopLevelJSON; manifest validAuthEnv/validateEndpoint/ValidateDirectory/IsLinked/validateCapabilities; JSON parseValue. Preserve all baseline bytes.

## Acceptance Criteria
- [ ] Independent exact-shape/field/type/duplicate/UTF8/1MiB/framing parser tests and all existing provider/manifest/JSON/legacy tests/vet/build/29 exact CLI comparisons pass with no filesystem execution introduced.

## Out of Scope
FileTools, filesystem operations, provider/runner/CLI, original source, external effects and publication. Produce only this complete pure parser file.
