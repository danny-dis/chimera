import { test } from 'node:test';
import assert from 'node:assert/strict';

test('console client exists and reads capabilities with bearer auth on its own origin', async () => {
  const module = await import('../src/client.ts').catch(() => ({}));
  assert.equal(typeof module.createConsoleClient, 'function', 'read-only console client is not implemented');
  const capabilities = { schema_version: 1, service: 'ghost-factory', version: '0.1.0', console_mode: 'read_only', execution: { enabled: false, max_concurrent: 2, max_queued: 16 }, features: { jobs: true, job_details: true, workflows: false, history: false, artifacts: false, research: false, inspection: false, submit: false, cancel: false } };
  const calls = [];
  const client = module.createConsoleClient({ token: 'test-only-token', fetch: async (url, options) => { calls.push([url, options]); return Response.json(capabilities); } });
  assert.deepEqual(await client.capabilities(), capabilities);
  assert.equal(calls[0][0], '/api/v1/capabilities');
  assert.equal(new Headers(calls[0][1].headers).get('Authorization'), 'Bearer test-only-token');
});

const summary = { id: '11111111-1111-4111-8111-111111111111', type: 'verify', status: 'pending', created_at: '2026-10-19T10:00:00Z', updated_at: '2026-10-19T10:00:00Z', description: null, description_truncated: false };
const load = () => import('../src/client.ts');

test('client bounds pages, preserves cursor as data and reads one detail', async () => {
  const { createConsoleClient } = await load();
  const urls = [];
  const detail = { ...summary, error: null, error_truncated: false, result_available: true };
  const client = createConsoleClient({ token: 'fixture', fetch: async (url) => { urls.push(url); return Response.json(String(url).includes('/jobs/') ? detail : { jobs: [summary], next_cursor: 'opaque', consistency: 'live' }); } });
  assert.equal((await client.jobs({ limit: 25, status: 'pending', cursor: 'opaque&status=failed' })).jobs[0].id, summary.id);
  assert.equal(new URL(urls[0], 'http://fixture').searchParams.get('cursor'), 'opaque&status=failed');
  assert.deepEqual(await client.job(summary.id), detail);
  assert.equal(urls[1], '/api/v1/console/jobs/' + summary.id);
});

test('HTTP errors expose status but never echo arbitrary server bodies or credentials', async () => {
  const { createConsoleClient, ApiError } = await load();
  const client = createConsoleClient({ token: 'do-not-leak', fetch: async () => new Response('server-secret do-not-leak', { status: 401 }) });
  await assert.rejects(client.capabilities(), (error) => error instanceof ApiError && error.status === 401 && !error.message.includes('do-not-leak') && !error.message.includes('server-secret'));
});

test('malformed and oversized responses are rejected without becoming valid empty pages', async () => {
  const { createConsoleClient } = await load();
  for (const body of [{ jobs: [], next_cursor: null, consistency: 'snapshot' }, { jobs: [{ ...summary, status: 'invented' }], next_cursor: null, consistency: 'live' }, { jobs: [], next_cursor: 0, consistency: 'live' }]) {
    await assert.rejects(createConsoleClient({ token: 'fixture', fetch: async () => Response.json(body) }).jobs());
  }
  await assert.rejects(createConsoleClient({ token: 'fixture', fetch: async () => new Response('x'.repeat(600_000)) }).jobs());
  await assert.rejects(createConsoleClient({ token: 'fixture', fetch: async () => new Response('{') }).jobs());
});

test('aborts propagate and unsafe client inputs never dispatch', async () => {
  const { createConsoleClient } = await load();
  let calls = 0;
  const client = createConsoleClient({ token: 'fixture', fetch: async (_, options) => { calls++; options.signal?.throwIfAborted(); return Response.json({}); } });
  const controller = new AbortController(); controller.abort();
  await assert.rejects(client.capabilities(controller.signal), { name: 'AbortError' });
  for (const input of ['../private', 'https://evil.invalid', 'x?secret=abc']) await assert.rejects(client.job(input));
  for (const limit of [0, 101, 1.5]) await assert.rejects(client.jobs({ limit }));
  assert.equal(calls, 1);
  assert.throws(() => createConsoleClient({ token: '' }));
});

