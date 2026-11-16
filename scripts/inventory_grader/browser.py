"""Inventory UI oracle composed with the qualified, externally owned Browser."""
from copy import deepcopy
import json
import re
import time

from playwright.sync_api import Error as BrowserError
from task_app_grader.protocol import Failure
from .api import Expected, OracleFailure, _expected, _port, _records, _request, same
from .browser_presentation import observe
from .error_presentation import CASES, ErrorPresentation, configuration_error


class InventoryBrowser:
    def __init__(self, runtime, *, error_presentation=None):
        if error_presentation is not None and type(error_presentation) is not ErrorPresentation:
            raise configuration_error('ErrorPresentation instance required')
        self.error_presentation = error_presentation
        self.error_presentation_observations = []
        self.runtime = runtime
        self.events = []
        self.phase = 'initial'
        self.overflow = False
        self.conflict_body = None
        self.validation_bodies = {}
        self.validation_observations = []

    @staticmethod
    def _require(condition, check, message):
        if not condition:
            raise OracleFailure(check, message)

    def _event(self, kind, **metadata):
        if len(self.events) >= 128:
            self.overflow = True
            return
        if 'location' in metadata:
            location = metadata['location']
            metadata['location'] = dict(url=location.get('url', '')[:512],
                                        lineNumber=location.get('lineNumber'), columnNumber=location.get('columnNumber'))
        self.events.append(dict(kind=kind, phase=self.phase, origin=self.base, observed_at=time.monotonic(), **metadata))

    def _attach(self):
        page = self.runtime.page
        requests = {}
        def started(request):
            if len(requests) >= 128:
                self.overflow = True
            else:
                requests[request] = dict(request_phase=self.phase, request_started_at=time.monotonic())
        page.on('request', started)
        page.on('requestfinished', lambda request: requests.pop(request, None))
        page.on('requestfailed', lambda request: requests.pop(request, None))
        page.on('console', lambda message: self._event(
            'console', level=message.type, text=message.text[:1000], location=message.location)
            if message.type in ('warning', 'error') else None)
        page.on('pageerror', lambda error: self._event('pageerror', text=str(error)[:1000]))
        page.on('response', lambda response: self._event(
            'response', url=response.url[:512], method=response.request.method, status=response.status,
            status_text=response.status_text,
            body=(response.request.post_data or '')[:512], **requests.get(response.request, {}))
            if response.status >= 400 else None)
        page.on('requestfailed', lambda request: self._event(
            'requestfailed', url=request.url[:512], text=str(request.failure)[:1000]))

    def _conflict_response(self, event):
        if not (event['kind'] == 'response' and event['phase'] == 'conflict'
                and event['url'] == event['origin'] + '/api/reservations'
                and event['method'] == 'POST' and event['status'] == 409):
            return False
        try:
            return json.loads(event['body']) == self.conflict_body
        except ValueError:
            return False

    def _clean(self):
        self.runtime.page.wait_for_timeout(50)
        correlated = set()
        for index, event in enumerate(self.events):
            conflict = event['phase'] == 'conflict'
            target = event['origin'] + '/api/reservations'
            expected_response = self._conflict_response(event)
            expected_console = (event['kind'] == 'console' and conflict and event['level'] == 'error'
                                and event['location'].get('url') == target
                                and re.fullmatch(r'Failed to load resource: the server responded with a status of 409 \(Conflict\)',
                                                 event['text']) is not None
                                and any(self._conflict_response(row) and row['origin'] == event['origin'] for row in self.events))
            # Console has no request identity: retain an ordered, one-to-one resource correlation, not proof of causality.
            match = next((number for number, row in enumerate(self.events[:index])
                          if number not in correlated and event['kind'] == 'console' and event['level'] == 'error'
                          and self._validation_response(row) and row['origin'] == event['origin']
                          and row['url'] == event['location'].get('url')
                          and event['text'] == 'Failed to load resource: the server responded with a status of 422 ('
                          + row['status_text'] + ')'), None)
            validation_console = match is not None
            if validation_console:
                correlated.add(match)
                event['validation_response_index'] = match
            event['expected'] = bool(expected_response or expected_console or self._validation_response(event) or validation_console)
        self._require(not self.overflow and all(event['expected'] for event in self.events),
                      'ui-browser-events', 'Unexpected browser warning/error or event retention overflow')

    def _validation_response(self, event):
        specification = self.validation_bodies.get(event.get('request_phase'))
        if not (specification and event['kind'] == 'response' and event['status'] == 422
                and event['origin'] == specification['origin']
                and event['url'] == event['origin'] + specification['path'] and event['method'] == 'POST'):
            return False
        try:
            body = json.loads(event['body'])
        except ValueError:
            return False
        wanted = specification['body']
        return (type(body) is dict and set(body) == set(wanted)
                and all(type(body[key]) is type(value) and body[key] == value for key, value in wanted.items()))

    def _invalid_attempt(self, phase, body, saved):
        self.phase = phase
        item = phase.startswith('invalid-item-')
        check = 'ui-item-invalid-status' if item else 'ui-reservation-invalid-status'
        state_check = 'ui-item-invalid-preserves-state' if item else 'ui-reservation-invalid-preserves-state'
        page = self.runtime.page
        status = page.get_by_role('status', include_hidden=True)
        observation = dict(phase=phase, origin=self.base, before='', after='', clicked=False,
                           semantic_review_required=True)
        self.validation_observations.append(observation)
        self.validation_bodies[phase] = dict(origin=self.base, path='/api/items' if item else '/api/reservations', body=body)
        try:
            self._ui(check, lambda: self.runtime.expect(status).to_have_count(1))
            if self._action(status.is_visible):
                observation['before'] = self._action(status.inner_text)
            if item:
                self._action(lambda: page.get_by_label('Item name', exact=True).fill(body['name']))
            self._action(lambda: page.get_by_label('Stock quantity' if item else 'Reservation quantity', exact=True).fill(str(body['quantity'])))
            control = page.get_by_role('button', name='Create item' if item else 'Reserve stock', exact=True)
            deadline = time.monotonic() + 5
            while self._action(lambda: control.count() == 1 and control.is_visible() and not control.is_enabled()):
                if self._action(lambda: status.is_visible() and bool(status.inner_text().strip())):
                    break
                self._require(time.monotonic() < deadline, check, 'Disabled invalid control has no visible diagnostic')
                self._action(lambda: page.wait_for_timeout(50))
            else:
                self._action(control.click)
                observation['clicked'] = True
            self._ui(check, lambda: self.runtime.expect(status).to_be_visible())
            deadline = time.monotonic() + 5
            while True:
                observation['after'] = self._action(status.inner_text)
                if observation['after'].strip():
                    break
                self._require(time.monotonic() < deadline, check, 'Validation status has no rendered text')
                self._action(lambda: page.wait_for_timeout(50))
            self._verify(saved, state_check)
            if self.error_presentation is not None:
                observe(self.error_presentation, self.error_presentation_observations,
                        self.runtime.output, phase, observation['after'])
        finally:
            self._shot(phase)
            (self.runtime.output / 'inventory-validation-observations.json').write_text(
                json.dumps(self.validation_observations, indent=2), encoding='utf-8')

    def _action(self, operation):
        try:
            return operation()
        except (self.runtime.timeout_error, BrowserError) as error:
            raise OracleFailure('browser-action', 'Browser interaction did not complete', 'infrastructure_failure') from error

    def _navigate(self, url=None):
        try:
            self.runtime.navigate(url)
        except Failure as error:
            raise OracleFailure(error.check, str(error), error.status) from error
        except BrowserError as error:
            raise OracleFailure('browser-navigation', 'Browser navigation did not complete', 'infrastructure_failure') from error

    def _click(self, control, check):
        def visibly_disabled():
            return control.count() == 1 and control.is_visible() and not control.is_enabled()
        if self._action(visibly_disabled):
            try:
                self.runtime.expect(control).to_be_enabled()
            except (self.runtime.timeout_error, AssertionError) as error:
                if self._action(visibly_disabled):
                    raise OracleFailure(check, 'Required control remains visibly disabled after valid input') from error
        return self._action(control.click)

    def _ui(self, check, operation):
        try:
            return operation()
        except (self.runtime.timeout_error, AssertionError) as error:
            raise OracleFailure(check, 'Observed UI does not match saved inventory state') from error

    def _shot(self, name):
        self.runtime.page.screenshot(path=str(self.runtime.output / ('inventory-' + name + '.png')), full_page=True)

    def _row(self, table, identity):
        first = self.runtime.page.locator('td:first-child, th[scope="row"]:first-child').filter(
            has_text=re.compile('^' + str(identity) + '$'))
        return table.get_by_role('row').filter(has=first)

    def _tables(self, expected, check):
        page, expect = self.runtime.page, self.runtime.expect
        specifications = [('Inventory', 'items', ['ID', 'Name', 'Total', 'Reserved', 'Available'],
                           ('id', 'name', 'total', 'reserved', 'available')),
                          ('Reservations', 'reservations', ['ID', 'Item ID', 'Quantity', 'Status', 'Action'],
                           ('id', 'item_id', 'quantity', 'status'))]
        for name, kind, headers, fields in specifications:
            table = page.get_by_role('table', name=name, exact=True)
            self._ui(check, lambda: expect(table).to_be_visible())
            self._ui(check, lambda: expect(table.get_by_role('columnheader')).to_have_text(headers))
            self._ui(check, lambda: expect(table.get_by_role('row')).to_have_count(len(expected[kind]) + 1))
            for record in expected[kind]:
                row = self._row(table, record['id'])
                self._ui(check, lambda: expect(row).to_have_count(1))
                cells = row.locator(':scope > th, :scope > td')
                self._ui(check, lambda: expect(cells).to_have_count(len(headers)))
                wanted = [str(record[field]) for field in fields]
                self._ui(check, lambda: expect(cells).to_have_text(
                    wanted + ([re.compile(r'[\s\S]*')] if kind == 'reservations' else [])))
                observed = cells.evaluate_all('(cells) => cells.map(cell => ({text:cell.textContent, visible:cell.checkVisibility()}))')
                self._require([cell['text'] for cell in observed[:len(fields)]] == wanted
                              and all(cell['visible'] for cell in observed), check, 'Cells must be visible literal contract text')
                if kind == 'items':
                    self._require(cells.nth(1).locator('img,script,svg').count() == 0,
                                  'ui-safe-name', 'Name cell contains executable markup')
                elif record['status'] == 'active':
                    self._ui(check, lambda: expect(row.get_by_role('button', name='Release reservation ' + str(record['id']),
                                                                 exact=True)).to_be_visible())
        selector = page.get_by_role('combobox', name='Reservation item', exact=True)
        self._ui(check, lambda: expect(selector).to_be_visible())
        self._require(selector.evaluate('(element) => element.tagName') == 'SELECT', check, 'Reservation item is not a native select')
        for item in expected['items']:
            option = selector.locator('option[value="' + str(item['id']) + '"]')
            if item['available'] == 0 and option.count() == 0:
                continue
            self._ui(check, lambda: expect(option).to_have_count(1))
            if item['available'] > 0:
                self._ui(check, lambda: expect(option).to_be_enabled())
            text = option.text_content()
            self._require(item['name'] in text and re.search(r'(?<!\d)' + str(item['id']) + r'(?!\d)', text),
                          check, 'Option must identify both name and ID')
        self._require(page.evaluate('window.__inventoryInjected === undefined'), 'ui-safe-name', 'Hostile name executed')

    def _created(self, kind, expected, check):
        old_ids = {row['id'] for row in expected[kind]}
        deadline = time.monotonic() + 5
        while True:
            records = _records(_request(self.base, '/api/' + kind, check=check)[1], kind, check)
            added = [row for row in records if row['id'] not in old_ids]
            if added:
                self._require(len(added) == 1, check, 'UI created unexpected extra records')
                return added[0]
            self._require(time.monotonic() < deadline, check, 'Completed click did not create an API record')
            self.runtime.page.wait_for_timeout(50)

    def _verify(self, expected, check):
        same(self.base, expected, check)
        self._tables(expected, check)
        self._clean()

    def exercise(self, url, nonce, expected: Expected) -> Expected:
        _port(url)
        _expected(expected)
        if type(nonce) is not str or not re.fullmatch('[0-9a-f]{32}', nonce):
            raise OracleFailure('oracle-configuration', 'Nonce must be 32 lowercase hex characters', 'infrastructure_failure')
        self.base = url
        saved = deepcopy(expected)
        self.phase = 'initial'
        self._attach()
        self._navigate(url)
        self._verify(saved, 'ui-initial-records')
        page = self.runtime.page
        title = nonce + '<img src=x onerror="window.__inventoryInjected=1">'
        self._invalid_attempt('invalid-item-name', dict(name='', quantity=4), saved)
        self._invalid_attempt('invalid-item-quantity', dict(name=title, quantity=-1), saved)
        self.phase = 'create'
        self._action(lambda: page.get_by_label('Item name', exact=True).fill(title))
        self._action(lambda: page.get_by_label('Stock quantity', exact=True).fill('4'))
        self._shot('before-create')
        self._click(page.get_by_role('button', name='Create item', exact=True), 'ui-create')
        item = self._created('items', saved, 'ui-create')
        self._require(item == dict(id=item['id'], name=title, total=4, reserved=0, available=4),
                      'ui-create', 'Wrong browser-created item')
        saved['items'].append(item)
        saved['items'].sort(key=lambda row: row['id'])
        self._verify(saved, 'ui-safe-name')
        self.phase = 'reserve'
        self._action(lambda: page.get_by_role('combobox', name='Reservation item', exact=True).select_option(str(item['id'])))
        self._invalid_attempt('invalid-reservation-quantity', dict(item_id=item['id'], quantity=0), saved)
        self.phase = 'reserve'
        self._action(lambda: page.get_by_label('Reservation quantity', exact=True).fill('2'))
        self._shot('before-reserve')
        self._click(page.get_by_role('button', name='Reserve stock', exact=True), 'ui-reserve')
        reservation = self._created('reservations', saved, 'ui-reserve')
        self._require(reservation == dict(id=reservation['id'], item_id=item['id'], quantity=2, status='active'),
                      'ui-reserve', 'Wrong browser-created reservation')
        saved['reservations'].append(reservation)
        saved['reservations'].sort(key=lambda row: row['id'])
        item.update(reserved=2, available=2)
        self._verify(saved, 'ui-reserve-stock')
        status = page.get_by_role('status')
        self._ui('ui-error-visible', lambda: self.runtime.expect(status).to_have_count(1))
        before = status.text_content()
        self.conflict_body = dict(item_id=item['id'], quantity=3)
        self.phase = 'conflict'
        self._action(lambda: page.get_by_label('Reservation quantity', exact=True).fill('3'))
        self._shot('before-conflict')
        self._click(page.get_by_role('button', name='Reserve stock', exact=True), 'ui-error-visible')
        self._ui('ui-error-visible', lambda: self.runtime.expect(status).to_be_visible())
        self._ui('ui-error-visible', lambda: self.runtime.expect(status).not_to_have_text(before))
        self._require(bool(status.text_content().strip()), 'ui-error-visible', 'Error status is empty')
        self._verify(saved, 'ui-conflict-preserves-state')
        if self.error_presentation is not None:
            observe(self.error_presentation, self.error_presentation_observations,
                    self.runtime.output, 'conflict', self._action(status.inner_text))
        self.phase = 'release'
        self._shot('before-release')
        self._click(page.get_by_role('button', name='Release reservation ' + str(reservation['id']), exact=True), 'ui-release')
        reservation['status'] = 'released'
        item.update(reserved=0, available=4)
        self._ui('ui-release', lambda: self.runtime.expect(self._row(page.get_by_role('table', name='Reservations', exact=True),
                     reservation['id']).locator(':scope > th, :scope > td').nth(3)).to_have_text('released'))
        self._verify(saved, 'ui-release')
        self.phase = 'reload'
        self._navigate()
        self._verify(saved, 'ui-reload')
        self._shot('after')
        checks = ['ui-initial-records', 'ui-create', 'ui-safe-name', 'ui-reserve', 'ui-reserve-stock',
                  'ui-item-invalid-status', 'ui-item-invalid-preserves-state',
                  'ui-reservation-invalid-status', 'ui-reservation-invalid-preserves-state',
                  'ui-error-visible', 'ui-conflict-preserves-state', 'ui-release', 'ui-reload', 'ui-browser-events']
        if self.error_presentation is not None:
            phases = [row['phase'] for row in self.error_presentation_observations]
            if len(phases) != len(CASES) or set(phases) != CASES:
                raise configuration_error('All four error-presentation phases required exactly once')
            checks += ['ui-' + phase + '-error-presentation' for phase in phases]
        saved['checks'] = list(dict.fromkeys(saved['checks'] + checks))
        return saved

    def resume(self, url, expected: Expected) -> None:
        _port(url)
        _expected(expected)
        self.base = url
        self.phase = 'restart'
        self.runtime.fresh_context()
        self._attach()
        self._navigate(url)
        self._verify(expected, 'ui-restart')
        self._shot('restart')
