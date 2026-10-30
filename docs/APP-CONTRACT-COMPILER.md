# Approved app contracts to native workflows (C04a)

This library prepares workflow inputs. It does not plan with a model, author trustworthy graders, select workers, execute checks, schedule jobs or establish application correctness. The existing `ghost workflow run --plan <published-plan>` remains the execution entrypoint.

## Operator journey

1. Preserve the original UTF-8 request bytes.
2. Approve a contract for the `python-sqlite-web-v1` profile: requirements, assumptions and non-goals.
3. Review a task proposal with dependencies, requirement assignments and owned files. Proposals cannot contain execution commands.
4. Supply separate operator bindings: exact contract/proposal SHA-256, per-requirement evaluators/commands, task regression commands and final whole-app command.
5. Call `ghost_engine::workflow::app_contract::compile(original, contract_json, proposal_json, bindings_json)`. Successful output is an immutable `CompiledBundle`.
6. Call `publish_new(&bundle, existing_operator_directory, key, base_commit)`. Native graph/spec/intake/check admission runs before the public plan appears. The result is a path consumable by the existing runner.

No new CLI compilation subcommand is included in this slice. See `crates/ghost-engine/tests/app_contract_support/mod.rs` for complete input bytes and `tests/app_contract.rs` / `tests/app_contract_roundtrip.rs` under the same crate for executable library journeys.

## Input contract

All four inputs must be UTF-8 and contain 1..131072 bytes each. JSON decodes into strict typed structures; unknown and duplicate object fields are rejected, not repaired. Version is integer1. The only supported profile is `python-sqlite-web-v1`; this is an explicit operator-selected constraint, not semantic detection of a request's programming stack.

- Contract: `schema_version`, `profile`, `original_request_sha256`, `title`, `goal`, `requirements[{id,text}]`, `assumptions`, `non_goals`.
- Proposal: `schema_version`, `tasks[{id,goal,depends_on,requirement_ids,owns}]`.
- Bindings: `schema_version`, `contract_sha256`, `proposal_sha256`, `policy_id`, `requirements[{requirement_id,evaluator_id,command}]`, `tasks[{task_id,test_command}]`, `final_command`.

Hashes are 64 lowercase hexadecimal characters over exact input bytes. Whitespace changes in contract/proposal JSON invalidate approval. The compiler does not synthesize new approvals.

Every requirement belongs to exactly one task and exactly one check binding. Every task has at least one requirement and one regression binding; unknown, duplicate or unused references refuse compilation. Requirements number1..256 and tasks1..64. IDs are bounded portable ASCII tokens; title/goal/criterion strings are nonblank, trimmed and single-line. Before adding global requirement IDs, the compiler applies existing native intake to the undecorated approved text, preserving its deliberately limited vague-criterion refusals without claiming semantic grading. Original request data may contain headings, fences and CRLF. It is JSON-escaped into Context and retained unchanged as a separate file. Non-goals are explicitly emitted as out-of-scope data.

Ownership uses relative ASCII file paths or directories ending in `/`. Traversal, `.git`, Windows device/alias names and case-insensitive duplicates or ancestor collisions are rejected. Global disjoint ownership is deliberately stricter than native concurrent-wave overlap admission, including for serial tasks.

## Output and publication boundaries

Each node emits a Markdown spec plus `<spec>.checks.json`. Requirement IDs are preserved in the exact criterion text; native check IDs remain ordered `criterion-1`, `criterion-2`, etc. `mapping.json` relates application requirements to task/local-criterion/evaluator/ownership. Native schema1 manifest fields remain unchanged.

Retained original request, contract, proposal and operator bindings are byte-identical to the submitted inputs. Emitted files are limited to2MiB each and4MiB combined. Native `Plan::load`, spec parsing/intake and `AcceptanceGate::freeze` remain admission authorities.

Publication reserves a stable key lock and an exclusively created backing directory in an existing operator-owned directory. It syncs and reads back input files, then validates a staged manifest and atomically publishes the public `<key>.json` last. Existing targets/backing directories are refused under this cooperative-writer contract; this is not a filesystem-level no-clobber primitive against a hostile writer. Cooperating publishers for the same key serialize; incomplete unpublished backing files may remain after failure or interruption and must not be mistaken for a runnable plan. This is atomic runnable-plan visibility, not atomic directory visibility, hostile-host protection or a power-loss durability guarantee.

Operator commands are trusted-local Bash commands, not a safe command language. This compiler neither freezes referenced checker executables nor protects them from a hostile worker. Independent grader competence, immutable evaluator inputs, real-model app generation, final-app correction and OS containment are separate C05-C10 gates.

## Verification scope

Compiler fixtures establish input refusal, exact native input compatibility and non-executing preparation. Native loading alone is not a Factory generation or accepted application. A real workflow journey and clean-install/browser/API/restart acceptance must be qualified separately for the desired product milestone.

Official implementation references: https://serde.rs/container-attrs.html ; https://doc.rust-lang.org/std/fs/fn.rename.html . Native contracts: `workflow/contract.rs`, `slice/acceptance.rs`; publication primitives: `ghost-storage/src/atomic.rs` and `lock.rs`.
