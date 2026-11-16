import { act, fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { App } from './App';

const capabilities = { schema_version: 1, service: 'ghost-factory', version: '0.1.0', console_mode: 'read_only', execution: { enabled: true, max_concurrent: 2, max_queued: 100 }, features: { jobs: true, job_details: true, workflows: false, history: false, artifacts: false, research: false, inspection: false, submit: false, cancel: false } };
const activeJob = { id: 'dc5a2b61-0f54-419a-93af-92386d4b68a9', type: 'analysis', status: 'running', created_at: '2026-10-19T08:00:00Z', updated_at: '2026-10-19T08:00:00Z', description: null, description_truncated: false };
function respond(body: unknown, status = 200) { return new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } }); }
function connect() { fireEvent.change(screen.getByLabelText('Access token'), { target: { value: 'test-token' } }); fireEvent.click(screen.getByRole('button', { name: 'Connect' })); }

it('invalid operator token is a visible error, never an uncaught event exception', async () => {
  const fetcher = vi.fn();
  vi.stubGlobal('fetch', fetcher);
  render(<App />);
  fireEvent.change(screen.getByLabelText('Access token'), { target: { value: 'not-printable-🦀' } });
  fireEvent.click(screen.getByRole('button', { name: 'Connect' }));
  expect(await screen.findByRole('alert')).toHaveProperty('textContent', 'Invalid access token. Use the server-configured printable token.');
  expect(fetcher).not.toHaveBeenCalled();
});

describe('connection and active freshness', () => {
  it('shows capabilities loading and failure without exposing response bodies', async () => {
    let release!: () => void;
    const pending = new Promise<void>(resolve => { release = resolve; });
    vi.stubGlobal('fetch', vi.fn(async () => { await pending; return respond({ error: '<script>private</script>' }, 500); }));
    render(<App />); connect();
    expect(screen.getByText('Checking server readiness…')).toBeTruthy();
    release();
    expect(await screen.findByRole('heading', { name: 'Server unavailable' })).toBeTruthy();
    expect(screen.queryByText('<script>private</script>')).toBeNull();
  });

  it('aborts in-flight reads and hides cached records on disconnect', async () => {
    let signal: AbortSignal | null | undefined;
    vi.stubGlobal('fetch', vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      if (String(input).endsWith('/capabilities')) return respond(capabilities);
      signal = init?.signal;
      return new Promise<Response>(() => {});
    }));
    render(<App />); connect();
    await screen.findByText('Loading jobs…');
    fireEvent.click(screen.getByRole('button', { name: 'Disconnect' }));
    expect(signal?.aborted).toBe(true);
    expect(screen.getByLabelText('Access token')).toBeTruthy();
    expect(screen.queryByText('Loading jobs…')).toBeNull();
  });

  it('polls active records only while visible, stops on terminal status and ignores focus', async () => {
    let calls = 0;
    let terminal = false;
    vi.stubGlobal('fetch', vi.fn(async (input: RequestInfo | URL) => {
      if (String(input).endsWith('/capabilities')) return respond(capabilities);
      calls++;
      return respond({ jobs: [{ ...activeJob, status: terminal ? 'succeeded' : 'running' }], next_cursor: null, consistency: 'live' });
    }));
    render(<App />); connect();
    await screen.findByRole('link', { name: activeJob.id });
    vi.useFakeTimers();
    try {
      Object.defineProperty(document, 'visibilityState', { configurable: true, value: 'hidden' });
      await act(async () => { document.dispatchEvent(new Event('visibilitychange')); });
      await act(async () => { await vi.advanceTimersByTimeAsync(9000); });
      expect(calls).toBe(1);
      Object.defineProperty(document, 'visibilityState', { configurable: true, value: 'visible' });
      await act(async () => { document.dispatchEvent(new Event('visibilitychange')); });
      await act(async () => { await vi.advanceTimersByTimeAsync(3000); });
      expect(calls).toBe(2);
      terminal = true;
      await act(async () => { await vi.advanceTimersByTimeAsync(3000); });
      expect(calls).toBe(3);
      await act(async () => { window.dispatchEvent(new Event('focus')); await vi.advanceTimersByTimeAsync(9000); });
      expect(calls).toBe(3);
    } finally {
      vi.useRealTimers();
      Object.defineProperty(document, 'visibilityState', { configurable: true, value: 'visible' });
    }
  });
});
