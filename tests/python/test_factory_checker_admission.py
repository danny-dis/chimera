"""Check admission must freeze scripts, not just their interpreter."""
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / 'scripts'), str(ROOT / 'research/factory-bridge')]
from bridge_common import file_pin
from factory_artifact_acceptance import validate


class CheckerAdmissionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()
        self.source = self.root / 'candidate'
        self.source.mkdir()
        self.script = self.root / 'checker.py'
        self.script.write_bytes(b'raise SystemExit(0)\n')
        self.data = self.root / 'data.json'
        self.data.write_bytes(b'{}')
        self.output = self.root / 'delivery'

    def config(self, argv, script_pinned=False):
        pins = [file_pin(sys.executable)]
        if script_pinned:
            pins.append(file_pin(self.script))
        return {'schema_version': 1, 'allow_eol': [], 'checks': [
            {'id': 'check', 'argv': argv, 'pins': pins, 'timeout_secs': 10}]}

    def test_omitted_interpreter_script_pin_is_refused(self):
        config = self.config([sys.executable, '-I', '-B', str(self.script)])
        with self.assertRaises(ValueError):
            validate(config, self.source, self.output)
        self.assertFalse(self.output.exists())

    def test_opaque_inline_module_and_relative_script_modes_are_refused(self):
        for args in (['-c', 'pass'], ['-m', 'unittest'], ['checker.py'], ['-X', 'dev', str(self.script)]):
            with self.subTest(args=args), self.assertRaises(ValueError):
                validate(self.config([sys.executable, *args], True), self.source, self.output)

    def test_supported_explicit_pinned_python_script_is_admitted(self):
        validate(self.config([sys.executable, '-I', '-B', str(self.script), '{artifact}'], True),
                 self.source, self.output)
        self.assertFalse(self.output.exists())

    def test_omitted_absolute_data_input_pin_is_refused(self):
        with self.assertRaises(ValueError):
            validate(self.config([sys.executable, '-I', '-B', str(self.script), str(self.data)], True),
                     self.source, self.output)


if __name__ == '__main__':
    unittest.main()
