from pathlib import Path
import subprocess,json,time
root=Path(__file__).resolve().parents[2]
out=root/'research/oct11/publish-verification'
files=['approval-snapshot','controller-authorized-args','controller-tools-spec-gaps','controller-trust-boundary','trust-boundary','tool-executor']
source=['packages/chimera-tools/src/tool-executor.ts','packages/chimera-tools/src/permission/path-restrictions.ts','packages/chimera-tools/src/tools/shell.ts']
commands=[
 ('final-tools-build',['node','node_modules/typescript/bin/tsc','-p','packages/chimera-tools/tsconfig.json']),
 ('final-safety-tests',['node','node_modules/vitest/vitest.mjs','run','--root','packages/chimera-tools',*[f'src/__tests__/{f}.test.ts' for f in files],'--pool=forks','--maxWorkers=1','--minWorkers=1']),
 ('final-tools-lint',['node','node_modules/eslint/bin/eslint.js',*source,*[f'packages/chimera-tools/src/__tests__/{f}.test.ts' for f in files if f!='tool-executor']]),
 ('final-built-smoke',['node','research/oct11/built-tools-smoke.cjs']),
 ('final-cli-help',['node','packages/chimera-cli/dist/index.js','--help'])
]
results=[]
for name,cmd in commands:
 start=time.monotonic()
 with (out/(name+'.log')).open('w',encoding='utf8') as log:
  try: code=subprocess.run(cmd,cwd=root,stdout=log,stderr=subprocess.STDOUT,timeout=900).returncode
  except subprocess.TimeoutExpired: code=124
 results.append(dict(name=name,exit_code=code,seconds=round(time.monotonic()-start,2),command=cmd))
 (out/'final-results.json').write_text(json.dumps(results,indent=2)+'\n',encoding='utf8')
 print(json.dumps(results[-1]),flush=True)
