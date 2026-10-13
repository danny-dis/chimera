"""Inclusive decoded-string limits, independent of JSON escape spelling."""
import json
import unittest
from test_rust_client import server, reply, JOB_ID
from python.rust_client import ProtocolError, RustClient


class DecodedScalarBoundaries(unittest.TestCase):
    def check_reference(self, value, escaped, accepted):
        data = reply('succeeded')
        data['result']['worktree'] = value
        raw = json.dumps(data, ensure_ascii=escaped).encode('utf-8')
        self.assertLessEqual(len(raw), 65536)
        with server(lambda h, r: (200, raw, {})) as (url, requests):
            if accepted:
                result = RustClient(url).get(JOB_ID)
                self.assertTrue(result.success)
                self.assertEqual(result.result.worktree, value)
            else:
                with self.assertRaises(ProtocolError):
                    RustClient(url).get(JOB_ID)
            self.assertEqual(len(requests), 1)

    def test_ascii_bound_is_inclusive_and_rejects_overflow(self):
        for count in (4095, 4096, 4097):
            with self.subTest(count=count):
                self.check_reference('x' * count, True, count <= 4096)

    def test_equivalent_escaped_and_utf8_unicode_references(self):
        for count in (1000, 4096, 4097):
            for escaped in (True, False):
                with self.subTest(count=count, escaped=escaped):
                    self.check_reference('\U0001f680' * count, escaped, count <= 4096)

    def test_escaped_backslashes_count_as_decoded_characters(self):
        for count in (2100, 4096, 4097):
            with self.subTest(count=count):
                self.check_reference('\\' * count, True, count <= 4096)


if __name__ == '__main__':
    unittest.main()
