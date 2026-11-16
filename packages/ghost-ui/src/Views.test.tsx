import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { App } from './App';

const caps = { schema_version: 1, service: 'ghost-factory', version: '0.1.0', console_mode: 'read_only', execution: { enabled: false, max_concurrent: 2, max_queued: 100 }, features: { jobs: true, job_details: true, workflows: false, history: false, artifacts: false, research: false, inspection: false, submit: false, cancel: false } };
const record = { id: 'dc5a2b61-0f54-419a-93af-92386d4b68a9', type: 'analysis', status: 'failed', created_at: '2026-10-19T08:00:00Z', updated_at: '2026-10-19T08:01:00Z', description: '<img src=x onerror=alert(1)>', description_truncated: true };
const response = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } });
function server(handler: (url: URL) => Response | Promise<Response>) {
  const fetcher = vi.fn(async (input: RequestInfo | URL) => {
    const url = new URL(input instanceof Request ? input.url : String(input), 'http://localhost');
    return url.pathname.endsWith('/capabilities') ? response(caps) : handler(url);
  });
  vi.stubGlobal('fetch', fetcher);
  return fetcher;
}
function open(path = '/jobs') {
  window.history.replaceState(null, '', path);
  render(<App />);
  fireEvent.change(screen.getByLabelText('Access token'), { target: { value: 'test-token' } });
  fireEvent.click(screen.getByRole('button', { name: 'Connect' }));
}

describe('read-only views', () => {
  it('navigates Overview and System without invented readiness or metrics', async () => {
    server(() => response({ jobs: [], next_cursor: null, consistency: 'live' }));
    open('/');
    expect(await screen.findByRole('heading', { name: 'Overview', level: 1 })).toBeTruthy();
    expect(screen.getByText(/Scheduler disabled/)).toBeTruthy();
    fireEvent.click(screen.getByRole('link', { name: 'System' }));
    expect(await screen.findByRole('heading', { name: 'System', level: 1 })).toBeTruthy();
    expect(screen.getByText('0.1.0')).toBeTruthy();
    expect(screen.getByText('Not reported by this API')).toBeTruthy();
    expect(screen.getByText('Research producer is not registered or qualified for this console.')).toBeTruthy();
    expect(screen.getByText('Workflow service ownership and admission are not yet qualified.')).toBeTruthy();
    expect(screen.queryByRole('button', { name: /submit|cancel job/i })).toBeNull();
  });

  it('searches only the current page, preserves URL state and resets cursor on filtering', async () => {
    const fetcher = server(() => response({ jobs: [record], next_cursor: 'next', consistency: 'live' }));
    open('/jobs?status=failed&cursor=old');
    await screen.findByRole('link', { name: record.id });
    fireEvent.change(screen.getByLabelText('Search this page'), { target: { value: 'no-match' } });
    expect(screen.getByText('No matches on this page')).toBeTruthy();
    expect(screen.queryByRole('link', { name: record.id })).toBeNull();
    expect(window.location.search).toContain('q=no-match');
    fireEvent.change(screen.getByLabelText('Search this page'), { target: { value: '' } });
    fireEvent.change(screen.getByLabelText('Job status'), { target: { value: 'running' } });
    await waitFor(() => expect(fetcher.mock.calls.some(([input]) => String(input).includes('status=running'))).toBe(true));
    expect(window.location.search).toBe('?status=running');
    expect(screen.getByText(/Live page/)).toBeTruthy();
    expect(await screen.findByText(/Last refreshed/)).toBeTruthy();
  });

  it('opens detail deep links and renders bounded backend text without claiming acceptance', async () => {
    server(() => response({ ...record, error: '<script>bad()</script>\nFailure is not proof of cleanup.', error_truncated: true, result_available: true }));
    open(`/jobs/${record.id}`);
    expect(await screen.findByRole('heading', { name: 'Job detail', level: 1 })).toBeTruthy();
    expect(await screen.findByText(record.description)).toBeTruthy();
    expect(screen.getByText(/Failure is not proof of cleanup/)).toBeTruthy();
    expect(screen.getByText(/Result reported available/)).toBeTruthy();
    expect(screen.getByText(/does not establish acceptance/)).toBeTruthy();
    expect(screen.getAllByText(/truncated/i).length).toBeGreaterThan(0);
    expect(document.querySelector('img, script')).toBeNull();
    expect(screen.queryByRole('heading', { name: /artifacts|history|workflow/i })).toBeNull();
  });

  it('shows recoverable job-list errors and refreshes explicitly', async () => {
    let fail = true;
    const fetcher = server(() => fail ? response({ error: 'private backend text' }, 500) : response({ jobs: [], next_cursor: null, consistency: 'live' }));
    open();
    expect(await screen.findByRole('alert')).toBeTruthy();
    expect(screen.queryByText('private backend text')).toBeNull();
    fail = false;
    fireEvent.click(screen.getByRole('button', { name: 'Refresh jobs' }));
    expect(await screen.findByText('No jobs found')).toBeTruthy();
    expect(fetcher.mock.calls.length).toBe(3);
  });

  it('distinguishes missing detail records from connection failure', async () => {
    server(() => response({ error: 'missing' }, 404));
    open(`/jobs/${record.id}`);
    expect(await screen.findByText('Job not found')).toBeTruthy();
    expect(screen.getByRole('link', { name: 'Back to jobs' })).toBeTruthy();
  });

  it('rejects overlong deep-link ids without sending them to the API', async () => {
    const fetcher = server(() => response({}, 500));
    open(`/jobs/${'a'.repeat(4000)}`);
    expect(await screen.findByText('Invalid job identifier')).toBeTruthy();
    expect(fetcher.mock.calls.every(([input]) => !String(input).includes('/console/jobs/'))).toBe(true);
  });

  it('clears records on 401 and requires a fresh in-memory connection', async () => {
    let expired = false;
    server(() => expired ? response({ error: 'rejected' }, 401) : response({ jobs: [record], next_cursor: null, consistency: 'live' }));
    open();
    await screen.findByRole('link', { name: record.id });
    expired = true;
    fireEvent.click(screen.getByRole('button', { name: 'Refresh jobs' }));
    expect(await screen.findByLabelText('Access token')).toBeTruthy();
    expect(screen.queryByText(record.description)).toBeNull();
    expect(screen.getByRole('alert').textContent).toContain('Authorization expired');
    expect(localStorage.length).toBe(0);
    expect(sessionStorage.length).toBe(0);
    expect(window.location.href).not.toContain('test-token');
  });
});
