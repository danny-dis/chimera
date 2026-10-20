"""Synthetic guards for the independent native discovery qualification oracle."""
import importlib.util
from pathlib import Path
import struct
import unittest

ROOT = Path(__file__).resolve().parents[2]


class NativeDiscoveryOracleTests(unittest.TestCase):
    def helper(self):
        path = ROOT / 'scripts/ree_native_discovery.py'
        self.assertTrue(path.is_file(), 'independent discovery oracle is missing')
        spec = importlib.util.spec_from_file_location('ree_native_discovery', path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def test_search_checks_exact_authored_symbol_names_and_addresses(self):
        helper = self.helper()
        facts = {'ghost_scale': {'address': 4096}, 'ghost_score': {'address': 4117}}
        good = [{'address': '0x1000', 'value': 'ghost_scale'}, {'address': '0x1015', 'value': 'ghost_score'}]
        helper.validate_search(good, facts)
        for bad in [good[:1], good + good[:1], [{'address': '0x1001', 'value': 'ghost_scale'}, good[1]],
                    [{'address': '0x1000', 'value': 'other'}, good[1]]]:
            with self.subTest(bad=bad), self.assertRaises(RuntimeError):
                helper.validate_search(bad, facts)

    def test_pe_section_oracle_reads_virtual_addresses_and_lengths(self):
        helper = self.helper()
        data = bytearray(1024)
        data[:2] = b'MZ'
        struct.pack_into('<I', data, 60, 128)
        data[128:132] = b'PE\0\0'
        struct.pack_into('<HH', data, 132, 0x8664, 1)
        struct.pack_into('<H', data, 148, 240)
        struct.pack_into('<H', data, 152, 0x20b)
        struct.pack_into('<Q', data, 176, 0x180000000)
        data[392:400] = b'.text\0\0\0'
        struct.pack_into('<IIII', data, 400, 88, 4096, 512, 512)
        self.assertEqual(helper.pe_sections(bytes(data)), {'.text': {'start': 0x180001000, 'end': 0x180001058, 'length': 88}})
        with self.assertRaises(RuntimeError):
            helper.pe_sections(bytes(data[:400]))

    def test_overview_checks_independent_text_mapping_and_authored_function_count(self):
        helper = self.helper()
        sections = {'.text': {'start': 4096, 'end': 4184, 'length': 88}}
        good = {'procedure_count': 2, 'segment_count': 1, 'segments': [dict(name='.text', start='0x1000', end='0x1058', length=88)]}
        helper.validate_overview(good, sections, 2)
        for bad in [dict(good, procedure_count=3), dict(good, segments=[]),
                    dict(good, segments=[dict(good['segments'][0], length=87)])]:
            with self.subTest(bad=bad), self.assertRaises(RuntimeError):
                helper.validate_overview(bad, sections, 2)


if __name__ == '__main__':
    unittest.main()
