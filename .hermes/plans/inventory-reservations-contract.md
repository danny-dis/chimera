# Inventory reservations — approved Factory qualification target

## Purpose and scope

Build a local browser application for inventory and stock reservations. This is the larger live qualification for native bounded whole-app repair and automatic source publication. It is not a deployment, multi-user service, payment system or authentication product. Use synthetic test data only.

## Mandatory implementation contract

- Python3.11+ standard library backend, SQLite persistence and vanilla browser JavaScript. No runtime package installation, external APIs, model SDKs, telemetry or network resources.
- Project files: server.py, storage.py, index.html, README.md, ACCEPTANCE.md, .gitignore, .gitattributes. Preserve the two operator-provided Git metadata files. No databases, caches, logs or credentials in source.
- Start exactly `python server.py --port 0 --db PATH`. Bind exclusively to127.0.0.1, accept an explicit free port as well as0, print one flushed JSON announcement containing host and actual port, then serve until stopped. Never announce readiness before the socket is bound.
- README documents requirements, startup, opening the announced URL, API behavior and persistence. ACCEPTANCE.md explains the user journeys and unfinished/non-production limitations without inventing executed test results.

## API contract

Every API response, including errors, is valid JSON with an appropriate JSON Content-Type. Lists are ordered by increasing ID. IDs are unique positive integers; quantities are integers, never booleans or numeric strings. Error bodies are objects with a nonempty error string. Errors must not mutate stored state.

### Items

- `GET /api/items` →200 list of `{id,name,total,reserved,available}` objects. Name is a string; other values are integers. `reserved` equals the sum of active reservation quantities for the item; `available` equals total minus reserved. Neither can be negative.
- `POST /api/items` accepts exactly `{name,quantity}`. Trim name; require1..200 characters. Require integer quantity0..100000. Success201 returns the created item with total equal to the supplied quantity, no reservations and full availability.
- Invalid field sets/types/bounds →422. Malformed JSON →400. Unknown API routes →404.
- Repeated names are permitted: IDs distinguish items. Do not add unsupported edit/delete endpoints.

### Reservations

- `GET /api/reservations` →200 list of `{id,item_id,quantity,status}`; status is exactly active or released.
- `POST /api/reservations` accepts exactly `{item_id,quantity}`; positive integer item ID and quantity1..100000. Unknown item →404; insufficient available stock →409; other invalid input →422. Success201 returns a new active reservation.
- Availability check and reservation insertion are one atomic SQLite transaction. Two simultaneous requests competing for the same remaining stock must never oversell. A rejected reservation changes neither rows nor totals.
- `PATCH /api/reservations/<positive-id>` accepts exactly `{status:"released"}`. Unknown reservation →404; invalid body/status/type →422. Success200 returns the released reservation. Releasing it again is idempotent200 and cannot credit stock twice.

## Physical storage

Use a normal SQLite database at the supplied --db path. Tables are operator-known for independent readback:
- items: id INTEGER primary key, name TEXT, total INTEGER.
- reservations: id INTEGER primary key, item_id INTEGER, quantity INTEGER, status TEXT.

Store actual rows, not an in-memory-only state, JSON file or HTTP projection of another hidden store. Preserve IDs, values and reservation/release status across process restart. Database integrity_check must return ok. No test-only routes or hardcoded grader nonces.

## Browser contract

- GET / returns the real interactive UI.
- Accessible labels: Item name, Stock quantity, Reservation item, Reservation quantity.
- Buttons: Create item, Reserve stock. Each active reservation has button label `Release reservation <id>`.
- User can create an item, see total/reserved/available, reserve its stock, release a reservation and see refreshed values. Controls use the real API, not a separate browser-only store.
- Show validation/insufficient-stock errors visibly through a live status region. Preserve usable state after an error.
- Render hostile-looking item names literally without injecting markup or executing event handlers. Do not use unsanitized innerHTML for user data.
- After reload and a fresh browser context following server restart, items and reservation states still match the API and physical SQLite rows.

## Operator-selected browser interface (before any generation)

These UI choices make the qualification repeatable; they are operator assumptions supplied to both builder and evaluator, not requirements inferred after seeing an app:
- Use an HTML table with accessible name `Inventory`, with columns `ID`, `Name`, `Total`, `Reserved`, `Available` in that order. Values use plain base-10 integers, and names are literal text. IDs distinguish duplicate names.
- Use an HTML table with accessible name `Reservations`, with columns `ID`, `Item ID`, `Quantity`, `Status`, `Action` in that order. Active rows contain their already-required release buttons.
- `Reservation item` is a native select whose option values are item IDs; option text includes the name and ID so duplicate names remain distinguishable.
- Provide one live region with `role="status"`; an insufficient-stock attempt changes it to a visible nonempty error without mutating inventory/reservation records.
- No uncaught page exceptions or unexpected console warnings/errors. Expected browser resource errors for an intentionally exercised HTTP409 are retained and classified separately, not silently discarded.

## Frozen independent qualification

The evaluator will exercise valid/invalid APIs, real simultaneous reservation requests, actual browser interactions, literal rendering, reload/restart, physical SQLite and source/input/process integrity. Requirement IDs and exact check identities are frozen before worker dispatch. Application failures are distinct from evaluator/runtime/infrastructure/unknown failures; only known application failures may trigger a bounded correction.

Workflow: backend component → browser/docs component → whole-app validation/documentation component with at most one corrective call. The whole-app checker includes every mandatory product requirement; final_command repeats independent approval read-only. Publish only after native acceptance and trusted source/secret checks, through the verified Zoey mechanical worker. Default fresh destination PRIVATE `zoey-bots/inventory-reservations-factory-XP`; no force, unrelated updates, private build history or deployment.

Worker envelope: three initial coding-worker calls plus at most one corrective call, max16 configured steps and240seconds each, no adapter-internal repair loop. One separate readiness/coding probe may precede that envelope. Shared durable worker-call accounting is authoritative; configured steps are not an exact underlying inference-call claim. Recheck two consecutive >=1GiB available-memory samples before costly dispatch; stop honestly on budget/resource/unknown-effect refusal.
