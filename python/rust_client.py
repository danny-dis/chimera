"""Standard-library client for Rust's authoritative trusted-local job API.

This module never executes a worker, verifies a patch, or invents artifacts.
Evidence paths in receipts are references supplied by Rust, not local files.
"""
from __future__ import annotations

import http.client
import ipaddress
import json
import math
import re
import socket
import ssl
import threading
import time
from dataclasses import dataclass, field
from urllib.parse import urlsplit
from uuid import UUID

_JOB_TYPES = frozenset({"analyze", "generate", "modify", "verify", "repair", "transform", "maintain"})
_STATUSES = frozenset({"pending", "running", "succeeded", "failed", "cancelled"})
_TERMINAL = frozenset({"succeeded", "failed", "cancelled"})
_RESULT_FIELDS = frozenset({"verdict", "run_log", "evidence", "patch", "branch", "worktree"})


def _check_deadline(deadline: float | None) -> None:
    if deadline is not None and time.perf_counter() >= deadline:
        raise ClientTimeout("Rust API deadline exceeded")


class ClientError(Exception):
    """Safe local/configuration/transport error; never contains remote body text."""


class ClientTimeout(ClientError):
    """The request or total operation deadline elapsed; outcome may be unknown."""


class ProtocolError(ClientError):
    """Rust returned an invalid or inconsistent receipt."""


class HttpError(ClientError):
    def __init__(self, status_code: int):
        self.status_code = status_code
        super().__init__(f"Rust API returned HTTP {status_code}")


class JobFailed(ClientError):
    def __init__(self, job_id: str):
        self.job_id = job_id
        super().__init__("Rust job failed")


class JobCancelled(ClientError):
    def __init__(self, job_id: str):
        self.job_id = job_id
        super().__init__("Rust job cancelled")


@dataclass(frozen=True)
class TrustedLocalJob:
    """Explicit host-access request. Paths/commands are interpreted by Rust."""
    repo: str = field(repr=False)
    spec_path: str = field(repr=False)
    test_command: str = field(repr=False)
    runtime: str
    worker_program: str = field(repr=False)
    worker_args: tuple[str, ...] = field(default=(), repr=False)
    worker_timeout_secs: int = 60
    allow_trusted_local: bool = False
    job_type: str = "generate"

    def to_payload(self, *, deadline: float | None = None) -> dict:
        _check_deadline(deadline)
        if self.allow_trusted_local is not True:
            raise ClientError("Explicit trusted-local host-access acknowledgement required")
        if type(self.worker_args) not in (tuple, list) or len(self.worker_args) > 128:
            raise ClientError("Worker argument collection exceeds its bounded schema")
        # Take a bounded snapshot of a mutable list; serialize the SAME
        # validated arguments even if its caller changes the original later.
        arguments = tuple(self.worker_args[:129])
        if len(arguments) > 128:
            raise ClientError("Worker argument collection exceeds its bounded schema")
        core = (self.repo, self.spec_path, self.test_command, self.worker_program,
                self.runtime, self.job_type)
        total = 0
        for value in core + arguments:
            _check_deadline(deadline)
            if type(value) is not str or len(value) > 4096:
                raise ClientError("Job string exceeds its bounded schema")
            total += len(value)
            if total > 65536:
                raise ClientError("Job request exceeds its aggregate input limit")
            if "\x00" in value:
                raise ClientError("Job strings cannot contain NUL")
        if any(not value.strip() for value in core[:4]):
            raise ClientError("Job paths, worker and test command must be nonblank strings")
        if (not self.runtime.startswith("custom:") or not self.runtime[7:].strip()
                or self.runtime[7:].strip() == "noop"):
            raise ClientError("Execution requires an executable custom worker runtime")
        if self.job_type not in _JOB_TYPES:
            raise ClientError("Unsupported job type")
        if type(self.worker_timeout_secs) is not int or not 1 <= self.worker_timeout_secs <= 3600:
            raise ClientError("Worker timeout must be an integer in 1..3600")
        _check_deadline(deadline)
        return {"type": self.job_type, "input": {
            "repo": self.repo, "spec_path": self.spec_path, "test_cmd": self.test_command,
            "runtime": self.runtime, "worker_program": self.worker_program,
            "worker_arg": list(arguments), "worker_timeout_secs": self.worker_timeout_secs,
            "allow_trusted_local": True,
        }}


@dataclass(frozen=True)
class EvidenceReceipt:
    """Opaque remote evidence references. Do not execute or trust these paths."""
    verdict: str
    run_log: str = field(repr=False)
    evidence: str = field(repr=False)
    patch: str = field(repr=False)
    branch: str | None = field(default=None, repr=False)
    worktree: str | None = field(default=None, repr=False)


@dataclass(frozen=True)
class JobReceipt:
    id: str
    job_type: str
    status: str
    result: EvidenceReceipt | None = field(repr=False)
    error_present: bool = False

    @property
    def success(self) -> bool:
        return self.status == "succeeded" and self.result is not None and self.result.verdict == "pass"

    @property
    def terminal(self) -> bool:
        return self.status in _TERMINAL


def _positive_seconds(value: float) -> float:
    if type(value) not in (int, float) or not math.isfinite(value) or value <= 0:
        raise ClientError("Deadlines and poll interval must be positive finite seconds")
    return float(value)


def _valid_id(value: str, error_type=ClientError) -> str:
    try:
        valid = type(value) is str and len(value) == 36 and str(UUID(value)) == value
    except (ValueError, AttributeError, TypeError):
        valid = False
    if not valid:
        raise error_type("Job ID must be a canonical lowercase UUID") from None
    return value


def _unique_object(pairs):
    value = {}
    for key, item in pairs:
        if key in value:
            raise ValueError("Duplicate JSON key")
        value[key] = item
    return value


def _reject_constant(value):
    raise ValueError("Nonfinite JSON number")


_MAX_RECEIPT_BYTES = 64 * 1024
_RECEIPT_FIELDS = frozenset({"id", "type", "status", "result", "error",
                             "created_at", "updated_at", "description"})


def _decode_receipt(raw: bytes, deadline: float | None) -> dict:
    """Bounded schema parser: two object levels, no arrays/numbers, small strings.

    Only individual bounded string tokens enter CPython's non-interruptible
    JSON decoder. Python scanning checks the deadline every 128 characters.
    """
    _check_deadline(deadline)
    if type(raw) is not bytes or len(raw) > _MAX_RECEIPT_BYTES:
        raise ProtocolError("Rust API receipt exceeds its structural limit")
    try:
        text = raw.decode("utf-8")
    except UnicodeError:
        raise ProtocolError("Rust API response is not valid UTF-8") from None
    pos = 0

    def whitespace():
        nonlocal pos
        while pos < len(text) and text[pos] in " \t\r\n":
            pos += 1
            if pos % 128 == 0:
                _check_deadline(deadline)

    def take(character):
        nonlocal pos
        whitespace()
        if pos >= len(text) or text[pos] != character:
            raise ProtocolError("Rust API response has invalid receipt syntax")
        pos += 1

    def string(limit=4096):
        nonlocal pos
        whitespace()
        start = pos
        take('"')
        escaped = False
        while pos < len(text):
            # A decoded code point needs at most 12 JSON source characters
            # (an escaped UTF-16 surrogate pair). Bound lexical work separately
            # from decoded length; neither quote counts as string content.
            if pos - start - 1 > limit * 12:
                raise ProtocolError("Rust API receipt string exceeds its lexical limit")
            if pos % 128 == 0:
                _check_deadline(deadline)
            character = text[pos]
            pos += 1
            if escaped:
                escaped = False
            elif character == "\\":
                escaped = True
            elif character == '"':
                try:
                    value = json.loads(text[start:pos])
                except (ValueError, UnicodeError):
                    raise ProtocolError("Rust API receipt string is invalid") from None
                _check_deadline(deadline)
                if len(value) > limit:
                    raise ProtocolError("Rust API receipt string exceeds its decoded limit")
                return value
        raise ProtocolError("Rust API receipt string is incomplete")

    def scalar():
        nonlocal pos
        whitespace()
        if text.startswith("null", pos):
            pos += 4
            return None
        return string()

    def obj(allowed, top=False):
        nonlocal pos
        take("{")
        value = {}
        whitespace()
        if pos < len(text) and text[pos] == "}":
            pos += 1
            return value
        while True:
            _check_deadline(deadline)
            key = string(128)
            if key not in allowed or key in value:
                raise ProtocolError("Rust API receipt has unknown or duplicate fields")
            take(":")
            whitespace()
            if top and key == "result" and pos < len(text) and text[pos] == "{":
                value[key] = obj(_RESULT_FIELDS)
            else:
                value[key] = scalar()
            whitespace()
            if pos < len(text) and text[pos] == "}":
                pos += 1
                return value
            take(",")

    value = obj(_RECEIPT_FIELDS, True)
    whitespace()
    if pos != len(text):
        raise ProtocolError("Rust API receipt has trailing data")
    _check_deadline(deadline)
    return value


def _receipt(raw: bytes, expected_id: str | None, expected_type: str | None,
             deadline: float | None = None) -> JobReceipt:
    value = _decode_receipt(raw, deadline)
    if not isinstance(value, dict) or not {"id", "type", "status", "result", "error"} <= value.keys():
        raise ProtocolError("Rust API response is not a job receipt")
    job_id = _valid_id(value["id"], ProtocolError)
    kind, status = value["type"], value["status"]
    if not isinstance(kind, str) or kind not in _JOB_TYPES:
        raise ProtocolError("Rust API returned an invalid job type")
    if not isinstance(status, str) or status not in _STATUSES:
        raise ProtocolError("Rust API returned an invalid job status")
    if (expected_id is not None and job_id != expected_id) or (expected_type is not None and kind != expected_type):
        raise ProtocolError("Rust API receipt does not match the requested job")
    error = value["error"]
    if error is not None and not isinstance(error, str):
        raise ProtocolError("Rust API returned an invalid error field")
    result = value["result"]
    evidence = None
    if result is not None:
        if (not isinstance(result, dict) or not {"verdict", "run_log", "evidence", "patch"} <= result.keys()
                or not result.keys() <= _RESULT_FIELDS
                or any(not isinstance(item, str) for item in result.values())):
            raise ProtocolError("Rust API returned invalid evidence result types")
        if result["verdict"] not in {"pass", "fail", "blocked", "escalated"}:
            raise ProtocolError("Rust API returned an invalid verdict")
        if any(not result[key].strip() or "\x00" in result[key] for key in ("run_log", "evidence", "patch", "branch", "worktree") if key in result):
            raise ProtocolError("Rust API returned invalid evidence references")
        evidence = EvidenceReceipt(**result)
    if status in {"pending", "running"} and (result is not None or error is not None):
        raise ProtocolError("Active Rust job contains terminal result fields")
    if status == "succeeded" and (evidence is None or evidence.verdict != "pass" or error is not None
                                  or "branch" not in result or "worktree" not in result):
        raise ProtocolError("Rust success lacks a valid terminal evidence receipt")
    # Raw server errors are deliberately discarded, not retained in exceptions.
    return JobReceipt(job_id, kind, status, evidence, error is not None)


class RustClient:
    """Synchronous authenticated job client, with total and per-request budgets.

    Never retries a POST or follows redirects. A timeout is an unknown outcome,
    not confirmation of failure/cancellation. One request thread per client can
    be active, including an OS resolver still finishing after a caller timeout.
    """
    def __init__(self, base_url: str, *, token: str | None = None,
                 allow_trusted_local: bool = False, request_timeout: float = 10,
                 total_timeout: float = 120, poll_interval: float = 0.25,
                 max_response_bytes: int = 1024 * 1024):
        try:
            parsed = urlsplit(base_url)
            host, port = parsed.hostname, parsed.port
            valid = (isinstance(base_url, str) and parsed.scheme in {"http", "https"}
                     and host is not None and parsed.username is None and parsed.password is None
                     and parsed.path in {"", "/"} and not parsed.query and not parsed.fragment
                     and not any(ch.isspace() or ord(ch) < 32 for ch in base_url)
                     and (port is None or 1 <= port <= 65535))
        except (ValueError, TypeError, AttributeError):
            valid = False
        if not valid:
            raise ClientError("API URL must be an HTTP(S) origin without credentials, path, query or fragment") from None
        if token is not None and (not isinstance(token, str) or not re.fullmatch(r"[A-Za-z0-9._~+/=-]+", token)):
            raise ClientError("Bearer token must be a nonempty header-safe token")
        try:
            loopback = ipaddress.ip_address(host).is_loopback
        except ValueError:
            loopback = host == "localhost"
        if token is not None and parsed.scheme == "http" and not loopback:
            raise ClientError("Bearer transport requires HTTPS except for loopback origins")
        if type(allow_trusted_local) is not bool:
            raise ClientError("Trusted-local opt-in must be a boolean")
        if type(max_response_bytes) is not int or not 1 <= max_response_bytes <= 16 * 1024 * 1024:
            raise ClientError("Response limit must be an integer in 1..16777216 bytes")
        self._scheme = parsed.scheme
        # Pin plaintext localhost instead of trusting DNS/proxy environment.
        self._host = "127.0.0.1" if host == "localhost" and parsed.scheme == "http" else host
        self._port = port
        self._token = token
        self._allow_trusted_local = allow_trusted_local
        self._request_timeout = _positive_seconds(request_timeout)
        self._total_timeout = _positive_seconds(total_timeout)
        self._poll_interval = _positive_seconds(poll_interval)
        self._max_response_bytes = max_response_bytes
        self._request_slot = threading.Lock()

    def __repr__(self) -> str:
        return "RustClient(authenticated=" + str(self._token is not None) + ")"

    def _deadline(self) -> float:
        return time.perf_counter() + self._total_timeout

    @staticmethod
    def _remaining(deadline: float) -> float:
        remaining = deadline - time.perf_counter()
        if remaining <= 0:
            raise ClientTimeout("Rust API deadline exceeded")
        return remaining

    def _request(self, method: str, path: str, payload: dict | None, deadline: float,
                 expected_id: str | None = None, expected_type: str | None = None) -> JobReceipt:
        request_deadline = min(deadline, time.perf_counter() + self._request_timeout)
        response_limit = min(self._max_response_bytes, _MAX_RECEIPT_BYTES)
        body = None
        if payload is not None:
            try:
                chunks = []
                size = 0
                encoder = json.JSONEncoder(allow_nan=False, ensure_ascii=True,
                                           separators=(",", ":"))
                for chunk in encoder.iterencode(payload):
                    self._remaining(request_deadline)
                    encoded = chunk.encode("ascii")
                    size += len(encoded)
                    if size > 1024 * 1024:
                        raise ClientError("Job request exceeds one MiB")
                    chunks.append(encoded)
                self._remaining(request_deadline)
                body = b"".join(chunks)
                self._remaining(request_deadline)
            except (ValueError, TypeError, UnicodeError):
                raise ClientError("Job request cannot be encoded") from None
            if len(body) > 1024 * 1024:
                raise ClientError("Job request exceeds one MiB")
        if not self._request_slot.acquire(timeout=self._remaining(request_deadline)):
            raise ClientTimeout("Rust API request deadline exceeded")
        done, cancelled = threading.Event(), threading.Event()
        answer = []
        transport = []

        def exchange():
            connection = None
            try:
                budget = self._remaining(request_deadline)
                if self._scheme == "https":
                    connection = http.client.HTTPSConnection(self._host, self._port, timeout=budget,
                                                            context=ssl.create_default_context())
                else:
                    connection = http.client.HTTPConnection(self._host, self._port, timeout=budget)
                connection.connect()
                transport.append(connection.sock)
                if cancelled.is_set():
                    return
                connection.sock.settimeout(self._remaining(request_deadline))
                headers = {"Accept": "application/json", "Content-Type": "application/json"}
                if self._token is not None:
                    headers["Authorization"] = "Bearer " + self._token
                connection.request(method, path, body=body, headers=headers)
                response = connection.getresponse()
                expected_code = 201 if method == "POST" and path == "/api/v1/jobs" else 200
                if response.status != expected_code:
                    answer.append(HttpError(response.status))
                    return  # Never read, interpolate, or follow a hostile error body.
                if response.getheader("Content-Encoding", "identity").lower() != "identity":
                    answer.append(ProtocolError("Encoded Rust API responses are unsupported"))
                    return
                declared = response.getheader("Content-Length")
                if declared is not None and (not declared.isascii() or not declared.isdigit()
                                              or int(declared) > response_limit):
                    answer.append(ProtocolError("Rust API response exceeds size limit or has invalid length"))
                    return
                data = response.read(response_limit + 1)
                if len(data) > response_limit:
                    answer.append(ProtocolError("Rust API response exceeds size limit"))
                elif declared is not None and len(data) != int(declared):
                    answer.append(ProtocolError("Rust API response body is truncated"))
                else:
                    answer.append(data)
            except (TimeoutError, ClientTimeout):
                answer.append(ClientTimeout("Rust API request deadline exceeded"))
            except Exception:
                # No exception text/chaining: TLS, HTTP and socket errors may
                # contain hostile header strings, addresses or credentials.
                answer.append(ClientError("Rust API transport failed"))
            finally:
                if connection is not None:
                    connection.close()
                self._request_slot.release()
                done.set()

        thread = threading.Thread(target=exchange, name="ghost-rust-http", daemon=True)
        try:
            thread.start()
        except RuntimeError:
            self._request_slot.release()
            raise ClientError("Rust API transport could not start") from None
        # A caller-side wall clock also bounds DNS, TLS, slow-drip headers/body,
        # unlike socket inactivity timeouts alone. No unbounded join.
        remaining = max(0, request_deadline - time.perf_counter())
        if not done.wait(remaining):
            cancelled.set()
            for sock in transport:
                try:
                    sock.shutdown(socket.SHUT_RDWR)
                    sock.close()
                except OSError:
                    pass
            raise ClientTimeout("Rust API request deadline exceeded")
        self._remaining(request_deadline)
        if not answer:
            raise ClientError("Rust API transport failed")
        if isinstance(answer[0], ClientError):
            raise answer[0] from None
        receipt = _receipt(answer[0], expected_id, expected_type, request_deadline)
        self._remaining(request_deadline)
        return receipt

    def _submit(self, job: TrustedLocalJob, deadline: float) -> JobReceipt:
        if not self._allow_trusted_local or type(job) is not TrustedLocalJob:
            raise ClientError("Client requires explicit trusted-local opt-in and typed job configuration")
        payload = job.to_payload(deadline=deadline)
        return self._request("POST", "/api/v1/jobs", payload, deadline, expected_type=job.job_type)

    def submit(self, job: TrustedLocalJob) -> JobReceipt:
        """Create once. Timeout may mean the job was accepted; never auto-retry."""
        return self._submit(job, self._deadline())

    def get(self, job_id: str) -> JobReceipt:
        job_id = _valid_id(job_id)
        return self._request("GET", "/api/v1/jobs/" + job_id, None, self._deadline(), job_id)

    def cancel(self, job_id: str) -> JobReceipt:
        """Return only a confirmed cancellation; HTTP 409 remains an error."""
        job_id = _valid_id(job_id)
        receipt = self._request("POST", "/api/v1/jobs/" + job_id + "/cancel", {}, self._deadline(), job_id)
        if receipt.status != "cancelled":
            raise ProtocolError("Rust API did not confirm cancellation")
        return receipt

    def _wait(self, job_id: str, deadline: float, initial: JobReceipt | None = None) -> JobReceipt:
        receipt = initial
        expected_type = receipt.job_type if receipt is not None else None
        was_running = False
        while True:
            self._remaining(deadline)
            if receipt is None:
                receipt = self._request("GET", "/api/v1/jobs/" + job_id, None, deadline, job_id, expected_type)
                expected_type = receipt.job_type
            if was_running and receipt.status == "pending":
                raise ProtocolError("Rust API job status regressed")
            was_running = was_running or receipt.status == "running"
            if receipt.status == "failed":
                raise JobFailed(job_id)
            if receipt.status == "cancelled":
                raise JobCancelled(job_id)
            if receipt.success:
                return receipt
            # OS sleep may return a fraction early. Never issue a poll before
            # its interval, especially when the next wake is the total deadline.
            wake = min(time.perf_counter() + self._poll_interval, deadline)
            while True:
                remaining = wake - time.perf_counter()
                if remaining <= 0:
                    break
                time.sleep(remaining)
            self._remaining(deadline)
            receipt = None

    def wait(self, job_id: str) -> JobReceipt:
        """Poll within one total budget. Only verified Rust success returns."""
        return self._wait(_valid_id(job_id), self._deadline())

    def run(self, job: TrustedLocalJob) -> JobReceipt:
        """Submit then poll using one shared total deadline, without retries."""
        deadline = self._deadline()
        receipt = self._submit(job, deadline)
        return self._wait(receipt.id, deadline, receipt)
