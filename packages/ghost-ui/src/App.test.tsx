import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { App } from './App';

export const capabilities = {
  schema_version: 1, service: 'ghost-factory', version: '0.1.0', console_mode: 'read_only',
  execution: { enabled: false, max_concurrent: 2, max_queued: 100 },
  features: { jobs: true, job_details: true, workflows: false, history: false, artifacts: false, research: false, inspection: false, submit: false, cancel: false },
};
export const job = {
  id: 'dc5a2b61-0f54-419a-93af-92386d4b68a9', type: 'analysis', status: 'pending',
  created_at: '2026-10-19T08:00:00Z', updated_at: '2026-10-19T08:00:00Z',
  description: '<script>untrusted</script>', description_truncated: false,
};
export function respond(body: unknown, status = 200) {
  return new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } });
}
export function mockServer(handler?: (url: URL) => Response | Promise<Response>) {
  const fetcher = vi.fn(async (input: RequestInfo | URL) => {
    const raw = input instanceof Request ? input.url : String(input);
    const url = new URL(raw, 'http://localhost');
    if (url.pathname.endsWith('/capabilities')) return respond(capabilities);
    return handler ? handler(url) : respond({ jobs: [], next_cursor: null, consistency: 'live' });
  });
  vi.stubGlobal('fetch', fetcher);
  return fetcher;
}
export function connect() {
  fireEvent.change(screen.getByLabelText('Access token'), { target: { value: 'test-token' } });
  fireEvent.click(screen.getByRole('button', { name: 'Connect' }));
}

describe('operator connection', () => {
  it('keeps credentials in memory and opens the empty live jobs view', async () => {
    const fetcher = mockServer();
    render(<App />);
    expect(fetcher).not.toHaveBeenCalled();
    expect(screen.getByRole('button', { name: 'Connect' }).hasAttribute('disabled')).toBe(true);
    connect();
    expect(await screen.findByText('No jobs found')).toBeTruthy();
    expect(screen.getByText(/Scheduler disabled/)).toBeTruthy();
    expect(screen.getByRole('link', { name: 'System' })).toBeTruthy();
    expect(localStorage.length).toBe(0);
    expect(sessionStorage.length).toBe(0);
    expect(screen.queryByDisplayValue('test-token')).toBeNull();
  });

  it('shows loading then jobs as text, filters and follows bounded cursors', async () => {
    let release!: () => void;
    const pending = new Promise<void>((resolve) => { release = resolve; });
    const fetcher = mockServer(async (url) => {
      await pending;
      return respond({ jobs: [job], next_cursor: url.searchParams.has('cursor') ? null : 'opaque-next', consistency: 'live' });
    });
    window.history.replaceState(null, '', '/jobs');
    render(<App />);
    connect();
    expect(await screen.findByText('Loading jobs…')).toBeTruthy();
    release();
    expect(await screen.findByRole('link', { name: job.id })).toBeTruthy();
    expect(screen.getByText(job.description)).toBeTruthy();
    expect(document.querySelector('script')).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Next page' }));
    await screen.findByRole('link', { name: job.id });
    expect(window.location.search).toContain('cursor=opaque-next');
    fireEvent.change(screen.getByLabelText('Job status'), { target: { value: 'failed' } });
    await screen.findByRole('link', { name: job.id });
    expect(window.location.search).toBe('?status=failed');
    expect(fetcher.mock.calls.some(([input]) => String(input).includes('status=failed'))).toBe(true);
    expect(fetcher.mock.calls.every(([input]) => !String(input).includes('test-token'))).toBe(true);
  });
});
