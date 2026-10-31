# Frozen task-app final acceptance (C05b)

Status: opt-in implementation under qualification. The committed C05a checker remains the inherited behavior checkpoint; consult `AUTONOMY-QUALITY-SESSION-HANDOFF.md` for the latest completed evidence. Native Rust scheduling, lifecycle, attempt ownership and repair rules are unchanged.

## Scope

This composes the `task-tracker-stdlib-v1` browser/API/SQLite/restart grader with Factory's existing `final_command` clean-export helper. It supports trusted-local Windows x64 Python 3.11 and the explicit matching Playwright browser distribution. It does not qualify model generation, generic framework apps, automatic whole-app repair or hostile-code containment.

- Acceptance configuration v1 remains the existing literal-command/file-pin contract.
- Opt-in v2 requires a pinned runtime manifest on every check and the exact isolated frozen-task launcher form. Arbitrary launchers, module/inline commands and unbound substitutions are unsupported.
- The existing compiler profile is still `python-sqlite-web-v1`; it is not renamed to the grader specialization.

## Declared closure

`scripts/frozen_check_runtime.py` constructs and validates a manifest covering complete trees, including empty directories:

1. A native Python 3.11 installation, including standard library, extension modules and bundled DLLs.
2. A separate controller virtual environment: launcher, `pyvenv.cfg`, every installed SDK/transitive dependency and Playwright's packaged Node/driver assets.
3. The complete explicitly selected browser executable's distribution directory.
4. Factory's `scripts`, `research/factory-bridge` and `research/autonomy` helper trees.

The hash-locked `requirements-grader.lock` records all resolved Python distributions. Admission compares installed distribution names/versions with that lock and exact tree bytes with the manifest. This is not merely a version check or executable hash. Added, missing, edited, linked/reparse or nonregular members refuse; inventories have explicit entry/byte bounds. Hashing is bounded to eight concurrent readers, not model/build parallelism.

The manifest and acceptance configuration must be external to candidate/output ownership. Their literal digests are supplied by the operator; no verifier silently refreshes pins from a suspect candidate. Checks run before output/export, immediately before checker dispatch, after success **or failure**, and again on read-only delivery verification.

**Platform boundary:** Windows version/process architecture is recorded and compared. The OS image, kernel, system DLL closure, firmware, host services and compiler provenance are not frozen. These are declared platform prerequisites. `declared_dependency_closure_frozen:true` describes the enumerated runtime trees; `platform_frozen:false` and the original grader's `dependency_closure_frozen:false` remain explicit. This is neither hermetic execution nor protection against a hostile host/candidate modifying files between checks. Filesystem/network/credential containment is a later milestone.

## Preparation

Use a fresh operator-owned controller environment, never the coding candidate's environment or a global installation:

```text
NATIVE_PYTHON -I -B -m venv --without-pip NEW_ENV
uv pip sync --require-hashes --link-mode copy --python NEW_ENV/Scripts/python.exe requirements-grader.lock
```

Discover the actual native Python installation, not a launcher/reparse alias. The environment's `pyvenv.cfg` home must name that exact non-reparse installation with system site packages disabled. Admission also checks the actual CPython 3.11 base prefix: editing a config file is not proof that an embedded launcher stopped using an alias. The initial uv-created environment retained its alias despite a home edit, so qualification uses a fresh stdlib-created environment instead; no global alias is changed. Select the Playwright-version-matched browser distribution explicitly. A missing runtime/package/browser is prerequisite failure, not a reason to use an unreviewed system browser or change deadlines.

The stdlib-only app has no third-party installation stage: its clean exported files run with the separate native app interpreter and `-S -E -B`. This does not prove clean installation of arbitrary dependency-based applications.

From an operator controller with the repository `scripts` on its import path:

```python
manifest = make_manifest(native_python_root, controller_environment, browser_executable)
# Save with bridge_common.new_json in a fresh external path.
config = acceptance_config(file_pin(manifest_path), frozen_nonce, approved_sqlite_mapping)
# Save config separately; pass its exact digest to the existing finalizer.
```

The configured checker is exactly:

```text
CONTROLLER -I -S -B scripts/task_app_frozen.py
  --runtime MANIFEST --runtime-sha256 DIGEST
  --repo {artifact} --evidence {evidence}/app
  --nonce NONCE --sqlite-mapping APPROVED_JSON
```

The isolated controller adds only its frozen literal `site-packages` directory without processing `.pth`/site hooks. It scrubs Python/Playwright/Node override variables before starting browser/app effects. The normal grader's actionability, browser deadlines and owned-server cleanup remain unchanged.

## Final approval and evidence

Configure native `final_command` to execute `factory_artifact_acceptance.py run --config ... --config-sha256 ... --output NEW_DELIVERY --allow-trusted-local`. Its cwd selects the current native candidate. It clones the exact clean commit without hardlinks, compares working/export files with accepted blobs and runs the mandatory checker.

A successful child exit alone is insufficient: v2 also requires a complete structured passing grade covering all 17 distinct named journeys. Application failure, infrastructure failure and child cleanup uncertainty remain separate in the delivery receipt. Missing/malformed structured output is uncertain, never credited as a detected app defect. A runtime/config/checker drift on a failing check overrides application-defect credit while retaining prior uncertainty.

Native behavior remains unchanged: an ordinary nonzero final-command exit is native **Failed**, even if a nested grader reports unknown effects; native process-execution uncertainty can become **Unknown**. Both block automatic replay. Do not infer native Unknown solely from the helper's `unknown_effect:true`.

Read-only verification remains `factory_artifact_acceptance.py verify --directory DELIVERY`; it launches no app/worker and rechecks pins, complete trees, command/stream/evidence identities and exact source/export identity. It is fresh integrity verification, not another app execution. Native accepted-resume is tested separately; no automatic second supervisor or terminal-workflow restart is added.

## Qualification

`scripts/verify_task_app_final.py` exercises separate authored native workflows, each with its own final hook. Both valid implementations and the eight original defects must reach that hook; a known application failure must match its exact expected check. The authored node writes only an acceptance marker into the pre-authored fixture repository. This proves native final approval/rejection and terminal no-replay, **not AI application generation or model repair**.

The verifier requires a source-bound CLI build receipt, explicit runtime paths and `--allow-trusted-local-fixtures`. A diagnostic `--cases` subset records `complete_registry:false` and cannot qualify the full challenge registry. Every case retains native state, clean export, structured grade, browser traces/screenshots, physical database and process streams. Required source review, consuming regressions and independent readback are separate acceptance gates.
