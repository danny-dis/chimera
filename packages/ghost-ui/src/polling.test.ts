import { describe, expect, it } from 'vitest';
import { pollDelay, queryDefaults } from './polling';

describe('bounded visible polling', () => {
  it('polls active data at three seconds only while visible', () => {
    expect(pollDelay(true, true, 0, false)).toBe(3000);
    expect(pollDelay(true, false, 0, false)).toBe(false);
    expect(pollDelay(false, true, 0, false)).toBe(false);
  });
  it('backs off errors to thirty seconds and never polls unauthorized', () => {
    expect(pollDelay(true, true, 1, false)).toBe(6000);
    expect(pollDelay(true, true, 10, false)).toBe(30000);
    expect(pollDelay(true, true, 1, true)).toBe(false);
    expect(queryDefaults.retry).toBe(false);
    expect(queryDefaults.refetchOnWindowFocus).toBe(false);
    expect(queryDefaults.refetchOnReconnect).toBe(false);
    expect(queryDefaults.gcTime).toBe(0);
  });
});
