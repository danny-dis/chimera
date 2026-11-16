"""Real-server browser-boundary qualification with authored static fixtures.

No workers or models are invoked. This is not the React/browser journey.
"""
import argparse
import hashlib
import http.client
import json
import os
from pathlib import Path
import secrets
import socket
import subprocess
import time
import unittest

SERVER = None
ROOT = None


class ConsoleBoundary(unittest.TestCase):
    def setUp(self):
        self.root = ROOT / self._testMethodName
        self.root.mkdir()
        self.ui = self.root / "ui"
        (self.ui / "assets").mkdir(parents=True)
        (self.ui / "index.html").write_text("<!doctype html><title>Authored boundary fixture</title><main>Console fixture</main>", encoding="utf-8")
        (self.ui / "assets" / "app.js").write_text("document.title='Boundary fixture';", encoding="utf-8")
        self.process = None
        self.stream = (self.root / "server.log").open("wb")
        self.token = secrets.token_urlsafe(32)
        with socket.socket() as listener:
            listener.bind(("127.0.0.1", 0))
            self.port = listener.getsockname()[1]

    def tearDown(self):
        if self.process is not None:
            self.process.terminate()
            try:
                self.process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait(timeout=10)
        self.stream.close()

    def start(self, token=True, host="127.0.0.1"):
        env = {key: value for key, value in os.environ.items() if key not in {"GHOST_ALLOW_TRUSTED_LOCAL", "GHOST_API_TOKEN", "GHOST_UI_DIR", "GHOST_REE_CONFIG"}}
        env.update(HOST=host, PORT=str(self.port), JOB_STORE_ROOT=str(self.root / "jobs"), WORKSPACE_ROOT=str(self.root / "workspaces"), GHOST_RUNS_DIR=str(self.root / "runs"), GHOST_UI_DIR=str(self.ui), TEMP=str(ROOT), TMP=str(ROOT), TMPDIR=str(ROOT))
        if token:
            env["GHOST_API_TOKEN"] = self.token
        self.process = subprocess.Popen([str(SERVER)], cwd=self.root, env=env, stdin=subprocess.DEVNULL, stdout=self.stream, stderr=subprocess.STDOUT)
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline and self.process.poll() is None:
            try:
                if self.request("GET", "/health")[0] == 200:
                    return True
            except (OSError, http.client.HTTPException):
                pass
            time.sleep(0.1)
        return False

    def request(self, method, path, headers=None, body=None):
        client = http.client.HTTPConnection("127.0.0.1", self.port, timeout=4)
        try:
            client.request(method, path, body=body, headers=headers or {})
            response = client.getresponse()
            return response.status, dict((key.lower(), value) for key, value in response.getheaders()), response.read()
        finally:
            client.close()

    def test_missing_token_refuses_ui_startup(self):
        self.assertFalse(self.start(token=False), "UI mode must refuse startup without a token")
        self.assertIsNotNone(self.process.poll())

    def test_ui_requires_numeric_loopback_bind(self):
        self.assertFalse(self.start(host="0.0.0.0"), "UI mode must refuse a remote bind even with a token")
        self.assertIsNotNone(self.process.poll())

    def test_static_routes_and_security_headers(self):
        self.assertTrue(self.start())
        for path in ["/", "/jobs", "/system", "/jobs/11111111-1111-4111-8111-111111111111"]:
            status, headers, body = self.request("GET", path)
            self.assertEqual(status, 200, path)
            self.assertIn(b"Console fixture", body)
            self.assertIn("default-src 'self'", headers.get("content-security-policy", ""))
            self.assertEqual(headers.get("x-content-type-options"), "nosniff")
            self.assertEqual(headers.get("cache-control"), "no-store")
        status, _, body = self.request("HEAD", "/jobs")
        self.assertEqual((status, body), (200, b""))
        self.assertEqual(self.request("GET", "/assets/app.js")[0], 200)

    def test_unknown_api_or_asset_never_returns_spa(self):
        self.assertTrue(self.start())
        for path in ["/api/missing", "/api/v1/nope", "/assets/missing.js", "/other", "/jobs/not-a-uuid", "/assets/../index.html", "/assets/%2e%2e/index.html", "/assets/..%5cindex.html"]:
            status, _, body = self.request("GET", path)
            self.assertEqual(status, 404, path)
            self.assertNotIn(b"Console fixture", body)

    def test_all_mutations_are_blocked_in_ui_mode(self):
        self.assertTrue(self.start())
        headers = {"Authorization": "Bearer " + self.token, "Content-Type": "application/json"}
        for method in ["POST", "PUT", "PATCH", "DELETE", "OPTIONS"]:
            self.assertEqual(self.request(method, "/api/v1/jobs", headers, b"{}")[0], 405, method)
        self.assertEqual(list((self.root / "jobs").glob("*.json")), [])

    def test_host_origin_and_cross_site_are_rejected(self):
        self.assertTrue(self.start())
        cases = [{"Host": "evil.invalid"}, {"Origin": "https://evil.invalid"}, {"Origin": "null"}, {"Sec-Fetch-Site": "cross-site"}, {"Sec-Fetch-Site": "same-site"}]
        for headers in cases:
            self.assertEqual(self.request("GET", "/", headers)[0], 403, headers)
        self.assertEqual(self.request("GET", "/", {"Origin": f"http://127.0.0.1:{self.port}", "Sec-Fetch-Site": "same-origin"})[0], 200)

    def test_new_api_auth_and_readiness(self):
        self.assertTrue(self.start())
        for path in ["/api/v1/capabilities", "/api/v1/console/jobs", "/api/v1/console/openapi.json"]:
            self.assertEqual(self.request("GET", path)[0], 401, path)
            self.assertEqual(self.request("GET", path, {"Authorization": "Bearer wrong"})[0], 401, path)
            self.assertEqual(self.request("GET", path, {"Authorization": "Bearer " + self.token})[0], 200, path)
        _, _, body = self.request("GET", "/api/v1/capabilities", {"Authorization": "Bearer " + self.token})
        data = json.loads(body)
        self.assertFalse(data["execution"]["enabled"])
        self.assertEqual(data["console_mode"], "read_only")
        self.assertNotIn(self.token.encode(), body)


def main():
    global SERVER, ROOT
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--server", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--test", action="append")
    args = parser.parse_args()
    SERVER = args.server.resolve(strict=True)
    ROOT = args.output.resolve()
    if not args.output.is_absolute() or ROOT.exists():
        parser.error("output must be a fresh absolute directory")
    ROOT.mkdir(parents=True)
    suite = unittest.TestSuite(ConsoleBoundary(name) for name in args.test) if args.test else unittest.defaultTestLoader.loadTestsFromTestCase(ConsoleBoundary)
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    receipt = {"passed": result.wasSuccessful(), "tests": result.testsRun, "failures": len(result.failures), "errors": len(result.errors), "server": str(SERVER), "server_sha256": hashlib.file_digest(SERVER.open("rb"), "sha256").hexdigest(), "scope": "authored-static-fixture HTTP boundary, no React browser or model execution"}
    (ROOT / "receipt.json").write_text(json.dumps(receipt, indent=2), encoding="utf-8")
    print(json.dumps(receipt))
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    raise SystemExit(main())
