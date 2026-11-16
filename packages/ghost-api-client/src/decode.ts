import type { Capabilities, JobSummary, JobDetail, JobsPage, JobStatus } from './types.ts';

const statuses = new Set(['pending', 'running', 'succeeded', 'failed', 'cancelled']);
export const validJobId = (value: string): boolean => /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(value);
const text = (value: unknown, max: number): value is string => typeof value === 'string' && [...value].length <= max;
const nullableText = (value: unknown, max: number): boolean => value === null || text(value, max);
const record = (value: unknown): value is Record<string, unknown> => value !== null && typeof value === 'object' && !Array.isArray(value);
const date = (value: unknown): boolean => typeof value === 'string' && value.length <= 64 && /^\d{4}-\d{2}-\d{2}T/.test(value) && Number.isFinite(Date.parse(value));
export const validStatus = (value: unknown): value is JobStatus => typeof value === 'string' && statuses.has(value);

function summary(value: unknown): value is JobSummary {
  return record(value) && typeof value.id === 'string' && validJobId(value.id)
    && text(value.type, 64) && validStatus(value.status) && date(value.created_at) && date(value.updated_at)
    && nullableText(value.description, 512) && typeof value.description_truncated === 'boolean';
}

export function decodeCapabilities(value: unknown): Capabilities {
  if (!record(value) || value.schema_version !== 1 || value.service !== 'ghost-factory' || value.console_mode !== 'read_only'
    || !text(value.version, 64) || !record(value.execution) || typeof value.execution.enabled !== 'boolean'
    || !Number.isSafeInteger(value.execution.max_concurrent) || Number(value.execution.max_concurrent) < 1 || Number(value.execution.max_concurrent) > 8
    || !Number.isSafeInteger(value.execution.max_queued) || Number(value.execution.max_queued) < Number(value.execution.max_concurrent)
    || !record(value.features) || value.features.jobs !== true || value.features.job_details !== true
    || ['workflows', 'history', 'artifacts', 'research', 'inspection', 'submit', 'cancel'].some(key => value.features && (value.features as Record<string, unknown>)[key] !== false)) {
    throw new Error('Unsupported or malformed capabilities response');
  }
  return value as unknown as Capabilities;
}

export function decodeJobsPage(value: unknown): JobsPage {
  if (!record(value) || !Array.isArray(value.jobs) || value.jobs.length > 100 || !value.jobs.every(summary)
    || !nullableText(value.next_cursor, 1024) || value.consistency !== 'live'
    || new Set(value.jobs.map(job => job.id)).size !== value.jobs.length) {
    throw new Error('Unsupported or malformed jobs response');
  }
  return value as unknown as JobsPage;
}

export function decodeJobDetail(value: unknown): JobDetail {
  if (!record(value) || !nullableText(value.error, 8192)
    || typeof value.error_truncated !== 'boolean' || typeof value.result_available !== 'boolean' || !summary(value)) {
    throw new Error('Unsupported or malformed job response');
  }
  return value as unknown as JobDetail;
}
