# Inventory reservations reference fixture

**Independently authored evaluator qualification fixture, not Factory/model-generated output and not a production delivery.** Use synthetic data only. This seven-file fixture pairs `index.html` with `server.py` and `storage.py`; the remaining files are this README, `ACCEPTANCE.md`, `.gitignore`, and `.gitattributes`.

## Run locally

Python 3.11 or newer; standard library only.

From this fixture directory, run:

```text
python server.py --port 0 --db PATH
```

Replace PATH with the SQLite database file to use.
Quote a path containing spaces. Prefer a disposable database outside the source directory.
The local server binds to `127.0.0.1`; port `0` selects a free port. Its flushed JSON announcement gives `host` and `port`; construct `http://<host>:<port>/` from those values.
Open the announced URL in a browser.
An explicit free port may replace `0`. Stop with Ctrl+C.
Data persists in the SQLite file selected by --db.
Restart with the same database path, then open the newly announced URL.

## API and UI

All API responses are JSON, including errors. Lists use increasing IDs; duplicate names are distinguished by ID.

| Method and path | Behavior |
| --- | --- |
| `GET /api/items` | 200: list `{id,name,total,reserved,available}`. |
| `POST /api/items` | Exactly `{name,quantity}`; trimmed name length 1–200, integer quantity 0–100000. 201: created item. |
| `GET /api/reservations` | 200: list `{id,item_id,quantity,status}`; status `active` or `released`. |
| `POST /api/reservations` | Exactly `{item_id,quantity}`; positive integer item ID, integer quantity 1–100000. 201: active reservation. Atomic stock check and insertion must prevent overselling. |
| `PATCH /api/reservations/<id>` | Exactly `{status:"released"}`; 200: released reservation. Repeated release is idempotent and cannot credit stock twice. |

Invalid fields/types/bounds return 422; malformed JSON returns 400; unknown API routes or referenced records return 404; insufficient availability returns 409. Error objects contain a nonempty `error` string and must not change stored state. Integers exclude booleans and numeric strings. Available stock is total minus active reserved quantities.

Use Create item, select the item by name and ID, then Reserve stock. Active rows offer Release reservation followed by the ID. Both tables refresh from the same-origin API after successful writes and fetch anew on page load; there is no browser-only inventory store. Failed inputs remain editable. The selected presentation convention uses `Invalid input` for invalid names/quantities and `Insufficient available stock.` for conflicts. Names are rendered as literal text. Failed or uncertain writes are not automatically retried; reload to inspect server state before repeating a create or reserve.

No installation, build, external resource, telemetry, or model call is needed by this fixture. These are operating instructions and contract descriptions, not execution evidence. See `ACCEPTANCE.md` for expected journeys and limits.
