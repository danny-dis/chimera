"""Pinned Ghidra PE-loader mapping controls, independent of provider output."""
import importlib.util
from pathlib import Path
import struct
import unittest

ROOT = Path(__file__).resolve().parents[2]


def fixture(virtual=112, raw=512, rva=4096, alignment=4096, raw_pointer=512):
    data = bytearray(max(1024, raw_pointer + raw))
    data[:2] = b'MZ'
    struct.pack_into('<I', data, 60, 128)
    data[128:132] = b'PE\0\0'
    struct.pack_into('<HH', data, 132, 0x8664, 1)
    struct.pack_into('<H', data, 148, 240)
    struct.pack_into('<H', data, 152, 0x20b)
    struct.pack_into('<Q', data, 176, 0x180000000)
    struct.pack_into('<II', data, 184, alignment, 512)
    data[392:400] = b'.text\0\0\0'
    struct.pack_into('<IIII', data, 400, virtual, rva, raw, raw_pointer)
    return bytes(data)


class PeLoadedMappingTests(unittest.TestCase):
    def helper(self):
        spec = importlib.util.spec_from_file_location('discovery_mapping_under_test', ROOT/'scripts/ree_native_discovery.py')
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        self.assertTrue(hasattr(module, 'pe_ghidra_sections'), 'pinned loader mapping oracle missing')
        return module

    def test_loaded_extent_includes_file_padding_without_rewriting_virtual_extent(self):
        helper = self.helper()
        data = fixture()
        before = helper.pe_sections(data)
        mapped = helper.pe_ghidra_sections(data)
        self.assertEqual(before['.text'], {'start': 0x180001000, 'end': 0x180001070, 'length': 112})
        self.assertEqual(mapped['.text'], {'start': 0x180001000, 'end': 0x180001200, 'length': 512})
        self.assertEqual(helper.pe_sections(data), before)
        overview = {'procedure_count': 2, 'segment_count': 1, 'segments': [
            {'name': '.text', 'start': '0x180001000', 'end': '0x180001200', 'length': 512}]}
        helper.validate_overview(overview, mapped, 2)
        for length in (112, 511, 513):
            with self.subTest(length=length), self.assertRaises(RuntimeError):
                helper.validate_overview(dict(overview, segments=[dict(overview['segments'][0], length=length)]), mapped, 2)

    def test_raw_padding_expansion_is_capped_at_next_section_alignment(self):
        helper = self.helper()
        mapped = helper.pe_ghidra_sections(fixture(virtual=112, raw=8192))
        self.assertEqual(mapped['.text'], {'start': 0x180001000, 'end': 0x180002000, 'length': 4096})

    def test_zero_virtual_size_and_uninitialized_tail_follow_separate_loader_rules(self):
        helper = self.helper()
        for virtual, raw, pointer, expected in ((0, 512, 512, 512), (1024, 512, 512, 1024),
                                               (1024, 0, 0, 1024)):
            with self.subTest(virtual=virtual, raw=raw):
                mapped = helper.pe_ghidra_sections(fixture(virtual=virtual, raw=raw, raw_pointer=pointer))
                self.assertEqual(mapped['.text']['length'], expected)
                self.assertEqual(mapped['.text']['end'] - mapped['.text']['start'], expected)

    def test_unsupported_geometry_and_truncated_raw_sections_are_rejected(self):
        helper = self.helper()
        for data in (fixture(rva=4097), fixture(alignment=0), fixture()[:-1],
                     fixture(raw_pointer=0), fixture(virtual=0, raw=0, raw_pointer=0)):
            with self.subTest(data=data[:4]), self.assertRaises(RuntimeError):
                helper.pe_ghidra_sections(data)

    def test_overview_still_rejects_wrong_start_and_end_mapping(self):
        helper = self.helper()
        mapped = helper.pe_ghidra_sections(fixture())
        segment = {'name': '.text', 'start': '0x180001000', 'end': '0x180001200', 'length': 512}
        for field, wrong in (('start', '0x180001001'), ('end', '0x180001070'), ('end', '0x180001201')):
            with self.subTest(field=field, wrong=wrong), self.assertRaises(RuntimeError):
                helper.validate_overview({'procedure_count': 2, 'segment_count': 1,
                                          'segments': [dict(segment, **{field: wrong})]}, mapped, 2)


if __name__ == '__main__':
    unittest.main()
