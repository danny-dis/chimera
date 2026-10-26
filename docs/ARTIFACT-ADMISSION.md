# Explicit Git export admission

`workflow_artifact.py` is a standalone, opt-in operator check. It addresses a
reproduced Windows export failure: the accepted URL-shortener commit and its
clean clone had identical Git trees, but 23 delivery files had LF/CRLF-only
working-byte differences. Application source bytes matched exactly.

## Run

Use Python 3.11 or later and Git on PATH:

```text
python -B scripts/workflow_artifact.py --source C:/accepted/worktree --artifact C:/export --commit FULL_LOWERCASE_COMMIT_ID --allow-eol README.md --allow-eol requirements.txt --allow-eol .env.example --allow-eol pytest.ini --allow-eol tests/
```

Omit all `--allow-eol` arguments for strict working-byte identity. Arguments are
exact relative paths or directory prefixes ending in `/`. Do not grant `app/`
permission when application byte identity is required. The checker never edits,
normalizes or reconstructs the export. It does not run the application, install
packages or invoke a model.

## Admission contract

- Both HEADs must equal the supplied full object ID; abbreviations, refs,
  uppercase and whitespace-padded values are rejected rather than repaired.
  All inspection disables Git replacement objects so refs/replace cannot
  substitute another accepted tree.
- Both working checkouts must be clean, including visible untracked files.
- Tracked paths, Git object identities and modes must match. Only regular tracked
  files are supported; symlinks and submodules are refused.
- Without a frozen source manifest, each actual file must match its accepted Git
  blob exactly. Only explicit EOL-allowlisted paths may differ from that blob by
  newline representation. Git status alone cannot admit hidden content changes.
- Actual source/export bytes must match, except for EOL-only differences under
  the explicitly allowed paths. EOL eligibility requires valid UTF-8 without
  control characters other than tab/CR/LF. This conservative text policy rejects
  the reproduced non-NUL invalid-UTF-8 binary case; it is not universal file-type
  recognition. Identical binary bytes need no text classification.
- JSON records per-file raw SHA256s, Git blob identities, every checkout-to-
  checkout EOL-only delta and each working-file/accepted-blob EOL representation.
  Exit 0 means identity passed; exit 2 means identity failed or is uncertain.

### Accepted working-byte snapshots

A Git blob does not retain the accepted candidate's working newline format.
When application raw-byte identity must bind to an already-reviewed candidate,
pass `--source-manifest C:/operator/frozen-source-sha256.json`. That file must be
an operator-owned JSON map of EVERY tracked relative path to its original raw
SHA256, frozen outside candidate ownership BEFORE verification. Do not generate
it from the current candidate after a suspected drift.

This explicitly selects the reported `frozen-working-byte-manifest` policy.
Every source byte must match that manifest, and each file must still represent
the accepted blob (exactly or by eligible newline conversion). Application
export bytes remain EXACTLY equal to this pinned source unless explicitly
allowlisted. Thus accepted CRLF app files can remain strict without mistaking
matching hidden newline edits for accepted source. Missing/extra/malformed
manifest entries fail. The manifest is an explicit trusted-local input, not a
signature or hostile-controller authenticity proof.

`runtime_qualified` is always false. Identity does not establish dependency
installation, functional correctness, restart persistence, review approval or
whole-artifact acceptance. Keep the original behavioral tests and execute them
against the exported copy with its own interpreter.

This is trusted-local snapshot verification, not a hostile-process sandbox or
an atomic filesystem snapshot. Keep writers stopped and bind later evidence to
these recorded bytes. Ignored runtime files are outside the tracked inventory.
The caller owns receipt retention and before/after reconciliation.

## Verification

```text
python -B -m unittest discover -s tests/python -p test_workflow_artifact.py -v
```

Tests use real disposable Git repositories and clones, including Windows-style
checkout conversion, strict application paths, hidden matching corruption,
invalid inputs, untracked files and actual command-line exits. The real accepted
URL-shortener export was also checked independently without editing it.

This command is not wired into the Rust workflow or an already-frozen operator
controller. Integrating it into another controller requires that controller's
own review, freeze and consuming acceptance; do not change active inputs.
