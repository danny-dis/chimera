import type { ReactNode } from 'react';
import type { JobStatus } from '@ghost-factory/api-client';

export function PageHeading({ title, children }: { title: string; children?: ReactNode }) {
  return <div className="page-heading"><div><p className="eyebrow">Factory / {title}</p><h1>{title}</h1>{children && <p className="subhead">{children}</p>}</div></div>;
}
export function Freshness({ timestamp, fetching }: { timestamp: number; fetching: boolean }) {
  return <span className="muted" role="status">{fetching ? 'Refreshing… ' : ''}{timestamp ? <>Last refreshed <time dateTime={new Date(timestamp).toISOString()}>{new Date(timestamp).toLocaleTimeString()}</time></> : 'Not refreshed yet'}</span>;
}
export function Status({ status }: { status: JobStatus }) {
  return <span className={`status status-${status}`}>{status}</span>;
}
export function Timestamp({ value }: { value: string }) {
  return <time dateTime={value} title={value}>{new Date(value).toLocaleString()}</time>;
}
