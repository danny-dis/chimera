"""Deadline guards consistently use the high-resolution monotonic clock."""
import json
import time
import unittest
from unittest.mock import patch
from test_rust_client import reply
from python.rust_client import ClientTimeout, RustClient, _decode_receipt


class ClockConsistency(unittest.TestCase):
    def test_deadline_and_scanner_do_not_use_coarse_monotonic_clock(self):
        client = RustClient("http://127.0.0.1:9", total_timeout=1)
        raw = json.dumps(reply()).encode()
        raw += b" " * (65536 - len(raw))
        # The legacy clock is deliberately unrelated; no encoder/parser or
        # network backend is replaced. This also catches mixed clock epochs.
        with patch("python.rust_client.time.monotonic", return_value=-1000):
            before = time.perf_counter()
            deadline = client._deadline()
            after = time.perf_counter()
            self.assertGreaterEqual(deadline, before + 1)
            self.assertLessEqual(deadline, after + 1)
            self.assertGreater(client._remaining(deadline), 0)
            with self.assertRaises(ClientTimeout):
                _decode_receipt(raw, time.perf_counter() + 0.001)


if __name__ == "__main__":
    unittest.main()
