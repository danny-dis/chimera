import { expect, it, vi } from 'vitest';
import { SubAgentSpawner } from '../sub-agent-spawner.js';
import { EventStream } from '../../event-stream.js';

it.each([['code', 'success', '../unrelated/node.exe'], ['code', 'error', 'math.js'], ['review', 'error', '../unrelated/node.exe'], ['ask', 'error', '../unrelated/node.exe']] as const)(
  'keeps rejected read probes visible without poisoning completed coding work (%s, %s, %s)', async (mode, status, path) => {
    const denied = path.startsWith('..') ? 'Path escapes workspace root: unrelated/node.exe' : 'Permission denied for math.js';
    const complete = vi.fn()
      .mockResolvedValueOnce({ content: '', toolCalls: [{ id: 'probe', name: 'read_file', arguments: { path } }] })
      .mockResolvedValueOnce({ content: '', toolCalls: [{ id: 'check', name: 'run_shell_command', arguments: { command: 'node verify.cjs' } }] })
      .mockResolvedValue({ content: 'The assigned verification passed.' });
    const execute = vi.fn(async (name: string) => name === 'read_file'
      ? { success: false, error: denied, duration: 0 }
      : { success: true, data: { exitCode: 0, stdout: 'verified' }, duration: 0 });
    const spawner = new SubAgentSpawner(new EventStream(), {}, undefined, { maxRetries: 0 }, {
      toolExecutor: { execute }, workspaceRoot: process.cwd(), mode,
    });
    const [result] = await spawner.executeAll([{
      id: 'verify', description: 'Run the assigned verification.', context: '', dependencies: [], estimatedTokens: 10,
      provider: { complete }, tools: ['read_file', 'run_shell_command'].map(name => ({ name, description: name, parameters: { type: 'object' } })),
    }]);
    expect(result.status).toBe(status);
    expect(execute).toHaveBeenCalledTimes(2);
    expect(complete.mock.calls[1][0].some((message: { role: string; content: string }) => message.role === 'tool' && message.content.includes(denied))).toBe(true);
    if (status === 'error') expect(result.error).toContain(denied);
  },
);

it('a validated full-file rewrite supersedes all rejected payloads for that file', async () => {
  const complete = vi.fn();
  for (const content of ['rejected-one', 'rejected-two', 'complete replacement']) {
    complete.mockResolvedValueOnce({ content: '', toolCalls: [{ id: content, name: 'write_file', arguments: { path: 'mathops.js', content } }] });
  }
  complete.mockResolvedValue({ content: 'The assigned file is complete.' });
  const execute = vi.fn(async (_name: string, args: Record<string, unknown>) => args.content === 'complete replacement'
    ? { success: true, data: { path: 'mathops.js' }, duration: 0 }
    : { success: false, error: 'Refusing truncated write', duration: 0 });
  const spawner = new SubAgentSpawner(new EventStream(), {}, undefined, { maxRetries: 0 }, {
    toolExecutor: { execute }, workspaceRoot: process.cwd(), mode: 'code',
  });
  const [result] = await spawner.executeAll([{
    id: 'write', description: 'Write the assigned file.', context: '', dependencies: [], estimatedTokens: 10,
    provider: { complete }, tools: [{ name: 'write_file', description: 'Write', parameters: { type: 'object' } }],
  }]);
  expect(result.status, result.error).toBe('success');
  expect(execute).toHaveBeenCalledTimes(3);
});

it.each([false, true])('a nonzero shell exit stays fatal unless the same command passes (retry: %s)', async retry => {
  const complete = vi.fn().mockResolvedValueOnce({ content: '', toolCalls: [{ id: 'failed', name: 'run_shell_command', arguments: { command: 'node verify.cjs' } }] });
  complete.mockResolvedValueOnce({ content: '', toolCalls: [{ id: 'next', name: 'run_shell_command', arguments: { command: retry ? 'node verify.cjs' : 'echo unrelated' } }] });
  complete.mockResolvedValue({ content: 'All done.' });
  let attempt = 0;
  const execute = vi.fn(async () => ({ success: true, data: { exitCode: attempt++ === 0 ? 1 : 0, stderr: 'check failed' }, duration: 0 }));
  const spawner = new SubAgentSpawner(new EventStream(), {}, undefined, { maxRetries: 0 }, {
    toolExecutor: { execute }, workspaceRoot: process.cwd(), mode: 'code',
  });
  const [result] = await spawner.executeAll([{
    id: 'verify', description: 'Run the assigned verification.', context: '', dependencies: [], estimatedTokens: 10,
    provider: { complete }, tools: [{ name: 'run_shell_command', description: 'Run', parameters: { type: 'object' } }],
  }]);
  expect(result.status).toBe(retry ? 'success' : 'error');
});
