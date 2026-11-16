# Reference fixture acceptance scope

**Independently authored evaluator qualification fixture, not Factory/model-generated output or a production application.**

These journeys describe expected behavior; no test execution is claimed here.

## Journeys

- Start the local server with a disposable SQLite path and open its announced address. Both named tables should reflect the API, including an empty database. Create an item with stock 4: total/reserved/available should be 4/0/4. Duplicate names should remain distinct by ID in rows and selection options.
- Try an empty item name, negative stock quantity, and zero reservation quantity. Each should show exactly `Invalid input` in the visible live status region, preserve saved records and form inputs, and allow correction followed by a successful operation.
- Select the created item and reserve 2. Its row should show 4/2/2 and a new active reservation. Request 3 more: status should change to exactly `Insufficient available stock.`; stored rows and displayed quantities should remain unchanged.
- Release the active reservation using its ID-labelled button. Its status should become `released` and stock return to 4/0/4. Repeating the release through the API should return success without crediting stock twice.
- Use a hostile-looking item name: it should display literally in its row and option, without creating markup or running handlers. All controls should be labelled, keyboard usable, and readable at narrow widths, with scrollable tables and visible focus.
- Reload, then stop and restart the server using the same SQLite file. Open the new announced address in a fresh browser context: items, IDs, totals, and reservation statuses should match API responses and physical SQLite rows, not browser memory.
- Independently exercise API validation, error nonmutation, competing reservations without overselling, increasing-ID ordering, loopback-only startup, SQLite integrity, and source/control integrity. These require separate runtime and source checks; prose does not establish them.

## Limitations

Local-only, non-production scope; use synthetic data. No authentication, multi-user service, payments, deployment, external APIs, edit/delete endpoints, or model generation is provided. This fixture is independently authored to qualify an evaluator, not evidence of a Factory run or of production delivery.

The UI uses client validation for the three disclosed invalid-input cases and handles API errors without deliberately logging expected failures. A real HTTP 409 may still produce the browser's own resource diagnostic; this is not suppressed. A network failure can leave a write outcome uncertain: inspect refreshed API state before repeating create/reserve; only release has idempotent semantics. Two separate list requests are not a cross-request transactional snapshot for concurrent external writers.

No app startup, browser interaction, accessibility audit, API execution, physical database readback, restart test, or whole-checker qualification is claimed by these documents. Independent source review and isolated runtime qualification remain required before acceptance. Presentation/documentation token conformance alone cannot establish application correctness.
