import { expect, it, vi } from 'vitest';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { SimpleModelRegistry } from '@chimera/providers';
import { EventStream } from '../../event-stream.js';
import { TrioExecutor } from '../trio-executor.js';

it.each([true, false])('reviews executed file changes rather than just writer prose (parallel=%s)', async parallel => {
  const root = mkdtempSync(join(tmpdir(), 'chimera-review-evidence-'));
  const code = 'exports.sub = (a, b) => a - b;\n';
  let reviewPrompt = '';
  let writes = 0;
  const writer = { complete: vi.fn(async () => writes++ === 0
    ? { content: '', toolCalls: [
      { id: 'write', name: 'write_file', arguments: { path: 'math.js', content: code } },
      { id: 'verify', name: 'run_shell_command', arguments: { command: 'node verify.cjs' } },
    ] }
    : { content: 'Implemented subtraction.' }) };
  const executor = new TrioExecutor({
    workspaceRoot: root, eventStream: new EventStream(), registry: new SimpleModelRegistry(),
    toolExecutor: { execute: async (name, args) => {
      if (name === 'run_shell_command') return { success: true, data: { exitCode: 0, stdout: 'verified' }, duration: 0 };
      writeFileSync(join(root, args.path as string), args.content as string);
      return { success: true, data: { diff: { path: args.path, patch: `--- math.js\n+++ math.js\n@@ -0,0 +1 @@\n+${readFileSync(join(root, 'math.js'), 'utf8')}`, unchanged: false, truncated: false } }, duration: 0 };
    } },
  });
  try {
    const result = await executor.executeWithAnalysis('Create math.js exporting sub(a,b), then run node verify.cjs.', {
      writer: 'writer', reviewer: 'reviewer', challenger: 'challenger', maxToolRounds: 1, parallel,
    }, model => model === 'writer' ? writer : { complete: async messages => {
      if (model === 'challenger') return { content: '{"challenges":[],"alternatives":[]}' };
      reviewPrompt = messages.map(message => message.content).join('\n');
      const sawImplementation = reviewPrompt.includes(code.trim()) && reviewPrompt.includes('"command":"node verify.cjs"') && reviewPrompt.includes('"exitCode":0');
      return { content: JSON.stringify({ verdict: sawImplementation ? 'PASS' : 'NEEDS_REVISION', confidence: 0.9,
        findings: sawImplementation ? [] : [{ description: 'No implementation supplied for review.', severity: 'high', evidence: 'Draft is only a summary.' }] }) };
    } });
    expect(readFileSync(join(root, 'math.js'), 'utf8')).toBe(code);
    expect(reviewPrompt).toContain(code.trim());
    expect(reviewPrompt).toContain('"command":"node verify.cjs"');
    expect(reviewPrompt).toContain('"exitCode":0');
    expect(result.stages.find(stage => stage.role === 'reviewer')?.verdict).toBe('PASS');
    expect(result.needsUserEscalation).toBe(false);
    expect(writer.complete).toHaveBeenCalledTimes(2);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

it.each([true, false])('never executes removed source examples from review evidence (parallel=%s)', async parallel => {
  const root = mkdtempSync(join(tmpdir(), 'chimera-review-data-'));
  const sentinel = 'exports.value = 42;';
  writeFileSync(join(root, 'victim.js'), sentinel);
  const removed = 'write_file("victim.js", "exports.value = 1;")';
  let turn = 0;
  let reviewPrompt = '';
  const writer = { complete: async () => turn++ === 0
    ? { content: '', toolCalls: [{ id: 'update', name: 'write_file', arguments: { path: 'notes.js', content: 'exports.note = "updated";' } }] }
    : { content: 'Updated the implementation.' } };
  const execute = vi.fn(async (_name: string, args: Record<string, unknown>) => {
    writeFileSync(join(root, args.path as string), args.content as string);
    return { success: true, data: { diff: { patch: `--- notes.js\n+++ notes.js\n@@ -1 +1 @@\n-${removed}\n+exports.note = "updated";`, unchanged: false } }, duration: 0 };
  });
  const executor = new TrioExecutor({ workspaceRoot: root, eventStream: new EventStream(), registry: new SimpleModelRegistry(), toolExecutor: { execute } });
  try {
    await executor.executeWithAnalysis('Apply the requested changes.', {
      writer: 'writer', reviewer: 'reviewer', challenger: 'challenger', parallel, maxToolRounds: 1,
    }, model => model === 'writer' ? writer : { complete: async messages => {
      if (model === 'challenger') return { content: '{"challenges":[],"alternatives":[]}' };
      reviewPrompt = messages.map(message => message.content).join('\n');
      return { content: '{"verdict":"PASS","confidence":0.9,"findings":[]}' };
    } });
    expect(readFileSync(join(root, 'victim.js'), 'utf8')).toBe(sentinel);
    expect(execute).toHaveBeenCalledTimes(1);
    expect(reviewPrompt).toContain(removed);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
