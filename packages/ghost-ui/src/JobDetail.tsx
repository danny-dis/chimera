import { Link, useParams } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import type { ConsoleClient } from './App';
import { Freshness, PageHeading, Status, Timestamp } from './presentation';
import { isActive, isUnauthorized, pollDelay, useVisible } from './polling';

export function JobDetailView({ client }: { client: ConsoleClient }) {
  const { id = '' } = useParams();
  const valid = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id);
  const visible = useVisible();
  const detail = useQuery({
    queryKey: ['job', id], enabled: valid,
    queryFn: ({ signal }) => client.job(id, signal),
    refetchIntervalInBackground: false,
    refetchInterval: query => pollDelay(Boolean(query.state.data && isActive(query.state.data.status)), visible,
      query.state.fetchFailureCount || (query.state.status === 'error' ? query.state.errorUpdateCount : 0), isUnauthorized(query.state.error)),
  });
  const missing = detail.error && 'status' in detail.error && detail.error.status === 404;
  return <><Link className="back" to="/jobs">Back to jobs</Link><PageHeading title="Job detail">Server-reported state, not independent proof of outcome.</PageHeading>
    {!valid ? <div role="alert" className="error">Invalid job identifier</div> : <section className="panel" aria-label="Job detail">
      <div className="toolbar"><button disabled={detail.isFetching} onClick={() => void detail.refetch()}>Refresh job</button><Freshness timestamp={detail.dataUpdatedAt} fetching={detail.isFetching} /></div>
      {detail.isPending ? <div className="empty" role="status" aria-busy="true">Loading job…</div> : detail.isError ? <div role="alert" className="error">{missing ? 'Job not found' : 'Unable to load job. Check the connection, then refresh.'}</div> : <>
        <dl className="facts"><div><dt>Identifier</dt><dd className="raw-text">{detail.data.id}</dd></div><div><dt>Type</dt><dd className="raw-text">{detail.data.type}</dd></div><div><dt>Status</dt><dd><Status status={detail.data.status} /></dd></div><div><dt>Source</dt><dd>This server · same origin</dd></div><div><dt>Created</dt><dd><Timestamp value={detail.data.created_at} /></dd></div><div><dt>Updated</dt><dd><Timestamp value={detail.data.updated_at} /></dd></div></dl>
        <section className="detail-section"><h2>Description</h2><p>{detail.data.description ?? 'No description provided.'}</p>{detail.data.description_truncated && <p className="muted">Description truncated by the server.</p>}</section>
        <section className="detail-section"><h2>Reported outcome</h2><p>A {detail.data.status} record does not establish acceptance, side-effect safety, or completed cleanup. No automatic retry is offered.</p><p>{detail.data.result_available ? 'Result reported available; result contents are not exposed by this read-only API.' : 'No result reported available.'}</p></section>
        <section className="detail-section"><h2>Error report</h2><p>{detail.data.error ?? 'No error text reported. This is not proof that all checks passed.'}</p>{detail.data.error_truncated && <p className="muted">Error text truncated by the server.</p>}</section>
      </>}
    </section>}</>;
}
