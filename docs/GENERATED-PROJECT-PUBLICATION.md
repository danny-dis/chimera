# Generated-project GitHub publication policy

User-directed default: every software project produced by Ghost Factory is committed and pushed to the verified Zoey bot GitHub account as part of delivery. This applies to generated projects, not automatic pushes of dirty Factory/Research/REE worktrees or unrelated user repositories.

## Verified account and isolation

- GitHub owner: `zoey-bots`, immutable account ID `292583889`.
- Existing CLI store: `GH_CONFIG_DIR=C:/Users/pc/AppData/Local/GhostFactory/github`.
- Personal default account remains untouched. Unset token override variables in the publication child so personal credentials cannot override the isolated store.
- Verify authenticated `/user` before every remote write. Stop on an identity mismatch or access denial; never switch accounts or fall back silently.
- Credentials belong only in the trusted publication process, never prompts, application code, remote URLs, command arguments, receipts or coding-worker environments.

## Required delivery sequence

1. Preserve failed candidates and acceptance evidence. Do not label an unaccepted candidate as a release.
2. Independently verify the final accepted source/export/commit, exact approved file set and bytes, documented runtime and relevant product checks.
3. Select an existing explicitly intended project repository, otherwise create a collision-free PRIVATE repository under `zoey-bots`. Public visibility requires explicit direction. Never overwrite another project or force-push.
4. Scan the exact outgoing source and staged diff for credentials, private evidence, generated data, caches and scope mistakes. Use explicit file paths, not `git add .`.
5. Have an actual bounded trusted Factory-dispatched publication worker perform repository-local Git init/add/commit/non-force-push. Existing correct project commits can be pushed without empty commits. A fresh source-only history may deliberately exclude Factory/operator/private history while preserving exact accepted project bytes.
6. Read back GitHub repository owner ID, visibility, branch/ref SHA, commit/tree and all approved file bytes before saying published. Keep Git action receipts and distinguish source publication from hosted CI and deployment.
7. Return the actual GitHub URL and commit in the delivery report. Inspect hosted checks when configured; do not claim CI passed when no workflow ran.

## Reuse and limits

The task-tracker exercised this route end-to-end at `https://github.com/zoey-bots/task-tracker-factory-XP` (initially PRIVATE; now PUBLIC following explicit user direction and anonymous API verification), published root commit `420bf8fdecb6007fec9ace791d038e66f867aeaa`. Its 17 original application checks passed; actual Factory performed init/add/commit/push, and independent API/blob/clean-clone readback matched all five accepted source files. Receipts: `.agent-work/autonomy-quality/p12-20261101-233310/{result.json,independent-parent-readback.json}`; whole-controller ownership: `p12-dispatch-20261101-233307/receipt.json`.

Reusable trusted controls are under `.agent-work/autonomy-quality/generated-project-publication-template-v1/`; freeze fresh copies with a new project-specific acceptance proof and byte/blob/tree manifest. Never replay the completed publisher or silently adopt/update an existing target. The present task-app admission driver consumes its qualified 17-check report; another application needs its own approved acceptance adapter, not fabricated task-app evidence. This document and the operator route do not themselves install an automatic native server hook. Each artifact still needs verified acceptance/bot/destination. A final-check failure blocks release publication; work-in-progress publication requires an explicitly labeled candidate/branch policy rather than silently advertising acceptance.

No deployment, paid service, credential change, visibility change of existing repositories, force-push or deletion follows from the default commit/push instruction.
