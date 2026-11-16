import createClient from 'openapi-fetch';
import type { paths } from './schema.d.ts';
import type { Capabilities, JobDetail, JobsPage, JobsQuery } from './types.ts';
import { decodeCapabilities, decodeJobDetail, decodeJobsPage, validJobId, validStatus } from './decode.ts';

export interface ClientOptions { token: string; fetch?: typeof globalThis.fetch }
export class ApiError extends Error {
  readonly status: number;
  constructor(status: number) {
    super(`Server request failed (HTTP ${status})`);
    this.name = 'ApiError';
    this.status = status;
  }
}

const MAX_BODY_BYTES = 512 * 1024;
async function boundedResponse(response: Response): Promise<Response> {
  if (!response.ok) {
    await response.body?.cancel();
    throw new ApiError(response.status);
  }
  if (!response.headers.get('content-type')?.toLowerCase().startsWith('application/json')) {
    await response.body?.cancel();
    throw new Error('Server did not return JSON');
  }
  const reader = response.body?.getReader();
  if (!reader) throw new Error('Server returned an empty response');
  const chunks: Uint8Array[] = [];
  let total = 0;
  try {
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      total += value.byteLength;
      if (total > MAX_BODY_BYTES) throw new Error('Server response exceeds the console limit');
      chunks.push(value);
    }
  } catch (error) {
    await reader.cancel();
    throw error;
  } finally { reader.releaseLock(); }
  const bytes = new Uint8Array(total);
  let offset = 0;
  for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.byteLength; }
  return new Response(bytes, { status: response.status, headers: { 'Content-Type': 'application/json' } });
}

/** https://openapi-ts.dev/openapi-fetch/ . Bound streams before parsing JSON.
 * Only relative same-origin paths leave this client; no persisted credentials.
 */
export function createConsoleClient(options: ClientOptions) {
  if (!options.token.trim() || options.token.length > 4096 || /[^\x20-\x7e]/.test(options.token)) {
    throw new Error('A nonempty printable access token is required');
  }
  const transport = options.fetch ?? globalThis.fetch;
  // Synthetic base is never dispatched; permits Request construction in Node tests.
  const baseUrl = 'http://console.invalid';
  const client = createClient<paths>({
    baseUrl,
    fetch: async (request: Request) => {
      const url = new URL(request.url);
      if (url.origin !== baseUrl || !url.pathname.startsWith('/api/v1/')) throw new Error('Unsupported console request');
      const response = await transport(url.pathname + url.search, {
        method: 'GET', headers: request.headers, signal: request.signal,
        redirect: 'error', credentials: 'omit', cache: 'no-store',
      });
      return boundedResponse(response);
    },
    headers: { Authorization: 'Bearer ' + options.token },
  });
  const signalFor = (signal?: AbortSignal) => signal
    ? AbortSignal.any([signal, AbortSignal.timeout(15000)]) : AbortSignal.timeout(15000);
  return {
    async capabilities(signal?: AbortSignal): Promise<Capabilities> {
      const { data } = await client.GET('/api/v1/capabilities', { signal: signalFor(signal) });
      return decodeCapabilities(data);
    },
    async jobs(query: JobsQuery = {}, signal?: AbortSignal): Promise<JobsPage> {
      if (query.limit !== undefined && (!Number.isInteger(query.limit) || query.limit < 1 || query.limit > 100)) throw new Error('Invalid page limit');
      if (query.status !== undefined && !validStatus(query.status)) throw new Error('Invalid job status');
      if (query.cursor !== undefined && (!query.cursor || query.cursor.length > 1024)) throw new Error('Invalid page cursor');
      const { data } = await client.GET('/api/v1/console/jobs', { params: { query }, signal: signalFor(signal) });
      return decodeJobsPage(data);
    },
    async job(id: string, signal?: AbortSignal): Promise<JobDetail> {
      if (!validJobId(id)) throw new Error('Invalid job identifier');
      const { data } = await client.GET('/api/v1/console/jobs/{id}', { params: { path: { id } }, signal: signalFor(signal) });
      return decodeJobDetail(data);
    },
  };
}
