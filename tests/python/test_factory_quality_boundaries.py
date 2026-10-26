"""Review regressions: preserve uncertainty and terminal nested-evidence results."""
from pathlib import Path
import os
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / 'tests/python'), str(ROOT / 'scripts')]
import test_factory_artifact_acceptance as base
import factory_artifact_acceptance as acceptance
from bridge_common import BridgeError, new_json


class QualityBoundaryTests(unittest.TestCase):
    def setUp(self):
        self.fixture = base.FinalAcceptanceTests()
        scratch = (Path('C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch')
                   if os.name == 'nt' else Path(tempfile.gettempdir()))
        scratch.mkdir(parents=True, exist_ok=True)
        with patch('tempfile.tempdir', str(scratch)):
            self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)

    def uncertain(self, command, output, timeout):
        output.mkdir()
        state = {'exit_code': None, 'unknown_effect': True, 'timed_out': True,
                 'output_limit_exceeded': False}
        new_json(output / 'process.json', state)
        return dict(state, stdout=b'', stderr=b'')

    def check_failed_unknown(self, report):
        self.assertFalse(report['passed'])
        self.assertFalse(report['runtime_qualified'])
        self.assertTrue(report['unknown_effect'])
        self.assertTrue((self.fixture.root / 'delivery/result.json').is_file())

    def test_clone_uncertainty_is_retained(self):
        digest = self.fixture.freeze()
        with patch.object(acceptance, 'capture', side_effect=self.uncertain):
            self.check_failed_unknown(self.fixture.invoke(digest))

    def test_checkout_uncertainty_is_retained(self):
        digest = self.fixture.freeze()
        original = acceptance.capture
        def capture(command, output, timeout):
            return self.uncertain(command, output, timeout) if 'checkout' in command else original(command, output, timeout)
        with patch.object(acceptance, 'capture', side_effect=capture):
            self.check_failed_unknown(self.fixture.invoke(digest))

    def test_wrapped_interruption_is_retained(self):
        digest = self.fixture.freeze()
        def interrupted(command, output, timeout):
            self.uncertain(command, output, timeout)
            raise BridgeError('capture interrupted; inspect retained evidence')
        with patch.object(acceptance, 'capture', side_effect=interrupted):
            self.check_failed_unknown(self.fixture.invoke(digest))

    def test_nested_checker_evidence_is_bound_and_readback_detects_change(self):
        digest = self.fixture.freeze("from pathlib import Path\np=Path('logs'); p.mkdir(); (p/'details.txt').write_text('real checker log')\n")
        result = self.fixture.invoke(digest)
        self.assertTrue(result['passed'])
        nested = self.fixture.root / 'delivery/check-00/logs/details.txt'
        self.assertIn(str(nested), [p['path'] for p in result['evidence']])
        self.assertTrue(acceptance.verify(self.fixture.root / 'delivery')['passed'])
        nested.write_text('changed')
        with self.assertRaises(ValueError):
            acceptance.verify(self.fixture.root / 'delivery')

    def test_inventory_failure_still_writes_failed_terminal(self):
        digest = self.fixture.freeze()
        with patch.object(acceptance, 'evidence_pins', side_effect=ValueError('evidence bound exceeded')):
            self.check_failed_unknown(self.fixture.invoke(digest))


class InventoryAllocationTests(unittest.TestCase):
    def test_child_enumeration_stops_at_first_excess(self):
        import evidence_inventory as inventory
        seen = []
        class Directory:
            def is_dir(self):
                return True
            def __enter__(self):
                return self
            def __exit__(self, *args):
                return False
            def __iter__(self):
                for index in range(10000):
                    seen.append(index)
                    yield SimpleNamespace(path='unread-child-' + str(index))
        with patch.object(inventory, 'safe_path', side_effect=lambda p, **kw: p), \
                patch.object(inventory.os, 'scandir', return_value=Directory()):
            with self.assertRaises(ValueError):
                inventory.inventory_files([Directory()])
        self.assertEqual(len(seen), inventory.MAX_ENTRIES)

    def test_root_enumeration_stops_at_first_excess(self):
        import evidence_inventory as inventory
        seen = []
        def roots():
            for index in range(10000):
                seen.append(index)
                yield Path('unread-root-' + str(index))
        with self.assertRaises(ValueError):
            inventory.inventory_files(roots())
        self.assertEqual(len(seen), inventory.MAX_ENTRIES + 1)

    def test_output_root_scan_is_bounded_even_for_unselected_names(self):
        scratch = ('C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch'
                   if os.name == 'nt' else None)
        with tempfile.TemporaryDirectory(dir=scratch) as temporary:
            root = Path(temporary)
            for name in ('first', 'second', 'third'):
                (root / name).touch()
            with patch.object(acceptance, 'MAX_EVIDENCE_ENTRIES', 2, create=True):
                with self.assertRaises(ValueError):
                    acceptance.evidence_pins(root)


    def test_output_scan_reserves_terminal_receipt_slot(self):
        scratch = ('C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch'
                   if os.name == 'nt' else None)
        with tempfile.TemporaryDirectory(dir=scratch) as temporary:
            root = Path(temporary)
            for name in ('first', 'second'):
                (root / name).touch()
            with patch.object(acceptance, 'MAX_EVIDENCE_ENTRIES', 2):
                with self.assertRaises(ValueError):
                    acceptance.evidence_pins(root)


if __name__ == '__main__':
    unittest.main()
