import { expect, it } from 'vitest';
import { SimpleModelRegistry } from '@chimera/providers';
import { EventStream } from '../../event-stream.js';
import type { LLMProvider } from '../../session-orchestrator.js';
import { adaptProvider } from '../../provider-adapter.js';
import { SoloExecutor } from '../solo-executor.js';
import { DuoExecutor } from '../duo-executor.js';

it.each(['solo', 'duo'])('gives both %s planning stages concise, failure-sensitive verification guidance', async mode => {
  const requests: Parameters<LLMProvider['complete']>[] = [];
  const task = 'Plan a dependency-free CLI. Explain implementation and verification. Do not edit files.';
  const context = 'Keep the existing public entrypoint.';
  const provider: LLMProvider = { async complete(...args) {
    requests.push(args);
    return { content: 'A complete minimal plan with a subprocess check.', usage: { inputTokens: 1, outputTokens: 1 } };
  } };
  const deps = { readOnly: true, eventStream: new EventStream(), registry: new SimpleModelRegistry() };
  if (mode === 'solo') await new SoloExecutor(deps).executeWithAnalysis(task, {
    model: 'writer', context, maxCompletionTokens: 512,
  }, () => provider);
  else await new DuoExecutor(deps).executeWithAnalysis(task, {
    modelA: 'writer', modelB: 'reviewer', context, maxCompletionTokens: 512,
  }, () => provider);
  expect(requests).toHaveLength(2);
  for (const [messages, options] of requests) {
    const prompt = messages.map(message => message.content).join('\n');
    expect(prompt).toContain('minimum required implementation and direct verification commands');
    expect(prompt).toContain('complete within the output budget');
    expect(prompt).toContain('execFileSync');
    expect(prompt).toContain('including trailing newlines');
    expect(prompt).toContain('Do not use command substitution to prove exit status');
    expect(prompt).toContain('npm unlink --global <package-name>');
    expect(prompt).toContain(task);
    expect(prompt).toContain(context);
    expect(options?.maxTokens).toBe(512);
    expect(options?.tools).toBeUndefined();
  }
  if (mode === 'solo') {
    expect(requests[0][0].at(-1)?.content).toContain('Proposed new files need not exist');
    expect(requests[0][0].at(-1)?.content).not.toContain('Before naming any file path in your answer, confirm it exists on disk');
  }
});

it('still rejects output-limited Solo self-verification without extra calls or a false success', async () => {
  let calls = 0;
  const draft = 'A complete plan and executable verification command.';
  const provider = adaptProvider({ complete: async () => ({
    content: calls++ === 0 ? draft : 'An incomplete revised plan',
    finishReason: calls === 1 ? 'stop' : 'length',
    usage: { inputTokens: 1, outputTokens: 1 },
  }) });
  const executor = new SoloExecutor({ readOnly: true, eventStream: new EventStream(), registry: new SimpleModelRegistry() });
  const result = await executor.executeWithAnalysis('Plan a dependency-free CLI.', {
    model: 'writer', maxCompletionTokens: 512,
  }, () => provider);
  expect(calls).toBe(2);
  expect(result.degraded).toBe(true);
  expect(result.degradationReason).toContain('truncated by its output limit');
  expect(result.output).toBe(draft);
});
