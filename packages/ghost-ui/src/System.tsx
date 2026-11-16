import { Link } from 'react-router-dom';
import type { Capabilities } from '@ghost-factory/api-client';
import type { ConsoleClient } from './App';
import { Jobs } from './Jobs';
import { Freshness, PageHeading } from './presentation';

export function SchedulerNotice({ capabilities }: { capabilities: Capabilities }) {
  return !capabilities.execution.enabled ? <aside className="notice" aria-label="Scheduler state"><p>Scheduler disabled — pending jobs will not execute on this server.</p></aside> : <aside className="notice" aria-label="Scheduler state"><p>Scheduler enabled. Worker availability and readiness are not reported by this API.</p></aside>;
}
export function Overview({ client, capabilities }: { client: ConsoleClient; capabilities: Capabilities }) {
  return <><PageHeading title="Overview">A bounded view of this server. Read-only by design.</PageHeading><section className="panel overview-summary"><h2>Execution is not acceptance</h2><p>Job statuses describe scheduler records. They do not prove final acceptance, safe side effects, worker liveness, or cleanup.</p><p>Server {capabilities.version} · {capabilities.console_mode.replaceAll('_', ' ')} · <Link to="/system">Inspect server capabilities</Link></p></section><Jobs client={client} recent /></>;
}
const featureLabels: Record<string, string> = { jobs: 'Job summaries', job_details: 'Job details', workflows: 'Workflows', history: 'Retained history', artifacts: 'Artifact reads', research: 'Research', inspection: 'Inspection', submit: 'Job submission', cancel: 'Job cancellation' };
const featureReasons: Record<string, string> = {
  workflows: 'Workflow service ownership and admission are not yet qualified.',
  history: 'Retained history cursors and integrity checks are a later release.',
  artifacts: 'Registered artifact authorization and bounded previews are a later release.',
  research: 'Research producer is not registered or qualified for this console.',
  inspection: 'REE requires reviewed branch integration and fresh qualification.',
  submit: 'Read-only release: approved recipes and durable command admission are not enabled.',
  cancel: 'Read-only release: authoritative cancellation controls are not enabled.',
};
export function System({ capabilities, refreshed, refreshing, refresh }: { capabilities: Capabilities; refreshed: number; refreshing: boolean; refresh: () => void }) {
  return <><PageHeading title="System">Reported server configuration. Reachability is not execution readiness.</PageHeading>
    <div className="toolbar system-toolbar"><button onClick={refresh} disabled={refreshing}>Refresh capabilities</button><Freshness timestamp={refreshed} fetching={refreshing} /></div>
    <div className="system-grid"><section className="panel"><h2 className="section-title">Server identity & execution</h2><dl className="facts"><div><dt>Service</dt><dd>{capabilities.service}</dd></div><div><dt>Version</dt><dd>{capabilities.version}</dd></div><div><dt>Schema version</dt><dd>{capabilities.schema_version}</dd></div><div><dt>Console mode</dt><dd>Read only</dd></div><div><dt>Execution</dt><dd>{capabilities.execution.enabled ? 'Enabled' : 'Disabled'}</dd></div><div><dt>Concurrency limit</dt><dd>{capabilities.execution.max_concurrent}</dd></div><div><dt>Queue limit</dt><dd>{capabilities.execution.max_queued}</dd></div><div><dt>Worker readiness</dt><dd>Not reported by this API</dd></div></dl><section className="detail-section"><h2>Trusted-local boundary</h2><p>Host-executed workers and checks are not sandboxed. Read-only browser access does not make execution isolated. Tokens remain in memory for this connection only.</p></section></section>
    <section className="panel"><h2 className="section-title">API capabilities</h2><ul className="feature-list">{Object.entries(capabilities.features).map(([key, supported]) => <li key={key}><div><span>{featureLabels[key] ?? key}</span>{!supported && <p className="muted">{featureReasons[key] ?? 'Unsupported by the current server contract.'}</p>}</div><span className="muted">{supported ? 'Supported' : 'Not exposed'}</span></li>)}</ul><p className="detail-section muted">Unavailable features have no controls or placeholder views. No result, evidence, workflow, or integration state is inferred.</p></section></div>
  </>;
}
