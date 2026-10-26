"""Canonical output coordinates, not literal input/output string equality."""
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'research/investigation'))
from investigation_graph import normalized


class ByteCoordinateTests(unittest.TestCase):
    def value(self, address):
        return {'address': address, 'requested_bytes': 1, 'returned_bytes': 1,
                'bytes_hex': '90', 'complete': True}

    def test_malformed_native_byte_coordinate_is_refused(self):
        query = {'operation': 'read-bytes', 'selector': '0x140001000', 'length': 1}
        for address in ('NOT AN ADDRESS', '0X140001000', '0xABCD', 'ram space:0x10', 'ram%2f:0x10'):
            with self.subTest(address=address), self.assertRaises(ValueError):
                normalized(self.value(address), query)

    def test_canonical_address_space_output_need_not_equal_input_spelling(self):
        query = {'operation': 'read-bytes', 'selector': '0xABCD', 'length': 1}
        for address in ('0xabcd', 'ram:0xabcd', 'ram%20space:0xabcd'):
            with self.subTest(address=address):
                normalized(self.value(address), query)


if __name__ == '__main__':
    unittest.main()
