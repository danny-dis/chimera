# Inventory invalid-input observation slice

Status: implementation decision after read-only design b63a9e58. Shared inventory contract4384 remains UNCHANGED. No product/model app exists. This does not freeze or accept the whole checker.

## Bounded implementation

Extend only scripts/inventory_grader/browser.py and tests/python/test_inventory_browser_oracle.py. Preserve the existing successful create/reserve/insufficient-stock/release/reload/restart journey and its four accepted false-rejection corrections.

At two existing insertion points, exercise representative invalid item/reservation inputs:
- Before valid item creation: empty item name with quantity4, then a valid hostile-looking name with quantity-1.
- After choosing the new valid item, before valid reservation quantity2: quantity0.

Set distinct phases BEFORE fills. Invalid controls may be disabled while a visible diagnostic is already present; do not call the valid-input _click helper or force-click. Prefer normal clicks when enabled, otherwise boundedly observe either restored actionability or an already-visible diagnostic. Do not mutate DOM/status artificially.

For each attempt, observe one visible live-status region and nonempty RENDERED text, record before/after text and whether a click occurred, compare complete API/UI records to the unchanged snapshot, and continue through existing successful actions to demonstrate recovery. Do not advance expected records for rejected attempts or mutate the caller snapshot. Repeated/pre-existing diagnostics need not change or clear; the existing changed-status rule remains specific to insufficient stock.

## Expected network errors, when actually emitted

Client rejection may make no request. Optional server-side HTTP422 identity must match exact phase, recorded origin, endpoint, POST method and typed payload:
- invalid-item-name: /api/items, {name:"",quantity:4}
- invalid-item-quantity: /api/items, {name:HOSTILE_TITLE,quantity:-1}
- invalid-reservation-quantity: /api/reservations, {item_id:CREATED_ID,quantity:0}

Retain responses and corresponding browser resource messages. Record actual response status text and correlate the full console error with that actual response; do not mandate an English HTTP422 reason phrase. No blanket422 exemption; wrong phase/body/type/origin/endpoint, unrelated resources, application errors/warnings and overflow still reject. Preserve existing409 phase/origin/method/payload handling.

## Observation records and semantic boundary

Record validation observations separately from Expected{items,reservations,checks}, for example on the oracle instance and in owned evidence JSON. Suggested check identities are ui-item-invalid-status, ui-item-invalid-preserves-state, ui-reservation-invalid-status, ui-reservation-invalid-preserves-state; they describe measured status visibility and sampled state equality, not universal error semantics or absence of transient writes.

Every captured message remains semantic_review_required=true. A nonempty Ready message is not automatically a proven error, and an inert handler carrying a pre-existing generic diagnostic cannot universally be distinguished from a valid persistent error using this interface. Do not label ambiguous text as passed semantic feedback or blame the application for unchanged text. No new English prefix, ARIA marker, message-change rule or DOM assumption is added to the contract.

Whole-grader/product acceptance must separately resolve actual validation-message semantics from captured evidence before claiming all mandatory requirements or publishing an accepted product. The observer slice alone MUST NOT silently close that semantic gate. The later native consuming acceptance design must incorporate this boundary rather than treating the observation check IDs as full semantic proof.

## Required authored fixtures

Positive: correlated server422, client-only validation, disabled-invalid with visible inline status, repeated generic diagnostics, a valid diagnostic already present, retained last diagnostic after success, and all existing five markup/client-conflict alternatives.

Negative: invalid actions mutate any authoritative records; absent/empty/hidden status or hidden-only text; no diagnostic; valid correction cannot recover; wrong/unrelated422 correlation. Ready/old-generic cases preserve their observations with unresolved semantic flags rather than being credited as known error feedback.

Legacy14 bad-UI fixtures must receive benign client validation for these new invalid attempts so their original targeted failures still execute; do not merely accept earlier failures and claim old coverage. Preserve the client-guard complete-journey no-error-network assertion.

Use real qualified Chromium, current approved API, original frozen runtime/contract, complete runtime path-set and file-hash checks before/after, outer/inner bytecode suppression, original540s test deadline,120s readiness/two>=1GiB RAM gates and qualified owned cleanup. Retain vertical RED/GREEN, exact test IDs and old evidence. No product code, model calls, Cargo, external requests or publication.
