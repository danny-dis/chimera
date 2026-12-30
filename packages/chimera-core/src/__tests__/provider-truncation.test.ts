import { expect, it, vi } from 'vitest';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { SimpleModelRegistry } from '@chimera/providers';
import { adaptProvider } from '../provider-adapter.js';
import { EventStream } from '../event-stream.js';
import { DuoExecutor } from '../coordinator/duo-executor.js';

const usage = { inputTokens: 2, outputTokens: 3 };

it.each(['length', 'max_tokens', 'MAX_TOKENS'])('rejects output-limit completion before exposing content or tools: %s', async finishReason => {
  const provider = { complete: vi.fn().mockResolvedValue({
    content: 'Incomplete answer with an apparently usable tool call.', finishReason, usage,
    toolCalls: [{ id: 'write', name: 'write_file', arguments: '{"path":"result.js","content":"partial"}' }],
  }) };
  await expect(adaptProvider(provider).complete([])).rejects.toThrow('truncated');
  expect(provider.complete).toHaveBeenCalledTimes(1);
});

it.each(['stop', 'end_turn', 'STOP', 'tool_calls', undefined])('preserves completed and legacy responses: %s', async finishReason => {
  const provider = { complete: vi.fn().mockResolvedValue({
    content: 'Complete answer.', finishReason, usage,
    toolCalls: [{ id: 'read', name: 'read_file', arguments: '{"path":"input.js"}' }],
  }) };
  const result = await adaptProvider(provider).complete([]);
  expect(result.content).toBe('Complete answer.');
  expect(result.usage).toEqual(usage);
  expect(result.toolCalls).toEqual([{ id: 'read', name: 'read_file', arguments: { path: 'input.js' } }]);
  expect(provider.complete).toHaveBeenCalledTimes(1);
});

it.each(['length', 'stop'])('admits only complete provider tool batches through the actual Duo executor: %s', async finishReason => {
  const root = mkdtempSync(join(tmpdir(), 'chimera-provider-limit-'));
  const code = 'exports.answer = 42;\n';
  let first = true;
  const provider = { complete: vi.fn(async () => {
    if (!first) return { content: 'The requested implementation is complete.', finishReason: 'stop', usage };
    first = false;
    return { content: '', finishReason, usage, toolCalls: [{ id: 'write', name: 'write_file', arguments: JSON.stringify({ path: 'result.js', content: code }) }] };
  }) };
  const execute = vi.fn(async (_name: string, args: Record<string, unknown>) => {
    expect(args.path).toBe('result.js');
    writeFileSync(join(root, 'result.js'), args.content as string);
    return { success: true, data: { path: 'result.js' }, duration: 0 };
  });
  const executor = new DuoExecutor({ workspaceRoot: root, eventStream: new EventStream(), registry: new SimpleModelRegistry(),
    toolExecutor: { execute }, toolRegistry: { getAll: () => [{ name: 'write_file', description: 'Write', parameters: {} }] },
  });
  try {
    const result = await executor.executeWithAnalysis('Create result.js exporting answer = 42.', {
      modelA: 'writer', modelB: 'reviewer', maxToolRounds: 1,
    }, () => adaptProvider(provider));
    if (finishReason === 'length') {
      expect(result.degraded).toBe(true);
      expect(result.degradationReason).toContain('truncated');
      expect(execute).not.toHaveBeenCalled();
      expect(provider.complete).toHaveBeenCalledTimes(1);
      expect(existsSync(join(root, 'result.js'))).toBe(false);
    } else {
      expect(result.degraded).toBe(false);
      expect(result.needsUserEscalation).toBe(false);
      expect(readFileSync(join(root, 'result.js'), 'utf8')).toBe(code);
      expect(execute).toHaveBeenCalledTimes(1);
      expect(provider.complete).toHaveBeenCalledTimes(3);
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
