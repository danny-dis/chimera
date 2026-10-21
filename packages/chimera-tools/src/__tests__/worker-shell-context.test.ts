import { expect, it } from 'vitest';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { EventStream, SubAgentSpawner } from '@chimera/core';
import { runShellCommandTool } from '../tools/shell.js';
import type { ToolContext } from '../tool-schema.js';

it('gives workers the real workspace and shell contract before an actual command', async () => {
  const root = mkdtempSync(join(tmpdir(), 'chimera-worker-shell-'));
  let started = false;
  let actualOutput = '';
  const provider = { complete: async (messages: Array<{ role: string; content: string }>, options?: Record<string, any>) => {
    if (started) return { content: 'The assigned command completed.' };
    started = true;
    const knowsRoot = messages.some(message => message.role === 'system' && message.content.includes(root));
    const shell = process.platform === 'win32' ? 'cmd.exe' : 'bash';
    const knowsShell = options?.tools?.some((tool: { description: string }) => tool.description.includes(shell));
    return { content: '', toolCalls: [{ id: 'check', name: 'run_shell_command', arguments: {
      command: 'echo VERIFIED', ...(knowsRoot && knowsShell ? {} : { cwd: '/c/guessed/workspace' }),
    } }] };
  } };
  const executor = { execute: async (_name: string, args: Record<string, unknown>, context: unknown) => {
    try {
      const data = await runShellCommandTool.execute(runShellCommandTool.parameters.parse(args), context as ToolContext);
      actualOutput = data.stdout;
      return { success: data.exitCode === 0, data, duration: data.duration };
    } catch (error) {
      return { success: false, error: (error as Error).message, duration: 0 };
    }
  } };
  try {
    const spawner = new SubAgentSpawner(new EventStream(), {}, undefined, { maxRetries: 0 }, { workspaceRoot: root, mode: 'code', toolExecutor: executor });
    const [result] = await spawner.executeAll([{
      id: 'check', description: 'Run the assigned command in the workspace.', dependencies: [], context: '', estimatedTokens: 10,
      provider, tools: [{ name: runShellCommandTool.name, description: runShellCommandTool.description, parameters: { type: 'object' } }],
    }]);
    expect(result.status, result.error).toBe('success');
    expect(actualOutput).toContain('VERIFIED');
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
