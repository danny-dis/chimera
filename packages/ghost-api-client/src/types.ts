import type { components } from './schema.d.ts';
export type Capabilities = components['schemas']['Capabilities'];
export type JobSummary = components['schemas']['JobSummary'];
export type JobDetail = components['schemas']['JobDetail'];
export type JobsPage = components['schemas']['JobsPage'];
export type JobStatus = JobSummary['status'];
export interface JobsQuery { limit?: number; status?: JobStatus; cursor?: string }
