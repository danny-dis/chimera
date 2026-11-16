# Inventory documentation convention — selected before generation

This is an additional operator-selected presentation convention for the new inventory delivery, not a retrospective interpretation of the original contract. The original contract remains unchanged. Supply these exact requirements to the builder and evaluator before dispatch and freeze them with the checker.

README.md must contain these literal, human-readable instructions (other explanatory prose is permitted):

- `Python 3.11 or newer; standard library only.`
- `python server.py --port 0 --db PATH`
- `Replace PATH with the SQLite database file to use.`
- `Open the announced URL in a browser.`
- `Data persists in the SQLite file selected by --db.`
- The API method/path forms `GET /api/items`, `POST /api/items`, `GET /api/reservations`, `POST /api/reservations`, and `PATCH /api/reservations/<id>`.

ACCEPTANCE.md must contain nonempty `## Journeys` and `## Limitations` sections and the literal sentence `These journeys describe expected behavior; no test execution is claimed here.` It must describe the create/reserve/release and restart journeys and the local-only, non-production scope; independent source review remains necessary for claims not mechanically established by these text conventions.

These fixed instructions make startup, API and persistence documentation repeatable without a language classifier. They do not by themselves prove installation, behavior, arbitrary prose quality or the absence of every possible false claim. Actual isolated startup, API/UI, physical SQLite, restart and source/control integrity checks remain separate mandatory acceptance gates. A meaningful alternative outside these chosen forms is selected-convention nonconformance, not proof that it violates the unchanged original contract.
