from pathlib import Path
import json
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'research/oct11/current-verification'
OUT.mkdir(parents=True, exist_ok=True)
results = []
for package in ['core', 'tools', 'cli', 'tui', 'workflows']:
    start = time.monotonic()
    cwd = ROOT / ('packages/chimera-' + package)
    command = ['node', str(ROOT / 'node_modules/vitest/vitest.mjs'), 'run', '--maxWorkers=1', '--minWorkers=1']
    with (OUT / (package + '.log')).open('w', encoding='utf8') as log:
        result = subprocess.run(command, cwd=cwd, stdout=log, stderr=subprocess.STDOUT)
    record = {'package': package, 'exit_code': result.returncode, 'seconds': round(time.monotonic() - start, 2)}
    results.append(record)
    (OUT / 'results.json').write_text(json.dumps(results, indent=2) + '\n', encoding='utf8')
    print(json.dumps(record), flush=True)
print('VERIFICATION_COMPLETE', flush=True)
raise SystemExit(0 if all(record['exit_code'] == 0 for record in results) else 1)
