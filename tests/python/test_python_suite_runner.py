"""Executable, miniature-repository regressions for the C01 suite gate."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

import pytest

ROOT = Path(__file__).resolve().parents[2]
GROUPS = (
    "tests/python", "research/context-selection/tests", "research/proposer/tests",
    "research/benchmarks/tests", "research/qualification/tests", "research/factory-bridge/tests",
)


@pytest.fixture
def repository(tmp_path):
    root = tmp_path / "repository"
    (root / "scripts").mkdir(parents=True)
    for name in ("verify_python_suite.py", "python_suite_report.py"):
        source = ROOT / "scripts" / name
        if source.exists():
            shutil.copyfile(source, root / "scripts" / name)
    bridge = root / "research/factory-bridge/bridge_common.py"
    bridge.parent.mkdir(parents=True)
    shutil.copyfile(ROOT / "research/factory-bridge/bridge_common.py", bridge)
    for group in GROUPS:
        directory = root / group
        directory.mkdir(parents=True, exist_ok=True)
        (directory / "test_sample.py").write_text(
            "import unittest\nimport pytest\n"
            "@pytest.mark.parametrize('value', [1, 2])\n"
            "def test_function(value):\n    assert value > 0\n"
            "class Legacy(unittest.TestCase):\n"
            "    def test_method(self):\n        self.assertTrue(True)\n",
            encoding="utf-8",
        )
    subprocess.run(["git", "init", "-q", str(root)], check=True, timeout=20)
    return root


def run_suite(root, output=None, *options):
    output = output or root.parent / "evidence"
    result = subprocess.run(
        [sys.executable, str(root / "scripts/verify_python_suite.py"),
         "--output", str(output), *options],
        cwd=root.parent, capture_output=True, text=True, timeout=240,
    )
    report_file = output / "result.json"
    report = json.loads(report_file.read_text()) if report_file.exists() else None
    return result, report, output


def test_collects_parametrized_functions_and_unittest_in_every_group(repository):
    result, report, output = run_suite(repository)
    assert result.returncode == 0, result.stderr
    assert report is not None, "suite must retain its terminal report"
    assert report["passed"] is True
    assert report["counts"] == dict(collected=18, executed=18, passed=18, failed=0, errors=0, skipped=0)
    assert [group["root"] for group in report["groups"]] == list(GROUPS)
    assert report["source_before"] == report["source_after"]
    for group in report["groups"]:
        assert group["counts"]["collected"] == 3
        assert group["command"][0] == sys.executable
        directory = output / group["evidence"]
        manifest = json.loads((directory / "manifest.json").read_text())
        assert manifest["cwd"] == str(repository)
        assert len(manifest["collected"]) == len(manifest["started"]) == 3
        assert (directory / "junit.xml").is_file()
        assert (directory / "process.json").is_file()
        assert (directory / "stdout.log").is_file()
        assert (directory / "stderr.log").is_file()


@pytest.fixture
def api(monkeypatch):
    monkeypatch.syspath_prepend(str(ROOT / "scripts"))
    import verify_python_suite
    return verify_python_suite


def test_source_identity_binds_git_head(repository, api):
    output = repository.parent / "identity"
    output.mkdir()
    monkey_root = api.ROOT
    api.ROOT = repository
    try:
        identity = api.source_identity(output, "before", 20)
    finally:
        api.ROOT = monkey_root
    assert "head" in identity, "raw files alone do not bind the Git source identity"


def test_deselected_cases_cannot_silently_pass(repository, api, monkeypatch):
    (repository / "pytest.ini").write_text("[pytest]\naddopts = -k test_function\n")
    output = repository.parent / "deselected"
    output.mkdir()
    monkeypatch.setattr(api, "ROOT", repository)
    group = api.run_group(GROUPS[0], 0, ["tests/python/test_sample.py"], output, 60, 65536)
    assert group["passed"] is False
    assert "deselected" in " ".join(group["problems"])


@pytest.mark.parametrize("xml", ['<testsuites><testsuite tests="0"/></testsuites>', '<broken>'])
def test_junit_tampering_is_not_accepted(repository, api, monkeypatch, xml):
    output = repository.parent / "junit"
    output.mkdir()
    original = api.captured
    def tamper(*args, **kwargs):
        result = original(*args, **kwargs)
        (args[1] / "junit.xml").write_text(xml)
        return result
    monkeypatch.setattr(api, "ROOT", repository)
    monkeypatch.setattr(api, "captured", tamper)
    group = api.run_group(GROUPS[0], 0, ["tests/python/test_sample.py"], output, 60, 65536)
    assert group["passed"] is False
    assert "junit" in " ".join(group["problems"]).lower()


@pytest.mark.parametrize("body, expected", [
    ("def test_bad(): assert False\n", {"failed": 1}),
    ("import pytest\ndef test_skip(): pytest.skip('optional')\n", {"skipped": 1}),
    ("import pytest\n@pytest.fixture(autouse=True)\ndef broken(): raise RuntimeError('setup')\ndef test_error(): pass\n", {"errors": 1}),
    ("import unavailable_c01_dependency\n", {"collected": 0}),
    ("def helper_only(): pass\n", {"collected": 0}),
])
def test_outcomes_and_missing_coverage(repository, api, monkeypatch, body, expected):
    (repository / GROUPS[0] / "test_sample.py").write_text(body)
    output = repository.parent / "outcomes"
    output.mkdir()
    monkeypatch.setattr(api, "ROOT", repository)
    result = api.run_group(GROUPS[0], 0, ["tests/python/test_sample.py"], output, 60, 65536)
    for key, count in expected.items():
        assert result["counts"][key] == count
    assert result["passed"] is (expected == {"skipped": 1})
    assert (output / "group-00/process.json").is_file()


@pytest.mark.parametrize("failure", ["timeout", "overflow", "missing_pytest"])
def test_uncertain_and_dependency_failures_retain_evidence(repository, api, monkeypatch, failure):
    if failure == "missing_pytest":
        (repository / "pytest.py").write_text("raise ModuleNotFoundError('pytest unavailable')\n")
    else:
        body = ("import time\ndef test_sleep(): time.sleep(30)\n" if failure == "timeout" else
                "import os\ndef test_loud(): os.write(1, b'x' * 100000)\n")
        (repository / GROUPS[0] / "test_sample.py").write_text(body)
        if failure == "overflow":
            (repository / "pytest.ini").write_text("[pytest]\naddopts = -s\n")
    output = repository.parent / "failures"
    output.mkdir()
    monkeypatch.setattr(api, "ROOT", repository)
    result = api.run_group(GROUPS[0], 0, ["tests/python/test_sample.py"], output,
                           0.2 if failure == "timeout" else 60, 1024)
    assert result["passed"] is False
    process = json.loads((output / "group-00/process.json").read_text())
    if failure != "missing_pytest":
        assert process["unknown_effect"] is True
        assert process["timed_out" if failure == "timeout" else "output_limit_exceeded"] is True
    for stream in ("stdout", "stderr"):
        assert (output / "group-00" / (stream + ".bin")).stat().st_size <= 1024


@pytest.mark.parametrize("missing", ["root", "files"])
def test_static_inventory_requires_all_six_roots(repository, api, monkeypatch, missing):
    directory = repository / GROUPS[-1]
    (directory / "test_sample.py").unlink()
    if missing == "root":
        directory.rmdir()
    monkeypatch.setattr(api, "ROOT", repository)
    with pytest.raises(ValueError, match="zero static test inventory"):
        api.test_inventory()


def manifest_for(root):
    return {"collected": [{"nodeid": "test_a.py::test_a", "file": "test_a.py"}],
            "started": ["test_a.py::test_a"], "collection": [], "deselected": [],
            "reports": [{"nodeid": "test_a.py::test_a", "when": phase, "outcome": "passed"}
                        for phase in ("setup", "call", "teardown")],
            "cwd": str(root), "exit_code": 0}


def test_junit_identities_cannot_be_replaced_with_another_passing_case(api, tmp_path):
    manifest = manifest_for(tmp_path)
    path = tmp_path / "junit.xml"
    path.write_text('<testsuites><testsuite tests="1" failures="0" errors="0" skipped="0">'
                    '<testcase classname="test_other" name="test_other"/>'
                    '</testsuite></testsuites>')
    assert api.reconcile_junit(path, manifest), "same totals cannot replace exact case identities"


def test_junit_declared_outcomes_must_match_case_records(api, tmp_path):
    manifest = manifest_for(tmp_path)
    path = tmp_path / "junit.xml"
    path.write_text('<testsuites><testsuite tests="1" failures="1" errors="0" skipped="0">'
                    '<testcase classname="test_a" name="test_a"/>'
                    '</testsuite></testsuites>')
    assert api.reconcile_junit(path, manifest), "declared failures cannot disappear from case records"


def test_junit_outcomes_are_bound_to_each_identity(api, tmp_path):
    ids = ["test_swap.py::test_a", "test_swap.py::test_b"]
    manifest = {"started": ids, "reports": [
        {"nodeid": ids[0], "when": phase, "outcome": "passed"}
        for phase in ("setup", "call", "teardown")] + [
        {"nodeid": ids[1], "when": "setup", "outcome": "skipped"},
        {"nodeid": ids[1], "when": "teardown", "outcome": "passed"}]}
    path = tmp_path / "junit.xml"
    path.write_text('<testsuites><testsuite tests="2" failures="0" errors="0" skipped="1">'
                    '<testcase classname="test_swap" name="test_a"><skipped/></testcase>'
                    '<testcase classname="test_swap" name="test_b"/>'
                    '</testsuite></testsuites>')
    assert api.reconcile_junit(path, manifest), "swapped per-case outcomes cannot pass"


def test_progress_survives_before_terminal_manifest(api, tmp_path):
    from types import SimpleNamespace
    from python_suite_report import SuiteReports
    destination = tmp_path / "manifest.json"
    plugin = SuiteReports(tmp_path, destination)
    item = SimpleNamespace(nodeid="test_a.py::test_a", path=tmp_path / "test_a.py")
    plugin.pytest_collection_finish(SimpleNamespace(items=[item]))
    plugin.pytest_runtest_logstart(item.nodeid, None)
    plugin.pytest_runtest_logreport(SimpleNamespace(nodeid=item.nodeid, when="setup", outcome="passed"))
    assert not destination.exists(), "no terminal manifest before session completion"
    collected = json.loads((tmp_path / "collection.json").read_text())
    assert collected[0]["nodeid"] == item.nodeid
    events = [json.loads(line) for line in (tmp_path / "events.ndjson").read_text().splitlines()]
    assert events[-1] == {"event": "report", "nodeid": item.nodeid, "when": "setup", "outcome": "passed"}


@pytest.mark.parametrize("mutation", ["started", "reports", "inventory", "duplicate", "exit", "collection"])
def test_report_identity_and_phase_reconciliation(api, tmp_path, mutation):
    manifest = manifest_for(tmp_path)
    expected = ["test_a.py"]
    if mutation in ("started", "reports"):
        manifest[mutation].pop()
    elif mutation == "inventory":
        expected.append("test_omitted.py")
    elif mutation == "duplicate":
        manifest["reports"].append(dict(manifest["reports"][0]))
    elif mutation == "exit":
        manifest["exit_code"] = 1
    else:
        manifest["collection"] = [{"nodeid": "missing", "outcome": "failed"}]
    _, problems = api.reconcile(manifest, expected, tmp_path, 0)
    assert problems


def test_source_drift_fails_and_evidence_is_not_source(repository, api, monkeypatch):
    output = repository / ".agent-work/evidence"
    monkeypatch.setattr(api, "ROOT", repository)
    def mutate(group, index, inventory, evidence, timeout, limit):
        (repository / "scripts/new_source.py").write_text("changed = True\n")
        return {"root": group, "passed": True, "counts": dict.fromkeys(api.COUNT_KEYS, 0)}
    monkeypatch.setattr(api, "run_group", mutate)
    for name in ("requirements-test.txt", ".github/workflows/ci.yml"):
        path = repository / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("# pinned source\n")
    result = api.run(output, 30, 65536)
    assert result["passed"] is False
    assert "source drift during suite" in result["problems"]
    assert "requirements-test.txt" in result["source_before"]["files"]
    assert ".github/workflows/ci.yml" in result["source_before"]["files"]
    assert not any(".agent-work" in name for name in result["source_after"]["files"])
    with pytest.raises(FileExistsError):
        api.run(output, 30, 65536)
