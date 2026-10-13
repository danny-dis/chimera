"""Adversarial local-processing regressions over real loopback sockets."""
import json
import time
import unittest
from unittest.mock import patch

from test_rust_client import server, reply, job, JOB_ID
from python.rust_client import ClientError, ProtocolError, RustClient


class ProcessingBoundaries(unittest.TestCase):
    def test_unused_large_collections_are_not_generic_decoded(self):
        raw = (json.dumps(reply('succeeded')).encode()[:-1]
               + b',"padding":[' + b'0,' * 450000 + b'0]}')
        with server(lambda h, r: (200, raw, {})) as (url, requests):
            with self.assertRaises(ProtocolError):
                RustClient(url, request_timeout=1, total_timeout=1).get(JOB_ID)

    def test_cpu_heavy_reply_is_rejected_within_the_operation_budget(self):
        raw = (json.dumps(reply('succeeded')).encode()[:-1]
               + b',"padding":[' + b'0,' * 4000000 + b'0]}')
        with server(lambda h, r: (200, raw, {})) as (url, requests):
            start = time.monotonic()
            with self.assertRaises(ClientError):
                RustClient(url, request_timeout=0.08, total_timeout=0.08,
                           max_response_bytes=16 * 1024 * 1024).get(JOB_ID)
            self.assertLess(time.monotonic() - start, 0.25)

    def test_oversized_field_is_rejected_before_serialization_and_network(self):
        oversized = job(test_command='a' * (8 * 1024 * 1024))
        with server(lambda h, r: (201, reply(), {})) as (url, requests):
            # No replacement encoder/backend: monitor the real encoder.
            original = json.dumps
            with patch('python.rust_client.json.dumps', wraps=original) as encoder:
                with self.assertRaises(ClientError):
                    RustClient(url, allow_trusted_local=True,
                               request_timeout=0.01, total_timeout=0.01).submit(oversized)
                self.assertEqual(encoder.call_count, 0)
            self.assertEqual(requests, [])

    def test_success_requires_usable_optional_references(self):
        for key, invalid in [('branch', ''), ('worktree', '   '),
                             ('branch', 'bad\x00branch'), ('worktree', 'bad\x00path')]:
            with self.subTest(key=key, invalid=invalid):
                data = reply('succeeded')
                data['result'][key] = invalid
                with server(lambda h, r: (200, data, {})) as (url, requests):
                    with self.assertRaises(ProtocolError):
                        RustClient(url).wait(JOB_ID)


if __name__ == '__main__':
    unittest.main()
