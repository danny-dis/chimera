from pathlib import Path
import shutil, subprocess, sys
root = Path('C:/Users/pc/Documents/projects/chimera')
lane = sys.argv[1]
tracked = {
 'core': ['coordinator/agent-tool-loop.ts', 'coordinator/deliberation/engine.ts', 'coordinator/deliberation/types.ts', 'coordinator/duo-executor.ts', 'coordinator/fusion-executor.ts', 'coordinator/path-from-task.ts', 'coordinator/solo-executor.ts', 'coordinator/tool-execution-helper.ts', 'coordinator/trio-executor.ts', 'coordinator/trio-types.ts', 'services/verification-controller.ts', 'session-orchestrator.ts'],
 'parallel': ['agent/worktree-isolation.ts', 'coordinator/coordinator-engine.ts', 'coordinator/sub-agent-spawner.ts', 'coordinator/types.ts'],
}
new = {
 'core': ['__tests__/completion-evidence.test.ts', '__tests__/completion-seam.test.ts', '__tests__/controller-core-boundaries.test.ts', '__tests__/controller-core-fresh-spec.test.ts', '__tests__/reviewer-verdict-validation.test.ts', '__tests__/verification-tool-registration.test.ts', 'coordinator/__tests__/agent-tool-loop-cancellation.test.ts', 'coordinator/__tests__/path-from-task-content.test.ts', 'coordinator/review-verdict.ts', 'memory/__tests__/auto-dream-recurrence.test.ts'],
 'parallel': ['agent/__tests__/worktree-cancellation.real.test.ts', 'coordinator/__tests__/sub-agent-boundaries.test.ts', 'coordinator/__tests__/sub-agent-execution-boundaries.test.ts', 'coordinator/__tests__/sub-agent-limits.test.ts', 'coordinator/__tests__/sub-agent-review.test.ts'],
}
source = root / '.worktrees' / f'daily-{lane}'
prefix = Path('packages/chimera-core/src')
files = [str(prefix / p).replace('\\', '/') for p in tracked[lane]]
patch = subprocess.check_output(['git', '-C', str(source), 'diff', '--binary', '--', *files])
artifact = root / 'research/oct11' / f'resume-import-{lane}.patch'
artifact.write_bytes(patch)
subprocess.run(['git', '-C', str(root), 'apply', '--check', str(artifact)], check=True)
for name in new[lane]:
    target = root / prefix / name
    if target.exists() and target.read_bytes() != (source / prefix / name).read_bytes():
        raise RuntimeError(f'Refusing to overwrite {target}')
if '--apply' in sys.argv:
    subprocess.run(['git', '-C', str(root), 'apply', str(artifact)], check=True)
    for name in new[lane]:
        target = root / prefix / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source / prefix / name, target)
    print('IMPORTED', lane, files + new[lane])
else:
    print('CHECKED', lane, files + new[lane])
