# Ghost Factory read-only console

React 19 / strict TypeScript / TanStack Query / React Router. All network reads go through `@ghost-factory/api-client`; no remote base URL, persisted credentials, mutation controls, result viewers, or sample-data fallbacks.

## Commands (after the parent workspace install)

- `pnpm --filter @ghost-factory/ui test`
- `pnpm --filter @ghost-factory/ui typecheck`
- `pnpm --filter @ghost-factory/ui build`

Serve the generated `dist` using the parent-managed Rust static-hosting boundary, not the Vite development server. Production CSP permits only same-origin scripts, styles and connections; Vite HMR injects development styles and is not the production acceptance target.

## Design contract

Gray engineering canvas, cyan navigation accents, semantic status colors, compact tabular jobs, explicit read-only identity. Light/dark follows the operating-system preference. Overview (`/`), Jobs (`/jobs`), detail (`/jobs/:id`), and System (`/system`) are same-origin deep links. Narrow layouts retain a keyboard-focusable horizontally scrollable semantic table. No metric cards or invented analytics. Token is entered into an unpersisted password field and discarded on connection; only the client closure retains it for the current session. Disconnect and unauthorized responses abort reads and destroy that session and its QueryClient.

Jobs filters (`status`), opaque cursors (`cursor`), and current-page search (`q`, limited to 200 characters) are URL state. Search is deliberately not a server-wide search. Each navigation replaces the previous page rather than appending retained pages. The list requests at most 50 records; Overview requests 10. First-page navigation drops the cursor; changing status resets it. Live pagination is not snapshot consistency or a global count.

Only pending/running records poll, every three seconds while the document is visible. Poll errors back off to at most 30 seconds; 401 disconnects immediately. Terminal data does not poll. HTTP auto-retries, focus refresh, reconnect refresh, and background polling are disabled; manual refresh remains available. Inactive query `gcTime` is zero, keeping page/detail caches bounded. On errors, stale rows/details are hidden rather than presented as current.

Detail exposes only the backend's summary, timestamps, description, bounded error text, truncation flags, and result-availability flag. No result contents, workflow history, evidence, cleanup verdict, or acceptance is inferred. System distinguishes scheduler enablement from unreported worker readiness.

## Framework references

- Query cancellation: https://tanstack.com/query/latest/docs/framework/react/guides/query-cancellation — forward AbortSignal into the generated client.
- Query retry/polling options: https://tanstack.com/query/latest/docs/framework/react/reference/useQuery — retries and focus-triggered fetch disabled; active-data intervals back off on errors and pause when hidden.
- Browser routing: https://reactrouter.com/api/declarative-routers/BrowserRouter — URL-addressable Jobs, detail and System routes.
- Component state: https://react.dev/reference/react/useState — only connection/UI state lives locally; remote state belongs to QueryClient.

Browser acceptance (real Rust server, keyboard, mobile layout and axe) is parent-owned. Mock fetch is used only by the unit integration suite.
