import { readFile, stat } from 'node:fs/promises';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

if (process.argv.length !== 4) throw new Error('Explicit REA root and retained evidence file required');
const [root, evidenceFile] = process.argv.slice(2);
const metadata = await stat(evidenceFile);
if (!metadata.isFile() || metadata.size > 8 * 1024 * 1024) throw new Error('Evidence exceeds native qualification bound');
const bytes = await readFile(evidenceFile);
if (bytes.length > 8 * 1024 * 1024) throw new Error('Evidence grew beyond qualification bound');
const { parseEvidence } = await import(pathToFileURL(resolve(root, 'dist/domain/evidence.js')).href);
const evidence = parseEvidence(JSON.parse(bytes.toString('utf8')));
console.log(JSON.stringify({ evidence_id: evidence.evidence_id, profile_digest: evidence.analysis_profile?.digest }));
