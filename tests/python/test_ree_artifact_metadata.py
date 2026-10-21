"""Independent authored-fixture reader guards; these are synthetic metadata, not live apps."""
import hashlib
import importlib
import struct
import subprocess
import sys
from pathlib import Path
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))


def tiny_managed_fixture():
    data = bytearray(2048)
    def u16(offset, value): struct.pack_into('<H', data, offset, value)
    def u32(offset, value): struct.pack_into('<I', data, offset, value)
    data[:2] = b'MZ'
    u32(0x3c, 0x80)
    data[0x80:0x84] = b'PE\0\0'
    u16(0x86, 1)
    u16(0x94, 224)
    u16(0x98, 0x10b)
    u32(0x98 + 92, 16)
    u32(0x98 + 96 + 14 * 8, 0x2000)
    u32(0x98 + 96 + 14 * 8 + 4, 72)
    section = 0x80 + 24 + 224
    u32(section + 8, 1024)
    u32(section + 12, 0x2000)
    u32(section + 16, 1024)
    u32(section + 20, 0x200)
    u32(0x200, 72)
    u32(0x208, 0x2080)
    u32(0x20c, 768)
    data[0x250:0x254] = b'\x06\x2a\x06\x2a'
    meta = 0x280
    data[meta:meta + 4] = b'BSJB'
    u32(meta + 12, 12)
    data[meta + 16:meta + 28] = b'v4.0.30319\0\0'
    u16(meta + 30, 3)
    cursor = meta + 32
    for offset, size, name in [(0x80, 128, b'#~\0'), (0x120, 128, b'#Strings\0'), (0x1a0, 16, b'#GUID\0')]:
        u32(cursor, offset)
        u32(cursor + 4, size)
        padded = (len(name) + 3) & ~3
        data[cursor + 8:cursor + 8 + len(name)] = name
        cursor += 8 + padded
    table = meta + 0x80
    struct.pack_into('<Q', data, table + 8, (1 << 0) | (1 << 2) | (1 << 6))
    u32(table + 24, 1)
    u32(table + 28, 1)
    u32(table + 32, 2)
    strings = bytearray(b'\0')
    indices = {}
    for value in ['ManagedFixture.dll', 'Calculator', 'GhostReeFixture', 'Clamp', 'Describe']:
        indices[value] = len(strings)
        strings.extend(value.encode() + b'\0')
    start = meta + 0x120
    data[start:start + len(strings)] = strings
    cursor = table + 36
    u16(cursor + 2, indices['ManagedFixture.dll'])
    u16(cursor + 4, 1)
    cursor += 10
    u16(cursor + 4, indices['Calculator'])
    u16(cursor + 6, indices['GhostReeFixture'])
    u16(cursor + 10, 1)
    u16(cursor + 12, 1)
    cursor += 14
    for index, name in enumerate(['Clamp', 'Describe']):
        u32(cursor, 0x2050 + 2 * index)
        u16(cursor + 8, indices[name])
        u16(cursor + 12, 1)
        cursor += 14
    data[meta + 0x1a0:meta + 0x1a0 + 16] = bytes(range(16))
    return bytes(data)


class MetadataReaderTests(unittest.TestCase):
    def test_metadata_binds_declaring_type_token_rva_and_cil_bytes(self):
        reader = importlib.import_module('ree_fixture_metadata')
        methods = reader.read_fixture_methods(tiny_managed_fixture())
        self.assertEqual(len(methods), 2)
        self.assertEqual(methods['0x06000001']['name'], 'Clamp')
        self.assertEqual(methods['0x06000002']['declaring_type'], 'GhostReeFixture.Calculator')
        self.assertEqual(methods['0x06000001']['file_offset'], 0x250)
        self.assertEqual(methods['0x06000001']['il_size'], 1)
        self.assertEqual(methods['0x06000001']['il_sha256'], hashlib.sha256(b'\x2a').hexdigest())

    def test_invalid_signature_or_body_header_cannot_become_method_evidence(self):
        reader = importlib.import_module('ree_fixture_metadata')
        for offset in [0, 0x80, 0x280, 0x250]:
            data = bytearray(tiny_managed_fixture())
            data[offset] = 0
            with self.subTest(offset=offset), self.assertRaises(RuntimeError):
                reader.read_fixture_methods(data)

    def test_complete_arguments_without_trust_reach_actual_admission_gate(self):
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / 'must-not-exist'
            command = [sys.executable, str(ROOT / 'scripts/verify_ree_artifact.py'), '--output', str(output)]
            for name in ['binary', 'node', 'rea', 'csc', 'cc']:
                command += ['--' + name, sys.executable]
            result = subprocess.run(command, capture_output=True, timeout=30)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(b'trusted-local acknowledgement required', result.stderr)
            self.assertFalse(output.exists())


if __name__ == '__main__':
    unittest.main()
