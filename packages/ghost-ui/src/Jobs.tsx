import { Link, useSearchParams } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import type { JobStatus, JobSummary } from '@ghost-factory/api-client';
import type { ConsoleClient } from './App';
import { isActive, isUnauthorized, pollDelay, useVisible } from './polling';
import { Freshness, PageHeading, Status, Timestamp } from './presentation';

const statuses: JobStatus[] = ['pending', 'running', 'succeeded', 'failed', 'cancelled'];
export function Jobs({ client, recent = false }: { client: ConsoleClient; recent?: boolean }) {
  const [params, setParams] = useSearchParams();
  const rawStatus = recent ? null : params.get('status');
  const status = statuses.find(value => value === rawStatus);
  const cursor = recent ? undefined : params.get('cursor') || undefined;
  const search = recent ? '' : (params.get('q') || '').slice(0, 200);
  const visible = useVisible();
  const invalid = Boolean(rawStatus && !status) || Boolean(cursor && cursor.length > 1024);
  const jobs = useQuery({
    queryKey: ['jobs', recent ? 10 : 50, status, cursor],
    queryFn: ({ signal }) => client.jobs({ limit: recent ? 10 : 50, ...(status ? { status } : {}), ...(cursor ? { cursor } : {}) }, signal),
    enabled: !invalid,
    refetchIntervalInBackground: false,
    refetchInterval: query => pollDelay(Boolean(query.state.data?.jobs.some((job: JobSummary) => isActive(job.status))), visible,
      query.state.fetchFailureCount || (query.state.status === 'error' ? query.state.errorUpdateCount : 0), isUnauthorized(query.state.error)),
  });
  function changeFilter(value: string) {
    const next = new URLSearchParams();
    if (value) next.set('status', value);
    if (search) next.set('q', search);
    setParams(next);
  }
  function changeSearch(value: string) {
    const next = new URLSearchParams(params);
    if (value) next.set('q', value.slice(0, 200)); else next.delete('q');
    setParams(next, { replace: true });
  }
  const rows = jobs.data?.jobs.filter((job: JobSummary) => [job.id, job.type, job.description ?? ''].some(value => value.toLowerCase().includes(search.toLowerCase()))) ?? [];
  return <>{!recent && <PageHeading title="Jobs">Live scheduler records. Inspection only; status is not acceptance.</PageHeading>}
    <section className="panel" aria-label={recent ? 'Recent jobs' : 'Jobs list'}>
      {recent && <h2 className="section-title">Recent jobs</h2>}
      <div className="toolbar">{!recent && <><label htmlFor="job-status">Job status</label><select id="job-status" value={status ?? ''} onChange={event => changeFilter(event.target.value)}><option value="">All statuses</option>{statuses.map(value => <option key={value} value={value}>{value}</option>)}</select><label htmlFor="job-search">Search this page</label><input id="job-search" type="search" value={search} maxLength={200} onChange={event => changeSearch(event.target.value)} /></>}
        <button disabled={jobs.isFetching || invalid} onClick={() => void jobs.refetch()}>Refresh jobs</button><Freshness timestamp={jobs.dataUpdatedAt} fetching={jobs.isFetching} />
      </div>
      {invalid ? <div className="empty" role="alert"><h2>Invalid jobs filter</h2><p>Use a supported status and a bounded server cursor.</p><Link to="/jobs">Reset filters</Link></div>
        : jobs.isPending ? <div className="empty" role="status" aria-busy="true">Loading jobs…</div>
          : jobs.isError ? <div role="alert" className="error">Unable to load jobs. Check the connection, then refresh. Previously loaded rows are hidden.</div>
            : rows.length ? <JobTable jobs={rows} /> : <div className="empty" role="status"><h2>{search && jobs.data.jobs.length ? 'No matches on this page' : 'No jobs found'}</h2><p>{search ? 'Search applies only to records on this page, not the whole server.' : 'This live page contains no matching records.'}</p></div>}
      <div className="pagination"><p>Live page · up to {recent ? 10 : 50} records. Not a snapshot or a total count.{search && ` Showing ${rows.length} page matches.`}</p><div>
        {!recent && cursor && <button onClick={() => { const next = new URLSearchParams(params); next.delete('cursor'); setParams(next); }}>First page</button>}
        {!recent && <button disabled={!jobs.data?.next_cursor || jobs.isFetching || jobs.isError || jobs.data.next_cursor === cursor} onClick={() => { if (jobs.data?.next_cursor) { const next = new URLSearchParams(params); next.set('cursor', jobs.data.next_cursor); setParams(next); } }}>Next page</button>}
        {recent && <Link to="/jobs">View all jobs</Link>}
      </div></div>
    </section></>;
}

function JobTable({ jobs }: { jobs: JobSummary[] }) {
  return <div className="table-scroll" role="region" aria-label="Jobs table" tabIndex={0}><table><caption>Job records from the current live page</caption><thead><tr><th scope="col">Job / description</th><th scope="col">Type</th><th scope="col">Status</th><th scope="col">Updated</th></tr></thead><tbody>{jobs.map(job => <tr key={job.id}><td><Link className="job-link" to={`/jobs/${encodeURIComponent(job.id)}`}>{job.id}</Link><div className="description">{job.description ?? 'No description provided'}{job.description_truncated && <span className="muted"> (description truncated)</span>}</div></td><td className="raw-text">{job.type}</td><td><Status status={job.status} /></td><td><Timestamp value={job.updated_at} /></td></tr>)}</tbody></table></div>;
}
