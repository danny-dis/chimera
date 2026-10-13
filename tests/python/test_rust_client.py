"""Client contract tests over real localhost sockets (not Rust execution proof)."""
import contextlib
import dataclasses
import json
import sys
import threading
import time
import traceback
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from python.rust_client import (
    ClientError, ClientTimeout, HttpError, JobCancelled, JobFailed,
    ProtocolError, RustClient, TrustedLocalJob,
)

JOB_ID = "69d991a0-22fb-41e0-b480-f8c689f73b89"
OTHER_ID = "ddbff6b8-4f40-428a-a31a-bf59e12f9c92"
SECRET = "test-bearer-secret"
HOSTILE = "HOSTILE_BODY_MARKER " + SECRET


def reply(status="pending", **changes):
    value = {"id": JOB_ID, "type": "generate", "status": status,
             "result": None, "error": None}
    if status == "succeeded":
        value["result"] = {"verdict": "pass", "run_log": "runs/a.jsonl",
                           "evidence": "runs/a.evidence.md", "patch": "runs/a.patch",
                           "branch": "ghost/" + JOB_ID, "worktree": "worktrees/a"}
    if status == "failed":
        value["error"] = HOSTILE
    value.update(changes)
    return value


@contextlib.contextmanager
def server(callback, token=None):
    requests = []

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def handle_request(self):
            body = self.rfile.read(int(self.headers.get("Content-Length", "0")))
            requests.append((self.command, self.path, dict(self.headers), body))
            if token is not None and self.headers.get("Authorization") != "Bearer " + token:
                response = (401, HOSTILE.encode(), {})
            else:
                response = callback(self, requests)
            if response is None:
                return
            code, data, headers = response
            if not isinstance(data, bytes):
                data = json.dumps(data).encode()
            try:
                self.send_response(code)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(data)))
                for key, value in headers.items():
                    self.send_header(key, value)
                self.end_headers()
                self.wfile.write(data)
            except (BrokenPipeError, ConnectionResetError, OSError):
                pass

        do_GET = handle_request
        do_POST = handle_request

    httpd = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=httpd.serve_forever, kwargs={"poll_interval": 0.01}, daemon=True)
    thread.start()
    try:
        yield "http://127.0.0.1:" + str(httpd.server_port), requests
    finally:
        httpd.shutdown()
        httpd.server_close()
        thread.join(timeout=1)


def job(**changes):
    values = dict(repo="C:/repo", spec_path="C:/repo/spec.md", test_command="python -m unittest",
                  runtime="custom:python-worker", worker_program="python",
                  worker_args=("worker.py", "literal space arg"), worker_timeout_secs=60,
                  allow_trusted_local=True)
    values.update(changes)
    return TrustedLocalJob(**values)


class RustClientTests(unittest.TestCase):
    def client(self, url, **kwargs):
        return RustClient(url, allow_trusted_local=True, poll_interval=0.01, **kwargs)

    def test_submit_poll_retains_only_rust_terminal_evidence_and_auth(self):
        def route(handler, requests):
            if handler.command == "POST":
                return 201, reply(), {}
            return 200, reply("running" if len(requests) == 2 else "succeeded"), {}
        with server(route, token=SECRET) as (url, requests):
            receipt = self.client(url, token=SECRET).run(job())
            self.assertTrue(receipt.success)
            self.assertTrue(receipt.terminal)
            self.assertEqual(receipt.id, JOB_ID)
            self.assertEqual(receipt.result.run_log, "runs/a.jsonl")
            self.assertEqual(receipt.result.evidence, "runs/a.evidence.md")
            self.assertEqual(receipt.result.verdict, "pass")
            self.assertEqual([r[:2] for r in requests], [
                ("POST", "/api/v1/jobs"), ("GET", "/api/v1/jobs/" + JOB_ID),
                ("GET", "/api/v1/jobs/" + JOB_ID)])
            payload = json.loads(requests[0][3])
            self.assertEqual(payload, {"type": "generate", "input": {
                "repo": "C:/repo", "spec_path": "C:/repo/spec.md", "test_cmd": "python -m unittest",
                "runtime": "custom:python-worker", "worker_program": "python",
                "worker_arg": ["worker.py", "literal space arg"], "worker_timeout_secs": 60,
                "allow_trusted_local": True}})
            self.assertTrue(all(r[2]["Authorization"] == "Bearer " + SECRET for r in requests))
            self.assertNotIn(SECRET, repr(self.client(url, token=SECRET)))

    def test_failures_and_cancellation_never_success_or_body_leakage(self):
        for status, error_type in [("failed", JobFailed), ("cancelled", JobCancelled)]:
            with self.subTest(status=status), server(lambda h, r: (200, reply(status), {})) as (url, _):
                client = self.client(url, token=SECRET)
                receipt = client.get(JOB_ID)
                self.assertFalse(receipt.success)
                self.assertTrue(receipt.terminal)
                self.assertNotIn(HOSTILE, repr(receipt))
                with self.assertRaises(error_type) as raised:
                    client.wait(JOB_ID)
                self.assert_safe(raised.exception)

    def test_cancel_post_confirms_exact_job_and_cancelled_state(self):
        with server(lambda h, r: (200, reply("cancelled"), {}), token=SECRET) as (url, requests):
            receipt = self.client(url, token=SECRET).cancel(JOB_ID)
            self.assertEqual(receipt.status, "cancelled")
            self.assertFalse(receipt.success)
            self.assertEqual(requests[0][:2], ("POST", "/api/v1/jobs/" + JOB_ID + "/cancel"))

    def test_cancel_pending_reply_is_not_confirmed_cancellation(self):
        with server(lambda h, r: (200, reply(), {})) as (url, _):
            with self.assertRaises(ProtocolError):
                self.client(url).cancel(JOB_ID)

    def test_malformed_or_mismatched_receipts_are_rejected(self):
        bad = [[], {}, reply(id=OTHER_ID), reply(id="../../" + HOSTILE),
               reply(status="created"), reply(status=[]), reply(type="made-up"),
               reply(result=[]), reply(result="pass"), reply(error={"message": HOSTILE}),
               reply("succeeded", result=None), reply("succeeded", error=HOSTILE),
               reply("succeeded", result={"verdict": "pass"}),
               reply("succeeded", result={**reply("succeeded")["result"], "patch": 7}),
               reply("succeeded", result={**reply("succeeded")["result"], "verdict": "fail"}),
               reply("pending", result=reply("succeeded")["result"])]
        missing = reply()
        del missing["error"]
        bad.append(missing)
        for value in bad:
            with self.subTest(value=value), server(lambda h, r: (200, value, {})) as (url, _):
                with self.assertRaises(ProtocolError) as raised:
                    self.client(url).get(JOB_ID)
                self.assert_safe(raised.exception)

    def test_submit_type_and_poll_type_must_match(self):
        with server(lambda h, r: (201, reply(type="verify"), {})) as (url, _):
            with self.assertRaises(ProtocolError):
                self.client(url).submit(job())
        with server(lambda h, r: (200, reply("running", type="generate" if len(r) == 1 else "verify"), {})) as (url, _):
            with self.assertRaises(ProtocolError):
                self.client(url).wait(JOB_ID)

    def test_failed_receipt_with_evidence_remains_failure(self):
        value = reply("failed", result={"verdict": "fail", "run_log": "a.jsonl",
                                      "evidence": "a.evidence.md", "patch": "a.patch"})
        with server(lambda h, r: (200, value, {})) as (url, _):
            self.assertEqual(self.client(url).get(JOB_ID).result.verdict, "fail")
            with self.assertRaises(JobFailed):
                self.client(url).wait(JOB_ID)

    def test_invalid_json_duplicate_keys_and_nonfinite_values_rejected(self):
        cases = [HOSTILE.encode(), b'{"id":', b'{"id":"a","id":"b"}',
                 json.dumps(reply()).replace('"result": null', '"result": NaN').encode()]
        for raw in cases:
            with self.subTest(raw=raw), server(lambda h, r: (200, raw, {})) as (url, _):
                with self.assertRaises(ProtocolError) as raised:
                    self.client(url).get(JOB_ID)
                self.assert_safe(raised.exception)

    def test_auth_and_http_errors_do_not_leak_hostile_body(self):
        for code in [401, 403, 404, 409, 429, 500, 302]:
            with self.subTest(code=code), server(lambda h, r: (code, HOSTILE.encode(), {"Location": "http://example.com/"})) as (url, requests):
                with self.assertRaises(HttpError) as raised:
                    self.client(url, token=SECRET).get(JOB_ID)
                self.assertEqual(raised.exception.status_code, code)
                self.assertEqual(len(requests), 1)
                self.assert_safe(raised.exception)
        with server(lambda h, r: (200, reply(), {}), token=SECRET) as (url, _):
            for token in [None, "wrong"]:
                with self.assertRaises(HttpError) as raised:
                    self.client(url, token=token).get(JOB_ID)
                self.assertEqual(raised.exception.status_code, 401)

    def test_response_limit_applies_to_declared_and_streamed_body(self):
        with server(lambda h, r: (200, b"x" * 300, {})) as (url, _):
            with self.assertRaises(ProtocolError):
                self.client(url, max_response_bytes=128).get(JOB_ID)
        def stream(handler, requests):
            try:
                handler.send_response(200)
                handler.end_headers()
                handler.wfile.write(b"x" * 300)
            except OSError:
                pass
            return None
        with server(stream) as (url, _):
            with self.assertRaises(ProtocolError):
                self.client(url, max_response_bytes=128).get(JOB_ID)

    def test_truncated_body_and_malformed_http_do_not_become_receipts(self):
        def truncated(handler, requests):
            body = json.dumps(reply("succeeded")).encode()
            handler.send_response(200)
            handler.send_header("Content-Length", str(len(body) + 10))
            handler.end_headers()
            handler.wfile.write(body)
            return None
        with server(truncated) as (url, _):
            with self.assertRaises(ProtocolError) as raised:
                self.client(url).get(JOB_ID)
            self.assert_safe(raised.exception)
        def broken_http(handler, requests):
            handler.wfile.write((HOSTILE + "\r\n\r\n").encode())
            return None
        with server(broken_http) as (url, _):
            with self.assertRaises(ClientError) as raised:
                self.client(url).get(JOB_ID)
            self.assert_safe(raised.exception)

    def test_running_status_cannot_regress_to_pending(self):
        with server(lambda h, r: (200, reply("running" if len(r) == 1 else "pending"), {})) as (url, _):
            with self.assertRaises(ProtocolError):
                self.client(url).wait(JOB_ID)

    def test_submit_terminal_failure_is_not_success_and_is_not_retried(self):
        for status, error_type in [("failed", JobFailed), ("cancelled", JobCancelled)]:
            with self.subTest(status=status), server(lambda h, r: (201, reply(status), {})) as (url, requests):
                with self.assertRaises(error_type):
                    self.client(url).run(job())
                self.assertEqual(len(requests), 1)

    def test_plaintext_localhost_pinned_and_proxy_environment_ignored(self):
        from unittest.mock import patch
        with server(lambda h, r: (200, reply(), {}), token=SECRET) as (url, requests):
            with patch.dict("os.environ", {"HTTP_PROXY": "http://127.0.0.1:1", "http_proxy": "http://127.0.0.1:1", "NO_PROXY": ""}):
                receipt = self.client(url.replace("127.0.0.1", "localhost"), token=SECRET).get(JOB_ID)
            self.assertFalse(receipt.success)
            self.assertEqual(len(requests), 1)

    def test_request_deadline_bounds_stalled_headers(self):
        def stalled(handler, requests):
            time.sleep(0.3)
            return 200, reply(), {}
        with server(stalled) as (url, _):
            start = time.monotonic()
            with self.assertRaises(ClientTimeout):
                self.client(url, request_timeout=0.06, total_timeout=1).get(JOB_ID)
            self.assertLess(time.monotonic() - start, 0.25)

    def test_slow_drip_response_cannot_extend_request_deadline(self):
        def drip(handler, requests):
            try:
                handler.send_response(200)
                handler.send_header("Content-Length", "100")
                handler.end_headers()
                for _ in range(100):
                    handler.wfile.write(b" ")
                    handler.wfile.flush()
                    time.sleep(0.02)
            except OSError:
                pass
            return None
        with server(drip) as (url, _):
            start = time.monotonic()
            with self.assertRaises(ClientTimeout):
                self.client(url, request_timeout=0.08, total_timeout=1).get(JOB_ID)
            self.assertLess(time.monotonic() - start, 0.3)

    def test_total_deadline_includes_submit_poll_requests_and_sleep(self):
        def slow(handler, requests):
            time.sleep(0.2)
            return (201 if handler.command == "POST" else 200), reply(), {}
        with server(slow) as (url, requests):
            start = time.monotonic()
            with self.assertRaises(ClientTimeout):
                self.client(url, request_timeout=2, total_timeout=0.65).run(job())
            self.assertLess(time.monotonic() - start, 1.5)
            self.assertEqual(sum(r[0] == "POST" for r in requests), 1)
        with server(lambda h, r: (200, reply("running"), {})) as (url, requests):
            start = time.monotonic()
            client = RustClient(url, total_timeout=0.07, poll_interval=1)
            with self.assertRaises(ClientTimeout):
                client.wait(JOB_ID)
            self.assertLess(time.monotonic() - start, 0.3)
            # A 70ms total budget can expire before the request thread is
            # scheduled on a loaded host. Zero requests is a valid timeout;
            # the deadline must prevent a second poll, not force one request.
            self.assertLessEqual(len(requests), 1)

    def test_config_and_input_refusals_happen_before_network(self):
        with server(lambda h, r: (201, reply(), {})) as (url, requests):
            with self.assertRaises(ClientError):
                RustClient(url).submit(job())
            bad_jobs = [job(allow_trusted_local=False), job(allow_trusted_local=1),
                        job(repo=""), job(spec_path=" "), job(test_command=""),
                        job(runtime="noop"), job(runtime="custom:noop"), job(runtime="custom: "),
                        job(worker_program=""), job(worker_args=(1,)), job(worker_args="args"),
                        job(worker_timeout_secs=True), job(worker_timeout_secs=0),
                        job(worker_timeout_secs=3601), job(job_type="build")]
            for value in bad_jobs:
                with self.subTest(value=value), self.assertRaises(ClientError):
                    self.client(url).submit(value)
            for invalid_id in ["../jobs", "", JOB_ID.upper(), 4, SECRET]:
                with self.subTest(id=invalid_id), self.assertRaises(ClientError):
                    self.client(url).get(invalid_id)
            self.assertEqual(requests, [])

    def test_unsafe_url_token_and_timeout_config_rejected_without_leaks(self):
        for url in ["http://example.com", "http://0.0.0.0", "http://localhost.example.com",
                    "http://127.0.0.1@evil.example", "ftp://127.0.0.1", "http://127.0.0.1/path",
                    "http://127.0.0.1?token=" + SECRET, "http://127.0.0.1#" + SECRET]:
            with self.subTest(url=url), self.assertRaises(ClientError) as raised:
                RustClient(url, token=SECRET)
            self.assert_safe(raised.exception)
        for token in ["", "bad\r\n" + SECRET, "space token", 123]:
            with self.subTest(token=token), self.assertRaises(ClientError) as raised:
                RustClient("http://127.0.0.1", token=token)
            self.assert_safe(raised.exception)
        for key in ["request_timeout", "total_timeout", "poll_interval"]:
            for value in [0, -1, True, float("inf"), float("nan")]:
                with self.subTest(key=key, value=value), self.assertRaises(ClientError):
                    RustClient("http://127.0.0.1", **{key: value})
        for value in [0, -1, True]:
            with self.assertRaises(ClientError):
                RustClient("http://127.0.0.1", max_response_bytes=value)
        RustClient("https://example.com", token=SECRET)
        RustClient("http://[::1]", token=SECRET)
        RustClient("http://localhost", token=SECRET)

    def assert_safe(self, error):
        rendered = "".join(traceback.format_exception(error)) + repr(error)
        self.assertNotIn(SECRET, rendered)
        self.assertNotIn("HOSTILE_BODY_MARKER", rendered)
        self.assertIsNone(error.__cause__)


if __name__ == "__main__":
    unittest.main()
