// Author-owned reference implementation, deliberately withheld from the AI builder.
'use strict';
function fail(code, at) { return {ok: false, error: {code, at}}; }
function shape(value, keys) {
  return value !== null && typeof value === 'object' && !Array.isArray(value) &&
    Object.keys(value).length === keys.length && keys.every(k => Object.hasOwn(value, k));
}
function integer(value, minimum) { return Number.isInteger(value) && value >= minimum && value <= 1000; }
function sku(value) { return typeof value === 'string' && /^[A-Z][A-Z0-9_-]{0,7}$/.test(value); }
function ledger(request) {
  if (!shape(request, ['initial', 'ops']) || !Array.isArray(request.initial) ||
      !Array.isArray(request.ops) || request.initial.length > 16 || request.ops.length > 32)
    return fail('BAD_REQUEST', -1);
  const stock = new Map();
  for (const row of request.initial) {
    if (!shape(row, ['sku', 'on_hand', 'reserved']) || !sku(row.sku) || stock.has(row.sku) ||
        !integer(row.on_hand, 0) || !integer(row.reserved, 0) || row.reserved > row.on_hand)
      return fail('BAD_REQUEST', -1);
    stock.set(row.sku, {on_hand: row.on_hand + 0, reserved: row.reserved + 0});
  }
  for (let i = 0; i < request.ops.length; i++) {
    const operation = request.ops[i];
    if (!shape(operation, ['op', 'sku', 'qty']) || !['receive', 'reserve', 'release', 'ship'].includes(operation.op) ||
        !sku(operation.sku) || !integer(operation.qty, 1)) return fail('BAD_OPERATION', i);
  }
  for (let i = 0; i < request.ops.length; i++) {
    const operation = request.ops[i];
    if (operation.op === 'receive' && !stock.has(operation.sku)) stock.set(operation.sku, {on_hand: 0, reserved: 0});
    const row = stock.get(operation.sku);
    if (!row) return fail('UNKNOWN_SKU', i);
    if (operation.op === 'receive') {
      if (row.on_hand + operation.qty > 1000) return fail('STOCK_LIMIT', i);
      row.on_hand += operation.qty;
    } else if (operation.op === 'reserve') {
      if (operation.qty > row.on_hand - row.reserved) return fail('INSUFFICIENT_AVAILABLE', i);
      row.reserved += operation.qty;
    } else {
      if (operation.qty > row.reserved) return fail('INSUFFICIENT_RESERVED', i);
      row.reserved -= operation.qty;
      if (operation.op === 'ship') row.on_hand -= operation.qty;
    }
  }
  const items = [];
  const totals = {on_hand: 0, reserved: 0, available: 0};
  for (const key of [...stock.keys()].sort()) {
    const row = stock.get(key);
    const item = {sku: key, on_hand: row.on_hand, reserved: row.reserved, available: row.on_hand - row.reserved};
    items.push(item);
    for (const field of Object.keys(totals)) totals[field] += item[field];
  }
  return {ok: true, items, totals, applied: request.ops.length};
}
let result;
try { result = process.argv.length === 3 ? ledger(JSON.parse(process.argv[2])) : fail('BAD_REQUEST', -1); }
catch { result = fail('BAD_REQUEST', -1); }
process.stdout.write(JSON.stringify(result) + '\n');
