from pathlib import Path
import shutil, subprocess
root = Path('C:/Users/pc/Documents/projects/chimera')
lanes = {
 'cli': (['packages/chimera-cli/src/' + f for f in ['cli-router.ts','commands/registry.ts','commands/workflow.ts','index.ts']], ['packages/chimera-cli/src/' + f for f in ['help-program.ts','provider-adapter.ts','tool-context.ts','__tests__/controller-cli-boundaries.test.ts','__tests__/provider-adapter-boundaries.test.ts','__tests__/runtime-init-and-goal-budget.test.ts','__tests__/tool-context.test.ts']]),
 'lsp': (['packages/chimera-lsp/src/' + f for f in ['connection.ts','index.ts','lsp-service.ts','types.ts']] + ['packages/chimera-tools/src/lsp-registry.ts','packages/chimera-tools/src/tools/lsp.ts'], ['packages/chimera-lsp/src/__tests__/lsp-contract.test.ts','packages/chimera-lsp/src/__tests__/lsp-high-fixes.test.ts','packages/chimera-tools/src/__tests__/lsp-availability.test.ts','packages/chimera-tools/src/__tests__/lsp-startup-boundary.test.ts','packages/chimera-tools/src/__tests__/lsp-trust.test.ts']),
}
for lane, (tracked, new) in lanes.items():
    source = root / '.worktrees' / f'daily-{lane}'
    patch = root / 'research/oct11' / f'import-{lane}.patch'
    patch.write_bytes(subprocess.check_output(['git','-C',str(source),'diff','--binary','--',*tracked]))
    subprocess.run(['git','-C',str(root),'apply','--check',str(patch)],check=True)
    for name in new:
        target = root / name
        if target.exists() and target.read_bytes() != (source/name).read_bytes():
            raise RuntimeError(f'Refusing overwrite: {target}')
    subprocess.run(['git','-C',str(root),'apply',str(patch)],check=True)
    for name in new:
        target = root / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source/name,target)
    print('IMPORTED',lane,tracked+new)
