import { expect, it } from 'vitest';
import { SimpleModelRegistry } from '@chimera/providers';
import { EventStream } from '../event-stream.js';
import { TrioExecutor } from '../coordinator/trio-executor.js';
import { ResponseSynthesizer, type SynthesisInput } from '../coordinator/response-synthesizer.js';

it('resolves authority from roles regardless of model handles or misleading display IDs', () => {
  for (const ids of [
    ['writer', 'challenger'],
    ['writer:mercury-3', 'challenger:mercury-3'],
    ['reviewer-pretender', 'writer-pretender'],
    ['model-a', 'model-b'],
  ]) {
    const inputs: SynthesisInput[] = [
      { agentId: ids[0], role: 'writer', content: 'do not use caching for performance', confidence: 0.8 },
      { agentId: ids[1], role: 'challenger', content: 'use caching for performance', confidence: 0.6 },
    ];
    const result = new ResponseSynthesizer().synthesize(inputs);
    expect(result.needsUserEscalation).toBe(false);
    expect(result.conflicts).toHaveLength(1);
    expect(result.conflicts[0].resolvedBy).toBe('role_authority');
    expect(result.conflicts[0].resolution).toBe(`Role authority: ${ids[1]} overrides ${ids[0]}`);
    expect(inputs[0].agentId).toBe(ids[0]);
  }
});

it('still escalates contradictory same-role inputs despite different apparent ID authority', () => {
  const result = new ResponseSynthesizer().synthesize([
    { agentId: 'synthesizer-pretender', role: 'writer', content: 'do not use caching for performance', confidence: 0.8 },
    { agentId: 'writer:mercury-3', role: 'writer', content: 'use caching for performance', confidence: 0.6 },
  ]);
  expect(result.needsUserEscalation).toBe(true);
  expect(result.conflicts).toHaveLength(1);
  expect(result.conflicts[0].resolvedBy).toBe('user_escalation');
});

it('keeps same-role contradictions unresolved when an unrelated reviewer reuses a writer ID', () => {
  const result = new ResponseSynthesizer().synthesize([
    { agentId: 'shared', role: 'writer', content: 'do not use caching for performance', confidence: 0.8 },
    { agentId: 'other-writer', role: 'writer', content: 'use caching for performance', confidence: 0.8 },
    { agentId: 'shared', role: 'reviewer', content: 'Independent review.', confidence: 0.9 },
  ]);
  expect(result.needsUserEscalation).toBe(true);
  expect(result.conflicts.find(conflict => conflict.type === 'contradiction')?.resolvedBy).toBe('user_escalation');
});

it('preserves authority through public Trio when writer and reviewer share a model ID', async () => {
  for (const reviewer of ['reviewer', 'shared']) {
    let sharedCalls = 0;
    const executor = new TrioExecutor({ eventStream: new EventStream(), registry: new SimpleModelRegistry(), readOnly: true });
    const result = await executor.executeWithAnalysis('Plan a bounded cache strategy.', {
      writer: 'shared', reviewer, challenger: 'challenger', parallel: false,
    }, model => ({ complete: async () => ({ content:
      model === 'reviewer' || (model === 'shared' && sharedCalls++ > 0)
        ? JSON.stringify({ verdict: 'PASS', confidence: 0.9, findings: [] })
        : model === 'challenger' ? 'use caching for performance' : 'do not use caching for performance',
    }) }));
    expect(result.output).toContain('CHALLENGER OVERRIDES SHARED');
    expect(result.output).not.toContain('SHARED OVERRIDES CHALLENGER');
    expect(result.stages.find(stage => stage.role === 'reviewer')?.verdict).toBe('PASS');
    expect(result.needsUserEscalation).toBe(false);
  }
});
