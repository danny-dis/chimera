import { execFileSync } from 'node:child_process';
import { readFile, writeFile } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import os from 'node:os';
import openapiTS, { astToString } from 'openapi-typescript';

// One authority: executable Rust DTO export -> OpenAPI -> generated TypeScript.
// https://openapi-ts.dev/node
const root = fileURLToPath(new URL('../../../', import.meta.url));
const env = { ...process.env, CARGO_BUILD_JOBS: '1', CARGO_INCREMENTAL: '0' };
let cargo = process.env.CARGO || 'cargo';
if (process.platform === 'win32' && !process.env.CARGO) {
  const toolchain = path.join(os.homedir(), '.rustup/toolchains/stable-x86_64-pc-windows-gnu/bin');
  if (existsSync(path.join(toolchain, 'cargo.exe'))) {
    cargo = path.join(toolchain, 'cargo.exe');
    env.PATH = toolchain + ';C:/msys64/mingw64/bin;' + env.PATH;
  }
}
const exported = execFileSync(cargo, ['run', '-q', '-p', 'ghost-api', '--locked', '--offline', '--example', 'export_console_schema'], { cwd: root, env, encoding: 'utf8', maxBuffer: 2 * 1024 * 1024 });
const document = JSON.parse(exported);
const schema = JSON.stringify(document, null, 2) + '\n';
const types = astToString(await openapiTS(document));
const outputs = [['../openapi.json', schema], ['../src/schema.d.ts', types]];
for (const [name, text] of outputs) {
  const url = new URL(name, import.meta.url);
  if (process.argv.includes('--check')) {
    if (await readFile(url, 'utf8').catch(() => null) !== text) throw new Error(`Generated contract drift: ${name}`);
  } else { await writeFile(url, text); }
}
console.log(process.argv.includes('--check') ? 'Rust schema and generated client match' : 'Generated client from Rust wire DTOs');
