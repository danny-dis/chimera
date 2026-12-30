import { describe, expect, it } from 'vitest';
import { SimpleModelRegistry } from '@chimera/providers';
import { EventStream } from '../../event-stream.js';
import type { LLMProvider } from '../../session-orchestrator.js';
import { DuoExecutor } from '../duo-executor.js';

// Controlled providers check the active prompt contract, not live answer quality.
describe('Duo final-answer contract', () => {
  it.each([
    'Plan a Node.js CLI that prints hello; explain implementation and verification. Do not edit any files.',
    'Review this code for bugs: function divide(a,b){return a*b;}.',
    'Hello, how are you?',
  ])('asks the final responder to answer the original task: %s', async (task) => {
    const draft = 'Draft response with a correction to incorporate.';
    const answer = 'The complete corrected response to the original task.';
    const reviewerRequests: Parameters<LLMProvider['complete']>[] = [];
    let writerCalls = 0;
    const writer: LLMProvider = { async complete() { writerCalls++; return { content: draft }; } };
    const reviewer: LLMProvider = {
      async complete(...args) { reviewerRequests.push(args); return { content: answer }; },
    };
    const executor = new DuoExecutor({ eventStream: new EventStream(), registry: new SimpleModelRegistry() });
    const result = await executor.executeWithAnalysis(task, {
      modelA: 'writer', modelB: 'reviewer', maxCompletionTokens: 512, forceInvocation: true,
    }, id => id === 'writer' ? writer : reviewer);

    expect(writerCalls).toBe(1);
    expect(reviewerRequests).toHaveLength(1);
    const [messages, options] = reviewerRequests[0];
    const prompt = messages.map(message => message.content).join('\n');
    expect(prompt).toContain('Return the complete response to TASK');
    expect(prompt).toContain('not commentary about the DRAFT');
    expect(prompt).toContain('Keep the response concise and complete within the output budget');
    expect(prompt).toContain(task);
    expect(prompt).toContain(draft);
    expect(prompt).not.toContain('Default to PASS');
    expect(options?.tools).toBeUndefined();
    expect(options?.maxTokens).toBe(512);
    expect(result.output).toBe(answer);
    expect(result.sources).toHaveLength(2);
  });
});
