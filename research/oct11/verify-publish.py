from pathlib import Path
import subprocess, json, time

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'research/oct11/publish-verification'
OUT.mkdir(parents=True, exist_ok=True)
NODE = 'node'
VITEST = str(ROOT / 'node_modules/vitest/vitest.mjs')
TSC = str(ROOT / 'node_modules/typescript/bin/tsc')
results = []

def run(name, command, cwd=ROOT, timeout=1800):
    start = time.monotonic()
    with (OUT / (name + '.log')).open('w', encoding='utf8') as log:
        try:
            result = subprocess.run(command, cwd=cwd, stdout=log, stderr=subprocess.STDOUT, timeout=timeout)
            code = result.returncode
        except subprocess.TimeoutExpired:
            code = 124
            log.write('\nVERIFICATION COMMAND TIMEOUT\n')
    record = dict(name=name, exit_code=code, seconds=round(time.monotonic()-start, 2), command=command, cwd=str(cwd))
    results.append(record)
    (OUT / 'results.json').write_text(json.dumps(results, indent=2)+'\n', encoding='utf8')
    print(json.dumps(record), flush=True)


def tests(name, lane, package, files):
    run(name, [NODE, VITEST, 'run', '--root', 'packages/'+package, *files, '--pool=forks', '--maxWorkers=1', '--minWorkers=1'], ROOT / '.worktrees' / lane)

run('root-tools-full', [NODE, VITEST, 'run', '--root', 'packages/chimera-tools', '--pool=forks', '--maxWorkers=1', '--minWorkers=1'])
run('root-fresh-build', [NODE, str(ROOT/'node_modules/turbo/bin/turbo'), 'run', 'build', '--force', '--concurrency=1'])
run('root-built-smoke', [NODE, 'research/oct11/built-tools-smoke.cjs'])
run('root-cli-help', [NODE, 'packages/chimera-cli/dist/index.js', '--help'])
tests('parallel', 'daily-parallel', 'chimera-core', [
    'src/coordinator/__tests__/sub-agent-review.test.ts',
    'src/coordinator/__tests__/sub-agent-boundaries.test.ts',
    'src/coordinator/__tests__/sub-agent-execution-boundaries.test.ts',
    'src/coordinator/__tests__/sub-agent-limits.test.ts',
    'src/agent/__tests__/worktree-isolation.test.ts',
    'src/agent/__tests__/worktree-isolation.real.test.ts',
    'src/agent/__tests__/worktree-cancellation.real.test.ts'])
run('parallel-tsc', [NODE,TSC,'-p','packages/chimera-core/tsconfig.json','--noEmit'], ROOT/'.worktrees/daily-parallel')
tests('core', 'daily-core', 'chimera-core', [
    'src/__tests__/verification-tool-registration.test.ts',
    'src/__tests__/completion-evidence.test.ts',
    'src/__tests__/completion-seam.test.ts',
    'src/__tests__/controller-core-fresh-spec.test.ts',
    'src/__tests__/controller-core-boundaries.test.ts',
    'src/__tests__/reviewer-verdict-validation.test.ts'])
run('core-tsc',[NODE,TSC,'-p','packages/chimera-core/tsconfig.json','--noEmit'],ROOT/'.worktrees/daily-core')
run('core-real-shell',[NODE,'research/oct11/completion-real-shell.cjs'])
tests('cli','daily-cli','chimera-cli',[
    'src/__tests__/provider-adapter-boundaries.test.ts',
    'src/__tests__/controller-cli-boundaries.test.ts',
    'src/__tests__/goal-command.test.ts',
    'src/commands/registry-goal.test.ts'])
run('cli-tsc',[NODE,TSC,'-p','packages/chimera-cli/tsconfig.json','--noEmit'],ROOT/'.worktrees/daily-cli')
run('lsp-live',[NODE,VITEST,'run','--config','research/oct11/cross-lsp.vitest.config.ts',
    'src/__tests__/lsp-startup-boundary.test.ts','src/__tests__/lsp-tool.test.ts',
    'src/__tests__/lsp-trust.test.ts','src/__tests__/lsp-availability.test.ts'],ROOT/'.worktrees/daily-lsp')
run('lsp-build',[NODE,TSC,'-p','packages/chimera-lsp/tsconfig.json'],ROOT/'.worktrees/daily-lsp')
run('lsp-consumer-tsc',[NODE,TSC,'-p','research/oct11/cross-lsp.tsconfig.json','--noEmit'],ROOT/'.worktrees/daily-lsp')
print('VERIFICATION_COMPLETE', flush=True)
