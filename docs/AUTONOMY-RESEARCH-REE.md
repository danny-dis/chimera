# REE investigations, resource admission and software-context Research

## What is usable

- `scripts/ree_investigate.py`: serial, bounded composition of the existing native REE inspector. Fixed typed queries only; no generic command passthrough or new engine/session service.
- `scripts/ghost_readiness.py`: read-only resource and asset checks. An existing runtime/model file is not qualification; even a caller-supplied passing report is only identity-checked, not adopted as authority.
- `research/software-context/prepare.py` and `scripts/verify_research_software_context.py`: a native Research-compatible software-source evidence retrieval experiment, using the existing registered ranker/evaluator and native study lifecycle.
- Factory whole-artifact admission: see [AUTONOMOUS-SUPERVISION.md](AUTONOMOUS-SUPERVISION.md).

These are composable tools under separate native evidence authorities. This does not introduce an always-on autonomous service, automatically promote a Research finding, route arbitrary private data into models, or authorize publication/deployment.

## REE request and execution

The exact native request sample is in `research/investigation/investigation_contract.py`. It pins the actual native executable, Node executable, REA dispatcher and target, supplies explicit Ghidra/JDK/allowed-root directories, a new external output and at most eight typed queries. Supported operations are overview, literal procedure search, function dossier, instruction listing, xrefs and bounded raw bytes. Selectors remain literal arguments, never shell programs.

Freeze a separate readiness policy with the schema below and its exact tagged SHA-256. Then:

```text
python -B scripts/ree_investigate.py run --request C:/frozen/investigation.json --resource-policy C:/frozen/resources.json --resource-policy-sha256 sha256:<actual-digest> --trusted-local --allow-engine-execution --allow-loopback-ipc
python -B scripts/ree_investigate.py replay --directory C:/retained/investigation
```

The first command actually checks current host resources against that pinned policy before creating output/dispatching, and rechecks before each step. No CLI resource bypass is provided. Tests can inject a clearly identified synthetic capture; that mode claims no real engine/resource qualification.

Execution reserves fresh evidence, persists intent before native dispatch, enforces an aggregate deadline/stream envelope, and preserves failures/unknown effects. There is no automatic retry. A missing terminal seal remains unknown. Replay verifies exact retained byte inventories, target/tool/input pins, command and query bindings and the rederived graph; it never launches an engine, fixes evidence or re-observes historical memory as if it were a past fact.

Only typed provider observations become `observed-reference` edges, retaining flags and JSON pointers. Xref addresses remain `xref-source`, not function identities or caller claims. Neither pseudocode nor finite examples establish general equivalence. Unknown indirect/computed behavior and coverage limits remain explicit.

### Integrity and permission limits

The executable pin alone is not a Cargo source proof. Use the independently checked native build binding when qualifying a consuming checkout. Ghidra/JDK integrity in the request/journal covers explicitly selected native files, **not whole installation trees or REA dependencies**. The underlying native adapter also performs its existing admission. These are cooperative local controls, not authenticated semantic evidence, hostile-program containment, egress isolation or a guarantee that all descendants stopped.

A new live Ghidra investigation must separately pass resource admission, source/tool identity, actual operation outputs and an independent authored oracle. Synthetic protocol fixtures and read-only projection of old qualified reports do not qualify that new live journey. Old reports missing current required authority/confidence fields are refused rather than silently repaired.

Fixed query lists are the current boundary. Discovery-driven selector choice, investigation/session lifecycle parity, static call-target resolution, bounded adaptive graph traversal, broader formats/platforms and unseen behavioral reconstruction remain downstream work.

## Resource policy

```json
{
  "schema_version": 1,
  "purpose": "ree-native",
  "required_available_memory_bytes": 2147483648,
  "required_free_disk_bytes": 1610612736,
  "workspace": "C:/ordinary/workspace",
  "assets": [
    {"role": "engine", "path": "C:/tools/ghidra"},
    {"role": "runtime", "path": "C:/tools/jdk"}
  ],
  "qualification": null
}
```

`purpose` can also be `factory` or `research-model`. File/directory existence is checked at the exact supplied paths, including tools outside PATH. Thresholds must be explicit positive integers; missing resource measurements fail closed. Reports separate file/resource prerequisites from model/native conformance. No model, engine, installation, credential discovery or network request is performed by the readiness checker.

```text
python -B scripts/ghost_readiness.py --request C:/frozen/resources.json
python -B scripts/ghost_readiness.py --request C:/frozen/resources.json --output C:/evidence/new-readiness.json
```

The example envelope is an operator-selected conservative boundary, **not an experimentally established universal hardware minimum**. It is not silently lowered after a failed observation. Adequate free resources still do not make the retained tiny models useful proposers; that requires real protocol/task qualification. A blocked model run has no hosted fallback.

## Research software-context diagnostic

Read `research/software-context/README.md` for exact packet fields and native verification commands. The editable candidates contain only the existing six context-ranking configuration fields. Source bytes/digests, UTF-8 obligation spans, feasible packed evidence, workload amplification, script identity and fixed selection rules are validated before execution. Failed/missing trials never become a winning score.

The supplied packet is a deliberately small **authored engineering diagnostic** covering output-admission, duplicate-JSON and UTF-8 guards with decoys and an absent OAuth question. Its baseline/candidates and labels are not independent scientific truth. The separate no-gain control checks baseline retention. Native reports keep DEFER/adoption-ineligible status; this experiment does not automatically change Factory's worker context or prove coding improvement.

A real Research → Factory efficacy experiment still needs a capable qualified self-hosted open-weight proposer, task-relevant independently reviewed data, disclosed/matched compute, a frozen finalist and unused confirmation tasks. Profile promotion must be explicit and reversible; Factory must independently accept any resulting engineering change.

## Evidence categories

Keep these separate when reporting:

1. Focused helper/admission tests.
2. Actual native Research campaigns and independently recomputed metrics.
3. Deterministic Factory generation/repair and real exported-app runtime checks.
4. Retained previously-qualified Ghidra evidence projected by new code.
5. Fresh live Ghidra investigation qualification (not established merely by the above).
6. Real useful model-backed research/software generation (not established by synthetic fixtures or model asset existence).
