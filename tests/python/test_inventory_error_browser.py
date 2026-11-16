"""Qualified Chromium consuming tests on authored fixtures, not a generated app."""
from copy import deepcopy
import json
import os
from pathlib import Path
import unittest
from unittest.mock import patch

from inventory_grader import api
from inventory_grader.browser import InventoryBrowser
from inventory_grader.error_presentation import ErrorPresentation
import test_inventory_browser_oracle as fixtures


PHASES = ('invalid-item-name', 'invalid-item-quantity', 'invalid-reservation-quantity', 'conflict')
CHECKS = ['ui-' + phase + '-error-presentation' for phase in PHASES]
POLICY_SHA256 = 'c58374426847db04aee2a427090ecf21b5b93037d98b8ca1d621b47ca6717eed'
POLICY = Path(__file__).resolve().parents[2] / '.hermes/plans/inventory-error-presentation-v1.json'


def selected():
    return ErrorPresentation(POLICY.read_bytes(), POLICY_SHA256)


class PresentationFixture(fixtures.BrowserFixture):
    def __init__(self, mode='server-validation', variant=False, conflict='selected', padded=False):
        self.conflict = conflict
        markup = fixtures.HTML
        if variant == 'client-guard':
            markup = markup.replace("  if (mode === 'inert-reserve') return;", """  if (mode === 'inert-reserve') return;
  const selectedRow = Array.from(byId('items').rows).find(row => row.cells[0].textContent === byId('item').value);
  if (selectedRow && Number(byId('quantity').value) > Number(selectedRow.cells[4].textContent)) {
    byId('status').textContent = 'Insufficient available stock.'; return;
  }""")
            variant = False
        if conflict == 'hidden-child':
            markup = markup.replace('    return null;', """    if (response.status === 409) {
      byId('status').style.minHeight = '20px';
      byId('status').innerHTML = '<span hidden>Insufficient available stock.</span>';
    }
    return null;""")
        if padded:
            markup = markup.replace('<p role="status"', '<p style="white-space:pre" role="status"')
            markup = markup.replace('    return null;', "    byId('status').textContent = '\\t ' + byId('status').textContent + ' \\n';\n    return null;")
        with patch.object(fixtures, 'HTML', markup):
            super().__init__(mode, variant)

    def dispatch(self, db, method, path, raw):
        code, result = super().dispatch(db, method, path, raw)
        if code == 409:
            result = {'error': 'Ready' if self.conflict == 'benign' else 'Insufficient available stock.'}
        return code, result


class ErrorBrowserTests(unittest.TestCase):
    memory_refused = False
    browser = fixtures.BrowserOracleTests.browser

    def journey(self, name, mode='server-validation', variant=False, conflict='selected',
                padded=False, strict=True, failure=None):
        fixture = PresentationFixture(mode, variant, conflict, padded)
        self.addCleanup(fixture.close)
        output = Path(os.environ['INVENTORY_BROWSER_EVIDENCE']) / ('error-presentation-' + name)
        output.mkdir(parents=True, exist_ok=False)
        expected = api.exercise(fixture.url, 'a' * 32)
        original = deepcopy(expected)
        policy = selected() if strict else None
        with self.browser(output) as runtime:
            oracle = InventoryBrowser(runtime, error_presentation=policy)
            try:
                if failure is None:
                    result = oracle.exercise(fixture.url, 'b' * 32, expected)
                else:
                    with self.assertRaises(api.OracleFailure) as caught:
                        oracle.exercise(fixture.url, 'b' * 32, expected)
                    self.assertEqual((caught.exception.check, caught.exception.status),
                                     (failure, 'application_failure'))
                    (output / 'failure.json').write_text(json.dumps(dict(
                        check=caught.exception.check, status=caught.exception.status, phase=oracle.phase)))
                    result = None
            finally:
                (output / 'events.json').write_text(json.dumps(oracle.events, indent=2))
            self.assertEqual(expected, original)
            self.assertTrue(all(row['semantic_review_required'] is True for row in oracle.validation_observations))
            self.assertEqual(json.loads((output / 'inventory-validation-observations.json').read_text()),
                             oracle.validation_observations)
            path = output / 'inventory-error-presentation.json'
            rows = json.loads(path.read_text()) if strict else []
            if strict:
                self.assertEqual(rows, oracle.error_presentation_observations)
                for row in rows:
                    self.assertEqual(row['policy_sha256'], POLICY_SHA256)
                    self.assertEqual(row['policy_id'], 'inventory-error-presentation-v1')
                    self.assertEqual(row['observed_text'], row['raw_text'].strip())
            else:
                self.assertFalse(path.exists())
            if result is not None:
                self.assertEqual(set(result), {'items', 'reservations', 'checks'})
                self.assertEqual([check for check in result['checks'] if check in CHECKS], CHECKS if strict else [])
                self.assertEqual(len(result['checks']), len(set(result['checks'])))
                api.same(fixture.url, result, 'fixture-final-api')
                api.sqlite_readback(fixture.db, result)
                self.assertEqual(result['reservations'][-1]['status'], 'released')
                if strict:
                    self.assertEqual([row['phase'] for row in rows], list(PHASES))
                    self.assertTrue(all(row['matched'] is True for row in rows))
                    self.assertEqual(rows[-1]['observed_text'], 'Insufficient available stock.')
                (output / 'result.json').write_text(json.dumps(result, indent=2))
            return rows, oracle.validation_observations, oracle.events

    def test_selected_full_journey_has_four_records_and_conflict(self):
        rows, observations, events = self.journey('selected')
        self.assertEqual([row['observed_text'] for row in rows[:3]], ['Invalid input'] * 3)
        self.assertEqual([row['raw_text'] for row in rows[:3]], [row['after'] for row in observations])
        self.assertEqual(len([row for row in events if row.get('status') == 422]), 3)
        self.assertTrue(any(row.get('status') == 409 for row in events))

    def test_persistent_preexisting_and_client_only_diagnostics_are_allowed(self):
        for mode in ('preexisting-diagnostic', 'retained-diagnostic', 'client-validation'):
            with self.subTest(mode=mode):
                rows, observations, events = self.journey(mode, mode, variant='client-guard')
                self.assertEqual(len(rows), 4)
                self.assertEqual(events, [], 'Client-side rejection requires no HTTP error response')
                if mode == 'preexisting-diagnostic':
                    self.assertEqual(observations[0]['before'], observations[0]['after'])
                if mode == 'retained-diagnostic':
                    self.assertEqual(observations[2]['before'], observations[2]['after'])

    def test_disabled_invalid_controls_are_allowed(self):
        rows, observations, events = self.journey('disabled', 'disabled-validation')
        self.assertEqual(len(rows), 4)
        self.assertTrue(all(row['clicked'] is False for row in observations))
        self.assertFalse(any(row.get('status') == 422 for row in events))

    def test_ready_and_stale_success_rejected_at_precise_invalid_case(self):
        for mode, text in (('ready-unresolved', 'Ready'), ('old-generic-unresolved', 'Previous operation complete')):
            with self.subTest(mode=mode):
                rows, observations, _ = self.journey(mode, mode, failure=CHECKS[0])
                self.assertEqual(len(rows), 1)
                self.assertEqual(rows[0]['phase'], PHASES[0])
                self.assertEqual(rows[0]['raw_text'], text)
                self.assertIs(rows[0]['matched'], False)
                self.assertEqual(observations[0]['before'], observations[0]['after'])

    def test_changed_benign_conflict_is_rejected_and_raw_text_retained(self):
        rows, _, _ = self.journey('benign-conflict', conflict='benign', failure=CHECKS[-1])
        self.assertEqual([row['phase'] for row in rows], list(PHASES))
        self.assertEqual(rows[-1]['raw_text'], 'Ready')
        self.assertIs(rows[-1]['matched'], False)

    def test_hidden_child_only_conflict_uses_rendered_text(self):
        rows, _, _ = self.journey('hidden-child-conflict', conflict='hidden-child', failure=CHECKS[-1])
        self.assertEqual([row['phase'] for row in rows], list(PHASES))
        self.assertEqual(rows[-1]['raw_text'], '')
        self.assertEqual(rows[-1]['observed_text'], '')
        self.assertIs(rows[-1]['matched'], False)

    def test_adapter_strips_boundaries_but_retains_raw_text(self):
        rows, _, _ = self.journey('padded', padded=True)
        self.assertTrue(all(row['raw_text'] != row['observed_text'] for row in rows))
        self.assertTrue(all(row['raw_text'].startswith('\t ') and row['raw_text'].endswith(' \n') for row in rows))
        with self.assertRaises(api.OracleFailure) as caught:
            selected().check(PHASES[0], rows[0]['raw_text'])
        self.assertEqual(caught.exception.check, CHECKS[0], 'The matcher itself must not strip')

    def test_none_preserves_legacy_benign_diagnostics_without_new_files_or_checks(self):
        _, observations, _ = self.journey('legacy-none-ready', 'ready-unresolved', strict=False)
        self.assertEqual({row['after'] for row in observations}, {'Ready'})
        self.journey('legacy-none-benign-conflict', conflict='benign', strict=False)

    def test_wrong_constructor_policy_is_infrastructure_before_runtime_access(self):
        class Untouchable:
            def __getattribute__(self, name):
                raise AssertionError('Runtime/output accessed before policy validation: ' + name)

        for value in (False, True, {}, 'selected', object(), ErrorPresentation):
            with self.subTest(value=type(value).__name__), self.assertRaises(api.OracleFailure) as caught:
                InventoryBrowser(Untouchable(), error_presentation=value)
            self.assertEqual((caught.exception.check, caught.exception.status),
                             ('error-presentation-policy', 'infrastructure_failure'))


if __name__ == '__main__':
    unittest.main(verbosity=2)
