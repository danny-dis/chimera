from pathlib import Path
import hashlib
import json
import tempfile
import unittest
from admission import admit


class AdmissionTests(unittest.TestCase):
    def fixture(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        root = Path(temp.name).resolve()
        gen = root / 'product01'
        control = gen / 'control'
        control.mkdir(parents=True)
        (control / 'dispatch-command.json').write_text('[]')
        pins = {'dispatch-command.json': hashlib.sha256(b'[]').hexdigest()}
        (control / 'frozen-inputs.json').write_text(json.dumps(pins))
        return root, gen

    def test_fresh_generation_admitted_without_effects(self):
        root, gen = self.fixture()
        self.assertEqual(admit(root, gen), {'generations_before': 0, 'tokens_before': 0})
        self.assertFalse((root / 'active-generation.json').exists())

    def test_all_prior_dispatch_markers_refuse_replay(self):
        for marker in ('supervisor.json', 'factory-state/state.json', 'factory.stdout.log', 'factory.stderr.log'):
            with self.subTest(marker=marker):
                root, gen = self.fixture()
                path = gen / marker
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text('{}')
                with self.assertRaisesRegex(ValueError, 'never replay'):
                    admit(root, gen)

    def test_active_owner_refused(self):
        root, gen = self.fixture()
        (root / 'active-generation.json').write_text('{}')
        with self.assertRaisesRegex(ValueError, 'Unresolved active'):
            admit(root, gen)

    def test_prior_unknown_owner_refused(self):
        root, gen = self.fixture()
        previous = root / 'product00'
        previous.mkdir()
        (previous / 'supervisor.json').write_text(json.dumps({'state': 'unknown', 'close_ack': True}))
        with self.assertRaisesRegex(ValueError, 'unresolved'):
            admit(root, gen)

    def test_generation_cap_at_boundary(self):
        root, gen = self.fixture()
        with self.assertRaisesRegex(ValueError, 'Generation cap'):
            admit(root, gen, max_generations=0)

    def test_token_cap_at_boundary(self):
        root, gen = self.fixture()
        previous = root / 'product00/worker-logs/a/native'
        previous.mkdir(parents=True)
        (previous / 'receipt.json').write_text('{"tokens":100}')
        with self.assertRaisesRegex(ValueError, 'token admission'):
            admit(root, gen, max_tokens=100)
        self.assertEqual(admit(root, gen, max_tokens=101)['tokens_before'], 100)

    def test_mutated_frozen_command_refused(self):
        root, gen = self.fixture()
        (gen / 'control/dispatch-command.json').write_text('["different"]')
        with self.assertRaisesRegex(ValueError, 'Frozen dispatch'):
            admit(root, gen)


if __name__ == '__main__':
    unittest.main(verbosity=2)
