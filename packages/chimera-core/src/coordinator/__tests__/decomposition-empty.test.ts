import { expect, it, vi } from 'vitest';
import { TaskDecomposer } from '../task-decomposer.js';

it.each(['{}', '{"subTasks":[]}'])('keeps the original task when decomposition yields no executable tasks: %s', async content => {
  const provider = { complete: vi.fn(async () => ({ content })) };
  const result = await new TaskDecomposer(provider).decompose('Add subtraction to the existing calculator.', 'Only change implementation files.');
  expect(result.subTasks).toHaveLength(1);
  expect(result.subTasks[0].description).toBe('Add subtraction to the existing calculator.');
  expect(result.subTasks[0].context).toBe('Only change implementation files.');
  expect(result.subTasks[0].provider).toBe(provider);
  expect(result.subTasks[0].dependencies).toEqual([]);
  expect(provider.complete).toHaveBeenCalledTimes(1);
});
