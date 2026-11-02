"""Real Chromium tests of authored HTML markup variants, NOT a product app."""
from copy import deepcopy
import inspect
import json
import os
from pathlib import Path
import socket
import threading
import time
from http.server import ThreadingHTTPServer
import unittest
from unittest.mock import patch

from inventory_grader import api
from task_app_grader.browser import Browser
from test_inventory_api_oracle import Fixture


HTML = r'''<!doctype html><html lang="en"><meta charset="utf-8"><title>Fixture</title>
<label>Item name <input id="name"></label>
<label>Stock quantity <input id="stock" type="number"></label>
<button id="create">Create item</button>
<label>Reservation item <select id="item"></select></label>
<label>Reservation quantity <input id="quantity" type="number"></label>
<button id="reserve">Reserve stock</button><p role="status" id="status"></p>
<table aria-label="Inventory"><thead><tr><th>ID</th><th>Name</th><th>Total</th>
<th>Reserved</th><th>Available</th></tr></thead><tbody id="items"></tbody></table>
<table aria-label="Reservations"><thead><tr><th>ID</th><th>Item ID</th><th>Quantity</th>
<th>Status</th><th>Action</th></tr></thead><tbody id="reservations"></tbody></table>
<script>
const mode = __MODE__, byId = id => document.getElementById(id);
async function request(path, method='GET', body) {
  if (mode === 'wrong-conflict' && body && body.quantity === 3) body.quantity = 4;
  const response = await fetch(path, {method, headers:{'Content-Type':'application/json'},
    body:body === undefined ? undefined : JSON.stringify(body)});
  const data = await response.json();
  if (!response.ok) {
    byId('status').textContent = mode === 'empty-error' ? '' : response.status === 422 ? 'Invalid input' : data.error;
    if (mode === 'hidden-error') byId('status').hidden = true;
    if (mode === 'unrelated-resource') fetch('/missing-resource');
    return null;
  }
  if (method !== 'GET' && mode !== 'unchanged-error') byId('status').textContent = '';
  return data;
}
function cell(row, value) { const td = row.insertCell(); td.textContent = value; return td; }
async function render() {
  const items = await request('/api/items'), reservations = await request('/api/reservations');
  byId('items').replaceChildren(); byId('reservations').replaceChildren();
  const selected = byId('item').value; byId('item').replaceChildren();
  for (const item of items) {
    const row = byId('items').insertRow(); cell(row, item.id);
    const name = cell(row, item.name);
    if (mode === 'unsafe-name' && item.name.includes('__inventoryInjected')) name.innerHTML = item.name;
    cell(row, item.total); cell(row, mode === 'stale-stock' ? 0 : item.reserved);
    cell(row, mode === 'stale-stock' ? item.total : item.available);
    const option = new Option(item.name + ' [' + item.id + ']', String(item.id));
    byId('item').add(option);
  }
  if (selected) byId('item').value = selected;
  for (const reservation of reservations) {
    const row = byId('reservations').insertRow();
    for (const key of ['id','item_id','quantity','status']) cell(row, reservation[key]);
    const action = cell(row, '');
    if (reservation.status === 'active') {
      const button = document.createElement('button');
      button.textContent = 'Release reservation ' + reservation.id;
      button.onclick = async () => {
        if (mode === 'inert-release') return;
        await request('/api/reservations/' + reservation.id, 'PATCH', {status:'released'}); await render();
      }; action.append(button);
    }
  }
}
byId('create').onclick = async () => {
  if (mode === 'inert-create') return;
  await request('/api/items','POST',{name:byId('name').value,quantity:Number(byId('stock').value)});
  await render();
};
byId('reserve').onclick = async () => {
  if (mode === 'inert-reserve') return;
  await request('/api/reservations','POST',{item_id:Number(byId('item').value),quantity:Number(byId('quantity').value)});
  await render();
};
render();
</script></html>'''


MARKUP_VARIANTS = (False, True, 'client-guard', 'row-header', 'omit-zero-stock')
LEGACY_FAULTS = {'inert-create': 'ui-create', 'stale-stock': 'ui-reserve-stock',
                 'unsafe-name': 'ui-safe-name', 'hidden-error': 'ui-error-visible',
                 'empty-error': 'ui-error-visible', 'unchanged-error': 'ui-error-visible',
                 'inert-reserve': 'ui-reserve', 'inert-release': 'ui-release',
                 'warning': 'ui-browser-events', 'pageerror': 'ui-browser-events',
                 'unrelated-resource': 'ui-browser-events', 'disabled-create': 'ui-create',
                 'flood-warnings': 'ui-browser-events', 'wrong-conflict': 'ui-browser-events'}
CLIENT_VALIDATION = ('client-validation', 'disabled-validation', 'preexisting-diagnostic',
                     'retained-diagnostic', 'ready-unresolved', 'old-generic-unresolved')
INVALID_FAULTS = {
    **{kind + '-' + fault: 'ui-' + kind + '-invalid-status'
       for kind in ('item', 'reservation') for fault in ('missing-status', 'empty-status', 'hidden-status', 'hidden-text', 'inert-invalid')},
    'mutate-item-name': 'ui-item-invalid-preserves-state',
    'mutate-item-quantity': 'ui-item-invalid-preserves-state',
    'mutate-reservation': 'ui-reservation-invalid-preserves-state',
    'mutate-ui': 'ui-item-invalid-preserves-state',
    'cannot-recover-create': 'ui-create', 'cannot-recover-reserve': 'ui-reserve',
    **{fault: 'ui-browser-events' for fault in ('422-wrong-phase', '422-wrong-url', '422-wrong-method',
       '422-wrong-payload', '422-extra-field', '422-bool', '422-float', '422-string',
       '422-wrong-origin', '422-unrelated', '422-warning', '422-pageerror', '422-requestfailed', '422-console-suffix')},
}


class BrowserFixture(Fixture):
    def __init__(self, mode='valid', variant=False):
        super().__init__()
        parent = self.server.RequestHandlerClass
        markup = HTML.replace('__MODE__', json.dumps(mode))
        self.delay_armed = False
        self.delay_ready, self.delay_release, self.delay_sent = (threading.Event() for _ in range(3))
        self.delay_events = []
        fixture = self
        if mode == 'delayed-server-validation':
            markup = markup.replace('id="status"></p>', 'id="status">Invalid input</p>')
            markup = markup.replace("mode !== 'unchanged-error'", 'false')
            markup = markup.replace("'Content-Type':'application/json'",
                "'Content-Type':'application/json','X-Fixture-Delay':body && path === '/api/items' && body.name === '' ? '1' : '0'")
        self.other_origin = BrowserFixture('alternate-origin') if mode == '422-wrong-origin' else None
        if self.other_origin:
            markup = markup.replace('  const response = await fetch',
                "  if (body && path === '/api/items' && !body.name) path = " + json.dumps(self.other_origin.url + '/api/items') +
                ";\n  const response = await fetch")
            markup = markup.replace("'Content-Type':'application/json'", "'Content-Type':'text/plain'")
        if mode in CLIENT_VALIDATION or mode in LEGACY_FAULTS or variant == 'client-guard':
            markup = markup.replace("  if (mode === 'inert-create') return;", """  if (!byId('name').value.trim() || Number(byId('stock').value) < 0) {
    byId('status').textContent = 'Invalid input'; return;
  }
  if (mode === 'inert-create') return;""")
            markup = markup.replace("  if (mode === 'inert-reserve') return;", """  if (Number(byId('quantity').value) <= 0) {
    byId('status').textContent = 'Invalid input'; return;
  }
  if (mode === 'inert-reserve') return;""")
            if mode == 'unchanged-error':
                markup = markup.replace("byId('status').textContent = 'Invalid input'; return;",
                                        "byId('status').textContent = 'fixture rejection'; return;")
        if mode in ('ready-unresolved', 'old-generic-unresolved'):
            markup = markup.replace("byId('status').textContent = 'Invalid input'; return;", 'return;')
        if mode in ('preexisting-diagnostic', 'retained-diagnostic', 'ready-unresolved', 'old-generic-unresolved'):
            text = {'ready-unresolved': 'Ready', 'old-generic-unresolved': 'Previous operation complete'}.get(mode, 'Invalid input')
            markup = markup.replace('id="status"></p>', 'id="status">' + text + '</p>')
            markup = markup.replace("mode !== 'unchanged-error'", "false")
        if mode in ('disabled-validation', 'disabled-create'):
            markup = markup.replace('render();\n</script>', """function validateControls() {
  const invalidItem = !byId('name').value.trim() || Number(byId('stock').value) < 0;
  const invalidReservation = Number(byId('quantity').value) <= 0;
  byId('create').disabled = mode === 'disabled-create' || invalidItem;
  byId('reserve').disabled = invalidReservation;
  if (invalidItem || invalidReservation) byId('status').textContent = 'Invalid input';
}
for (const id of ['name', 'stock', 'quantity']) byId(id).addEventListener('input', validateControls);
render();
</script>""")
        if variant is True:
            # Same authored behavior, alternate accessible table/control markup.
            markup = markup.replace('aria-label="Inventory"', '')
            markup = markup.replace('<thead><tr><th>ID</th><th>Name</th>',
                                    '<caption>Inventory</caption><thead><tr><th>ID</th><th>Name</th>')
            markup = markup.replace('<label>Item name <input id="name"></label>',
                                    '<label for="name">Item name</label><input id="name">')
        if variant == 'client-guard':
            markup = markup.replace("  if (mode === 'inert-reserve') return;", """  if (mode === 'inert-reserve') return;
  const selectedRow = Array.from(byId('items').rows).find(row => row.cells[0].textContent === byId('item').value);
  if (selectedRow && Number(byId('quantity').value) > Number(selectedRow.cells[4].textContent)) {
    byId('status').textContent = 'Insufficient stock (client validation)'; return;
  }""")
        if variant == 'row-header':
            markup = markup.replace(
                'function cell(row, value) { const td = row.insertCell(); td.textContent = value; return td; }',
                """function cell(row, value) {
  const td = row.cells.length ? row.insertCell() : document.createElement('th');
  if (!row.cells.length) { td.scope = 'row'; row.append(td); }
  td.textContent = value; return td;
}""")
        if variant == 'omit-zero-stock':
            markup = markup.replace('    byId(\'item\').add(option);',
                                    '    if (item.available > 0) byId(\'item\').add(option);')
        if mode == 'warning':
            markup = markup.replace('render();\n</script>', "console.warn('fixture warning'); render();\n</script>")
        if mode == 'pageerror':
            markup = markup.replace('render();\n</script>', "render(); throw Error('fixture exception');\n</script>")
        if mode == 'disabled-create':
            markup = markup.replace('id="create"', 'id="create" disabled')
        if mode == 'unchanged-error':
            markup = markup.replace('id="status"></p>', 'id="status">fixture rejection</p>')
        if mode == 'flood-warnings':
            markup = markup.replace('render();\n</script>', "for(let i=0;i<140;i++) console.warn('warning '+i); render();\n</script>")
        if mode in INVALID_FAULTS:
            item_guard = "!byId('name').value.trim() || Number(byId('stock').value) < 0"
            reservation_guard = "Number(byId('quantity').value) <= 0"
            for kind, guard, action in (('item', item_guard, 'create'), ('reservation', reservation_guard, 'reserve')):
                if mode.startswith(kind + '-'):
                    fault = mode[len(kind) + 1:]
                    feedback = {'missing-status': "byId('status').remove();", 'empty-status': "byId('status').textContent = '';",
                                'hidden-status': "byId('status').textContent = 'Invalid input'; byId('status').hidden = true;",
                                'hidden-text': "byId('status').style.minHeight = '20px'; byId('status').innerHTML = '<span hidden>Invalid input</span>';",
                                'inert-invalid': ''}[fault]
                    markup = markup.replace("  if (mode === 'inert-" + action + "') return;",
                                            '  if (' + guard + ') { ' + feedback + ' return; }\n' +
                                            "  if (mode === 'inert-" + action + "') return;")
            if mode.startswith('cannot-recover-'):
                action = mode.rsplit('-', 1)[-1]
                guard = item_guard if action == 'create' else reservation_guard
                markup = markup.replace("  if (mode === 'inert-" + action + "') return;",
                    '  if (' + guard + ") { window.invalidAttempted = true; byId('status').textContent = 'Invalid input'; return; }\n"
                    '  if (window.invalidAttempted) return;')
            if mode == 'mutate-ui':
                markup = markup.replace('    return null;', "    await render(); byId('items').rows[0].cells[1].textContent = 'mutated'; return null;")
                markup = markup.replace("  await render();\n};", "  if (!byId('status').textContent) await render();\n};")
            changes = {
                '422-wrong-url': "path = '/api/validation-other';",
                '422-wrong-method': "method = 'PATCH';",
                '422-wrong-payload': "body.quantity = -2;",
                '422-extra-field': "body.extra = 0;",
                '422-bool': "body.quantity = false;",
                '422-float': "", '422-string': "body.quantity = '0';",
            }
            if mode in changes:
                guard = "path === '/api/reservations' && body.quantity === 0" if mode in ('422-bool', '422-string') else (
                    "path === '/api/items' && (!body.name || body.quantity < 0) || path === '/api/reservations' && body.quantity === 0")
                markup = markup.replace('  const response = await fetch',
                    "  if (body && (" + guard + ")) { "
                    + changes[mode] + ' }\n  const response = await fetch')
            if mode == '422-float':
                markup = markup.replace('JSON.stringify(body)', "JSON.stringify(body).replace('quantity\":0', 'quantity\":0.0')")
            extras = {'422-unrelated': "fetch('/api/validation-other', {method:'POST', body:'{}'});",
                      '422-warning': "console.warn('invalid warning');", '422-pageerror': "setTimeout(() => {throw Error('invalid exception')}, 0);",
                      '422-requestfailed': "fetch('/api/disconnect').catch(() => {});",
                      '422-console-suffix': "console.error('Failed to load resource: the server responded with a status of 422 (Unprocessable Entity) extra');"}
            if mode in extras:
                markup = markup.replace('    return null;', '    ' + extras[mode] + '\n    return null;')
            if mode == '422-wrong-phase':
                markup = markup.replace("  if (mode === 'inert-create') return;", """  if (byId('name').value && Number(byId('stock').value) === 4)
    await request('/api/items', 'POST', {name:'', quantity:4});
  if (mode === 'inert-create') return;""")
        payload = markup.encode()

        class Handler(parent):
            def end_headers(self):
                if mode == 'alternate-origin':
                    self.send_header('Access-Control-Allow-Origin', '*')
                super().end_headers()
                if getattr(self, 'delayed_validation', False):
                    fixture.delay_events.append(dict(event='headers-sent', at=time.monotonic()))
                    fixture.delay_sent.set()

            def send_response(self, code, message=None):
                if mode == 'delayed-server-validation' and fixture.delay_armed:
                    if code == 422 and self.headers.get('X-Fixture-Delay') == '1':
                        self.delayed_validation = True
                        fixture.delay_events.append(dict(event='response-gated', at=time.monotonic()))
                        fixture.delay_ready.set()
                        if not fixture.delay_release.wait(30):
                            raise RuntimeError('Delayed validation release gate timed out')
                    elif code == 201 and self.path == '/api/items':
                        if not fixture.delay_ready.wait(5):
                            raise RuntimeError('Invalid request never reached response gate')
                        fixture.delay_events.append(dict(event='valid-create-releases-response', at=time.monotonic()))
                        fixture.delay_release.set()
                        if not fixture.delay_sent.wait(5):
                            raise RuntimeError('Delayed response headers never sent')
                super().send_response(code, 'Validation Refusee' if mode == 'custom-reason' and code == 422 else message)

            def do_GET(self):
                if self.path == '/api/disconnect':
                    self.connection.shutdown(socket.SHUT_RDWR)
                    self.connection.close()
                elif self.path == '/':
                    self.send_response(200)
                    self.send_header('Content-Type', 'text/html; charset=utf-8')
                    self.send_header('Content-Length', str(len(payload)))
                    self.end_headers()
                    self.wfile.write(payload)
                elif self.path == '/favicon.ico':
                    self.send_response(204)
                    self.end_headers()
                else:
                    self.handle_api()

        self.server.RequestHandlerClass = Handler
        self.validation_mode = mode

    def dispatch(self, db, method, path, raw):
        if path == '/api/validation-other' or self.validation_mode == '422-wrong-method' and method == 'PATCH' and path == '/api/items':
            return 422, {'error': 'Invalid input'}
        code, result = super().dispatch(db, method, path, raw)
        if code == 422:
            body = json.loads(raw)
            mode = self.validation_mode
            if mode == 'mutate-item-name' and body.get('name') == '':
                db.execute("UPDATE items SET name='changed old record' WHERE id=(SELECT MIN(id) FROM items)")
            if mode == 'mutate-item-quantity' and body.get('quantity') == -1:
                db.execute('UPDATE items SET total=total+1 WHERE id=(SELECT MIN(id) FROM items)')
            if mode == 'mutate-reservation' and body.get('quantity') == 0:
                db.execute("UPDATE reservations SET status='released' WHERE id=(SELECT MIN(id) FROM reservations)")
        return code, result

    def close(self):
        try:
            self.delay_release.set()
            super().close()
        finally:
            if self.other_origin:
                self.other_origin.close()

    def restart(self):
        handler = self.server.RequestHandlerClass
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=3)
        self.server = ThreadingHTTPServer(('127.0.0.1', 0), handler)
        self.url = f'http://127.0.0.1:{self.server.server_port}'
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()


class BrowserOracleTests(unittest.TestCase):
    memory_refused = False

    def validation_journey(self, mode):
        from inventory_grader.browser import InventoryBrowser
        fixture = BrowserFixture(mode)
        output = Path(os.environ['INVENTORY_BROWSER_EVIDENCE']) / mode
        output.mkdir(parents=True, exist_ok=True)
        try:
            expected = api.exercise(fixture.url, 'a' * 32)
            original = deepcopy(expected)
            fixture.delay_armed = mode == 'delayed-server-validation'
            with self.browser(output) as runtime:
                oracle = InventoryBrowser(runtime)
                timing, starts = [], {}
                def request_started(request):
                    row = dict(kind='request', phase=oracle.phase, at=time.monotonic(),
                               url=request.url, method=request.method, body=request.post_data)
                    starts[request] = row
                    timing.append(row)
                runtime.page.on('request', request_started)
                runtime.page.on('response', lambda response: timing.append(dict(kind='response',
                    phase=oracle.phase, at=time.monotonic(), url=response.url, status=response.status,
                    request=starts.get(response.request))))
                runtime.page.on('console', lambda message: timing.append(dict(kind='console',
                    phase=oracle.phase, at=time.monotonic(), text=message.text, location=message.location)))
                try:
                    result = oracle.exercise(fixture.url, 'b' * 32, expected)
                except api.OracleFailure as error:
                    (output / 'failure.json').write_text(json.dumps(dict(check=error.check,
                        status=error.status, phase=oracle.phase)))
                    raise
                finally:
                    (output / 'timing.json').write_text(json.dumps(timing, indent=2))
                    (output / 'server-gates.json').write_text(json.dumps(fixture.delay_events, indent=2))
                    (output / 'events.json').write_text(json.dumps(oracle.events, indent=2))
                self.assertEqual(expected, original)
                self.assertEqual(set(result), {'items', 'reservations', 'checks'})
                self.assertTrue({'ui-item-invalid-status', 'ui-item-invalid-preserves-state',
                                 'ui-reservation-invalid-status', 'ui-reservation-invalid-preserves-state'} <= set(result['checks']))
                observations = oracle.validation_observations
                self.assertEqual([row['phase'] for row in observations], [
                    'invalid-item-name', 'invalid-item-quantity', 'invalid-reservation-quantity'])
                self.assertTrue(all(row['semantic_review_required'] is True for row in observations))
                self.assertTrue(all(row['after'].strip() for row in observations))
                self.assertTrue(all(row['clicked'] is (mode != 'disabled-validation') for row in observations))
                if mode in ('preexisting-diagnostic', 'ready-unresolved', 'old-generic-unresolved'):
                    self.assertEqual(observations[0]['before'], observations[0]['after'])
                if mode == 'server-validation':
                    self.assertEqual(observations[0]['after'], observations[1]['after'])
                if mode in ('ready-unresolved', 'old-generic-unresolved'):
                    self.assertEqual({row['after'] for row in observations}, {
                        'Ready' if mode == 'ready-unresolved' else 'Previous operation complete'})
                self.assertEqual(json.loads((output / 'inventory-validation-observations.json').read_text()), observations)
                api.same(fixture.url, result, 'fixture-final-api')
                api.sqlite_readback(fixture.db, result)
                old_url, old_context = fixture.url, runtime.context
                fixture.restart()
                self.assertNotEqual(old_url, fixture.url)
                oracle.resume(fixture.url, result)
                self.assertIsNot(old_context, runtime.context)
                api.sqlite_readback(fixture.db, result)
                self.assertEqual(expected, original)
                responses = [row for row in oracle.events if row['kind'] == 'response' and row['status'] == 422]
                self.assertEqual(len(responses), 0 if mode in CLIENT_VALIDATION else 3)
                self.assertTrue(all(row['expected'] and type(row['status_text']) is str for row in responses))
                self.assertEqual({row['request_phase'] for row in responses},
                                 set() if mode in CLIENT_VALIDATION else {row['phase'] for row in observations})
                self.assertTrue(all(row['request_started_at'] <= row['observed_at'] for row in responses))
                resource_messages = [row for row in oracle.events if 'validation_response_index' in row]
                self.assertEqual(len(resource_messages), len(responses))
                self.assertEqual(len({row['validation_response_index'] for row in resource_messages}), len(responses))
                for message in resource_messages:
                    response = oracle.events[message['validation_response_index']]
                    self.assertIn(response, responses)
                    self.assertEqual(message['location']['url'], response['url'])
                    self.assertEqual(message['text'], 'Failed to load resource: the server responded with a status of 422 ('
                                     + response['status_text'] + ')')
                    self.assertLessEqual(response['observed_at'], message['observed_at'])
                if mode == 'custom-reason':
                    self.assertEqual({row['status_text'] for row in responses}, {'Validation Refusee'})
                if mode == 'delayed-server-validation':
                    delayed = [row for row in timing if row['kind'] == 'response' and row['status'] == 422
                               and row['request'] and row['request']['body'] == '{"name":"","quantity":4}']
                    self.assertEqual(len(delayed), 1)
                    self.assertEqual((delayed[0]['request']['phase'], delayed[0]['phase']), ('invalid-item-name', 'create'))
                    self.assertLess(delayed[0]['request']['at'], delayed[0]['at'])
                    delayed_response = next(row for row in responses if row['request_phase'] == 'invalid-item-name')
                    self.assertEqual(delayed_response['phase'], 'create')
                    self.assertTrue(any(oracle.events[row['validation_response_index']] is delayed_response
                                        and row['phase'] == 'create' for row in resource_messages))
                    self.assertEqual([row['event'] for row in fixture.delay_events],
                                     ['response-gated', 'valid-create-releases-response', 'headers-sent'])
                    self.assertEqual(observations[0]['before'], observations[0]['after'])
                self.assertTrue(all(row['expected'] for row in oracle.events))
                (output / 'events.json').write_text(json.dumps(oracle.events, indent=2))
                (output / 'result.json').write_text(json.dumps(result, indent=2))
            for phase in ('invalid-item-name', 'invalid-item-quantity', 'invalid-reservation-quantity'):
                self.assertTrue((output / ('inventory-' + phase + '.png')).is_file())
        finally:
            fixture.close()

    def test_invalid_server_validation_observations_and_recovery(self):
        self.validation_journey('server-validation')

    def test_invalid_client_validation_observations_and_recovery(self):
        self.validation_journey('client-validation')

    def test_disabled_invalid_controls_with_visible_diagnostic_recover(self):
        self.validation_journey('disabled-validation')

    def test_persistent_diagnostics_remain_semantically_unresolved(self):
        for mode in ('preexisting-diagnostic', 'retained-diagnostic', 'ready-unresolved', 'old-generic-unresolved'):
            with self.subTest(mode=mode):
                self.validation_journey(mode)

    def test_validation_uses_actual_http_status_text(self):
        self.validation_journey('custom-reason')

    def test_delayed_validation_retains_originating_request_phase(self):
        self.validation_journey('delayed-server-validation')

    def test_invalid_input_status_faults_are_rejected(self):
        self.invalid_faults({mode: check for mode, check in INVALID_FAULTS.items()
                             if mode.startswith(('item-', 'reservation-'))})

    def test_invalid_input_state_mutation_and_failed_recovery_are_rejected(self):
        self.invalid_faults({mode: check for mode, check in INVALID_FAULTS.items()
                             if mode.startswith(('mutate-', 'cannot-recover-'))})

    def test_validation_resource_correlation_is_exact(self):
        self.invalid_faults({mode: check for mode, check in INVALID_FAULTS.items() if mode.startswith('422-')})

    def invalid_faults(self, faults):
        from inventory_grader.browser import InventoryBrowser
        for mode, check in faults.items():
            with self.subTest(mode=mode):
                fixture = BrowserFixture(mode)
                output = Path(os.environ['INVENTORY_BROWSER_EVIDENCE']) / mode
                output.mkdir(parents=True, exist_ok=True)
                try:
                    item = api._request(fixture.url, '/api/items', 'POST', {'name': 'old saved item', 'quantity': 5}, (201,))[1]
                    reservation = api._request(fixture.url, '/api/reservations', 'POST', {'item_id': item['id'], 'quantity': 1}, (201,))[1]
                    item.update(reserved=1, available=4)
                    expected = dict(items=[item], reservations=[reservation], checks=[])
                    original = deepcopy(expected)
                    with self.browser(output) as runtime:
                        oracle = InventoryBrowser(runtime)
                        with self.assertRaises(api.OracleFailure) as caught:
                            oracle.exercise(fixture.url, 'c' * 32, expected)
                        self.assertEqual((caught.exception.check, caught.exception.status), (check, 'application_failure'))
                        self.assertEqual(expected, original)
                        self.assertLessEqual(len(oracle.events), 128)
                        self.assertTrue(oracle.validation_observations)
                        (output / 'events.json').write_text(json.dumps(oracle.events, indent=2))
                        (output / 'failure.json').write_text(json.dumps(dict(check=caught.exception.check,
                            status=caught.exception.status, phase=oracle.phase)))
                finally:
                    fixture.close()

    def browser(self, output):
        import psutil
        source = Path(inspect.getfile(Browser)).resolve()
        self.assertEqual(source, Path(os.environ['INVENTORY_FROZEN_SCRIPTS']) / 'task_app_grader/browser.py')
        (output / 'runtime-source.txt').write_text(str(source))
        if self.memory_refused:
            raise RuntimeError('Previous memory refusal; no further browser launch')
        samples, consecutive, deadline = [], 0, time.monotonic() + 120
        while consecutive < 2:
            available = psutil.virtual_memory().available
            samples.append(available)
            consecutive = consecutive + 1 if available >= 1024 ** 3 else 0
            if time.monotonic() >= deadline:
                (output / 'memory-blocked.json').write_text(json.dumps(samples))
                type(self).memory_refused = True
                raise RuntimeError('Memory gate refused browser launch')
            time.sleep(0.5)
        (output / 'memory.json').write_text(json.dumps(samples))
        return Browser(os.environ['INVENTORY_BROWSER_EXECUTABLE'], output)

    def test_complete_journey_and_fresh_context_restart(self):
        module = Path(__file__).resolve().parents[2] / 'scripts/inventory_grader/browser.py'
        self.assertTrue(module.is_file(), 'independent inventory browser oracle is missing')
        from inventory_grader.browser import InventoryBrowser
        for variant in MARKUP_VARIANTS:
            with self.subTest(markup_variant=variant):
                fixture = BrowserFixture(variant=variant)
                try:
                    expected = api.exercise(fixture.url, 'a' * 32)
                    original = deepcopy(expected)
                    output = Path(os.environ['INVENTORY_BROWSER_EVIDENCE']) / ('valid-' + str(variant))
                    output.mkdir(parents=True, exist_ok=True)
                    with self.browser(output) as runtime:
                        oracle = InventoryBrowser(runtime)
                        result = oracle.exercise(fixture.url, 'b' * 32, expected)
                        self.assertEqual(expected, original, 'input snapshot must not be mutated')
                        self.assertEqual(set(result), {'items', 'reservations', 'checks'})
                        self.assertEqual(len(result['items']), 6)
                        self.assertEqual(len(result['reservations']), 5)
                        self.assertEqual(len(result['checks']), len(set(result['checks'])))
                        self.assertTrue(set(expected['checks']) < set(result['checks']))
                        created = result['items'][-1]
                        self.assertEqual((created['total'], created['reserved'], created['available']), (4, 0, 4))
                        self.assertEqual(result['reservations'][-1]['status'], 'released')
                        self.assertIn('window.__inventoryInjected=1', created['name'])
                        api.same(fixture.url, result, 'fixture-final-api')
                        api.sqlite_readback(fixture.db, result)
                        old_context, old_url = runtime.context, fixture.url
                        fixture.restart()
                        self.assertNotEqual(old_url, fixture.url)
                        self.assertIsNone(oracle.resume(fixture.url, result))
                        self.assertIsNot(runtime.context, old_context)
                        api.sqlite_readback(fixture.db, result)
                        self.assertEqual(expected, original)
                        if variant == 'client-guard':
                            self.assertEqual(oracle.events, [], 'Client denial needs no error network event')
                        else:
                            self.assertTrue(any(event.get('expected') for event in oracle.events))
                        (output / 'events.json').write_text(json.dumps(oracle.events, indent=2))
                        (output / 'result.json').write_text(json.dumps(result, indent=2))
                    for name in ('inventory-before-create.png', 'inventory-before-reserve.png',
                                 'inventory-before-conflict.png', 'inventory-before-release.png',
                                 'inventory-after.png', 'inventory-restart.png', 'browser-first.zip', 'browser-final.zip'):
                        self.assertTrue((output / name).is_file(), name)
                finally:
                    fixture.close()

    def test_failed_navigation_is_infrastructure_but_local_bug_is_not_reclassified(self):
        from inventory_grader.browser import InventoryBrowser
        with socket.socket() as listener:
            listener.bind(('127.0.0.1', 0))
            port = listener.getsockname()[1]
        output = Path(os.environ['INVENTORY_BROWSER_EVIDENCE']) / 'navigation'
        output.mkdir(parents=True, exist_ok=True)
        empty = {'items': [], 'reservations': [], 'checks': []}
        with self.browser(output) as runtime:
            oracle = InventoryBrowser(runtime)
            with self.assertRaises(api.OracleFailure) as caught:
                oracle.exercise(f'http://127.0.0.1:{port}', 'd' * 32, empty)
            self.assertEqual(caught.exception.status, 'infrastructure_failure')
            self.assertEqual(caught.exception.check, 'browser-navigation')
            runtime.page.set_default_timeout(100)
            with self.assertRaises(api.OracleFailure) as incomplete:
                oracle._click(runtime.page.get_by_role('button', name='Missing required control'), 'ui-create')
            self.assertEqual((incomplete.exception.check, incomplete.exception.status),
                             ('browser-action', 'infrastructure_failure'))
            bug = TypeError('authored local oracle defect')
            with patch.object(runtime, 'navigate', side_effect=bug):
                with self.assertRaises(TypeError) as unknown:
                    InventoryBrowser(runtime).exercise(f'http://127.0.0.1:{port}', 'd' * 32, empty)
            self.assertIs(unknown.exception, bug)
            (output / 'events.json').write_text(json.dumps(oracle.events, indent=2))

    def test_invalid_configuration_does_not_access_runtime(self):
        from inventory_grader.browser import InventoryBrowser
        empty = {'items': [], 'reservations': [], 'checks': []}
        cases = [('http://localhost:80', 'a' * 32, empty),
                 ('http://127.0.0.1:80', 'invalid', empty),
                 ('http://127.0.0.1:80', 'a' * 32, {})]
        for url, nonce, expected in cases:
            with self.subTest(url=url, nonce=nonce, expected=expected):
                with self.assertRaises(api.OracleFailure) as caught:
                    InventoryBrowser(object()).exercise(url, nonce, expected)
                self.assertEqual(caught.exception.status, 'infrastructure_failure')

    def test_authored_bad_ui_is_rejected_with_precise_classification(self):
        from inventory_grader.browser import InventoryBrowser
        faults = LEGACY_FAULTS
        for fault, check in faults.items():
            with self.subTest(fault=fault):
                fixture = BrowserFixture(fault)
                output = Path(os.environ['INVENTORY_BROWSER_EVIDENCE']) / fault
                output.mkdir(parents=True, exist_ok=True)
                try:
                    items = [api._request(fixture.url, '/api/items', 'POST',
                             {'name': 'duplicate fixture name', 'quantity': quantity}, (201,))[1]
                             for quantity in (5, 0)]
                    expected = {'items': items, 'reservations': [], 'checks': []}
                    original = deepcopy(expected)
                    with self.browser(output) as runtime:
                        oracle = InventoryBrowser(runtime)
                        with self.assertRaises(api.OracleFailure) as caught:
                            oracle.exercise(fixture.url, 'c' * 32, expected)
                        self.assertEqual(caught.exception.check, check)
                        self.assertEqual(caught.exception.status, 'application_failure')
                        self.assertEqual(expected, original)
                        self.assertLessEqual(len(oracle.events), 128)
                        if fault == 'unrelated-resource':
                            self.assertTrue(any(event.get('url', '').endswith('/missing-resource') for event in oracle.events))
                        if fault == 'flood-warnings':
                            self.assertTrue(oracle.overflow)
                        (output / 'events.json').write_text(json.dumps(oracle.events, indent=2))
                        (output / 'failure.json').write_text(json.dumps(
                            {'check': caught.exception.check, 'status': caught.exception.status}))
                finally:
                    fixture.close()


if __name__ == '__main__':
    unittest.main()
