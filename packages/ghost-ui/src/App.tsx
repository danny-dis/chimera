import { useEffect, useRef, useState, type FormEvent } from 'react';
import { BrowserRouter, Link, NavLink, Route, Routes, useLocation } from 'react-router-dom';
import { Jobs } from './Jobs';
import { JobDetailView } from './JobDetail';
import { Overview, System, SchedulerNotice } from './System';
import { queryDefaults, isUnauthorized } from './polling';
import { QueryCache, QueryClient, QueryClientProvider, useQuery } from '@tanstack/react-query';
import { createConsoleClient } from '@ghost-factory/api-client';

export type ConsoleClient = ReturnType<typeof createConsoleClient>;
type Session = { client: ConsoleClient; cache: QueryClient };

export function App() {
  const [session, setSession] = useState<Session | null>(null);
  const current = useRef<Session | null>(null);
  const [message, setMessage] = useState('');
  function disconnect(reason = '') {
    const previous = current.current;
    current.current = null;
    if (previous) {
      void previous.cache.cancelQueries();
      previous.cache.clear();
    }
    setSession(null);
    setMessage(reason);
  }
  useEffect(() => () => {
    void current.current?.cache.cancelQueries();
    current.current?.cache.clear();
    current.current = null;
  }, []);
  function open(token: string) {
    const cache = new QueryClient({
      queryCache: new QueryCache({ onError: (error) => {
        if (current.current?.cache === cache && isUnauthorized(error)) {
          disconnect('Authorization expired or token rejected. Reconnect to continue.');
        }
      } }),
      defaultOptions: { queries: queryDefaults },
    });
    let client: ConsoleClient;
    try { client = createConsoleClient({ token }); }
    catch {
      setMessage('Invalid access token. Use the server-configured printable token.');
      return;
    }
    setMessage('');
    const next = { client, cache };
    current.current = next;
    setSession(next);
  }
  return <BrowserRouter><a className="skip-link" href="#main">Skip to content</a><div className="shell">
    <header className="topbar"><Link className="brand" to="/"><span className="brand-mark" aria-hidden="true">G</span>Ghost Factory</Link><span className="mode">READ ONLY</span>
      {session && <><nav aria-label="Primary"><NavLink to="/" end>Overview</NavLink><NavLink to="/jobs">Jobs</NavLink><NavLink to="/system">System</NavLink></nav><div className="connection"><span>● Session open</span><button onClick={() => disconnect()}>Disconnect</button></div></>}
    </header>
    <main id="main" tabIndex={-1}>{session ? <QueryClientProvider client={session.cache}><Connected client={session.client} /></QueryClientProvider> : <Connection onConnect={open} message={message} />}</main>
  </div></BrowserRouter>;
}

function Connection({ onConnect, message }: { onConnect: (token: string) => void; message: string }) {
  const [hasToken, setHasToken] = useState(false);
  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = event.currentTarget;
    const token = new FormData(form).get('token');
    form.reset();
    setHasToken(false);
    if (typeof token === 'string' && token.trim()) onConnect(token);
  }
  return <div className="connect-layout"><section><p className="eyebrow">Operator console / Release A</p><h1>A clear view of the factory.</h1><p className="subhead">Inspect jobs and server capabilities. No execution controls. No assumptions about what ran.</p><p className="footer">Same-origin connection · Read-only access</p></section>
    <section className="panel connect-form"><h2>Connect to this server</h2>{message && <p role="alert" className="error">{message}</p>}<form onSubmit={submit}><label htmlFor="token">Access token</label><input id="token" name="token" type="password" autoComplete="off" spellCheck={false} autoFocus required aria-describedby="token-help" onChange={(event) => setHasToken(Boolean(event.target.value.trim()))} /><p id="token-help">Held in memory for this connection only. Never stored in the browser or sent to another server.</p><button className="primary" disabled={!hasToken}>Connect</button></form></section></div>;
}

function Connected({ client }: { client: ConsoleClient }) {
  const location = useLocation();
  const heading = useRef<HTMLDivElement>(null);
  useEffect(() => { heading.current?.focus(); }, [location.pathname]);
  const capabilities = useQuery({ queryKey: ['capabilities'], queryFn: ({ signal }) => client.capabilities(signal) });
  if (capabilities.isPending) return <p role="status">Checking server readiness…</p>;
  if (capabilities.isError) return <div role="alert" className="error"><h1>Server unavailable</h1><p>Unable to read server capabilities. Check this server and your connection.</p><button onClick={() => void capabilities.refetch()}>Refresh capabilities</button></div>;
  return <div ref={heading} tabIndex={-1} className="route-content"><SchedulerNotice capabilities={capabilities.data} /><Routes>
    <Route path="/" element={<Overview client={client} capabilities={capabilities.data} />} />
    <Route path="/jobs" element={<Jobs client={client} />} />
    <Route path="/jobs/:id" element={<JobDetailView client={client} />} />
    <Route path="/system" element={<System capabilities={capabilities.data} refreshed={capabilities.dataUpdatedAt} refreshing={capabilities.isFetching} refresh={() => void capabilities.refetch()} />} />
    <Route path="*" element={<><h1>Page not found</h1><Link to="/">Back to Overview</Link></>} />
  </Routes></div>;
}
