import { expect, it } from 'vitest';
import { SimpleModelRegistry } from '@chimera/providers';
import { EventStream } from '../../event-stream.js';
import type { LLMProvider } from '../../session-orchestrator.js';
import { DuoExecutor } from '../duo-executor.js';

it('gives both planning stages the same minimal runnable-plan contract without extra calls', async () => {
  const requests: Parameters<LLMProvider['complete']>[] = [];
  const answer = 'A complete plan with direct verification commands.';
  const provider: LLMProvider = {
    async complete(...args) { requests.push(args); return { content: answer, usage: { inputTokens: 1, outputTokens: 1 } }; },
  };
  const executor = new DuoExecutor({ readOnly: true, eventStream: new EventStream(), registry: new SimpleModelRegistry() });
  const result = await executor.executeWithAnalysis('Plan a dependency-free CLI; explain implementation and verification. Do not edit files.', {
    modelA: 'writer', modelB: 'reviewer', maxCompletionTokens: 512,
  }, () => provider);

  // Controlled capture proves prompt wiring and budgets, not live plan quality.
  expect(requests).toHaveLength(2);
  for (const [messages, options] of requests) {
    const prompt = messages.map(message => message.content).join('\n');
    expect(prompt).toContain('minimum required implementation and direct verification commands');
    expect(prompt).toContain('omit optional packaging and test scaffolding unless the task requires them');
    expect(prompt).toContain('Prefer subprocess stdout and exit-code checks over replacing runtime globals');
    expect(options?.tools).toBeUndefined();
    expect(options?.maxTokens).toBe(512);
  }
  expect(result.output).toBe(answer);
  expect(result.degraded).toBe(false);
});
