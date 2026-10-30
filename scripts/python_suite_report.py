"""Pytest child reporting and identity reconciliation for the Python suite gate."""
import json
from collections import Counter
import os
from pathlib import Path
import sys
import xml.etree.ElementTree as ET


class SuiteReports:
    def __init__(self, root, destination):
        self.root, self.destination = root, destination
        self.collected, self.started, self.reports, self.collection = [], [], [], []
        self.deselected = []
        self.events = destination.with_name("events.ndjson")
        self.events.open("x", encoding="utf-8").close()

    def record(self, event, **fields):
        with self.events.open("a", encoding="utf-8") as stream:
            stream.write(json.dumps({"event": event, **fields}) + "\n")

    def pytest_collection_finish(self, session):
        self.collected = [{"nodeid": item.nodeid,
                           "file": item.path.relative_to(self.root).as_posix()}
                          for item in session.items]
        self.destination.with_name("collection.json").write_text(
            json.dumps(self.collected), encoding="utf-8")

    def pytest_collectreport(self, report):
        if report.outcome != "passed":
            self.collection.append({"nodeid": report.nodeid, "outcome": report.outcome})

    def pytest_deselected(self, items):
        self.deselected.extend(item.nodeid for item in items)

    def pytest_runtest_logstart(self, nodeid, location):
        self.started.append(nodeid)
        self.record("start", nodeid=nodeid)

    def pytest_runtest_logreport(self, report):
        self.reports.append({"nodeid": report.nodeid, "when": report.when,
                             "outcome": report.outcome})
        self.record("report", **self.reports[-1])

    def pytest_sessionfinish(self, session, exitstatus):
        value = {"collected": self.collected, "started": self.started,
                 "reports": self.reports, "collection": self.collection,
                 "deselected": self.deselected,
                 "exit_code": int(exitstatus), "cwd": str(Path.cwd()),
                 "interpreter": sys.executable}
        self.destination.write_text(json.dumps(value, indent=2), encoding="utf-8")


def child(root, group, directory):
    """The capture primitive starts in its output directory; restore the repo."""
    os.chdir(root)
    sys.path[:0] = [str(root), str(root / "scripts")]
    os.environ["PYTEST_DISABLE_PLUGIN_AUTOLOAD"] = "1"
    import pytest
    return int(pytest.main([
        group, "-q", "--tb=no", "--show-capture=no", "--disable-warnings",
        "-p", "no:cacheprovider", "--junitxml=" + str(directory / "junit.xml"),
    ], plugins=[SuiteReports(root, directory / "manifest.json")]))


def reconcile(manifest, expected_files, root, exit_code):
    """Do not infer execution from collection totals or pytest's console summary."""
    problems = []
    collected = manifest["collected"]
    identities = [item["nodeid"] for item in collected]
    started = manifest["started"]
    if not identities or len(identities) != len(set(identities)):
        problems.append("zero or duplicate collected identities")
    if set(item["file"] for item in collected) != set(expected_files):
        problems.append("static test file inventory differs from collected files")
    if len(started) != len(set(started)) or set(started) != set(identities):
        problems.append("collected/executed identities differ")
    if manifest["cwd"] != str(root) or manifest["exit_code"] != exit_code:
        problems.append("child cwd or exit mismatch")
    if manifest["collection"]:
        problems.append("collection errors/skips are not suite coverage")
    if manifest["deselected"]:
        problems.append("deselected cases are not suite coverage")
    by_id = {nodeid: [] for nodeid in identities}
    for report in manifest["reports"]:
        if report["nodeid"] not in by_id:
            problems.append("report for uncollected identity")
        else:
            by_id[report["nodeid"]].append(report)
    counts = dict(collected=len(identities), executed=len(started), passed=0,
                  failed=0, errors=0, skipped=0)
    for reports in by_id.values():
        phases = {report["when"]: report["outcome"] for report in reports}
        expected = {"setup", "teardown"} | ({"call"} if phases.get("setup") == "passed" else set())
        if (set(phases) != expected or len(phases) != len(reports) or
                any(outcome not in {"passed", "failed", "skipped"} for outcome in phases.values())):
            problems.append("missing/duplicate/invalid test phase reports")
            continue
        if phases["setup"] == "failed" or phases["teardown"] != "passed":
            counts["errors"] += 1
        elif phases.get("call") == "failed":
            counts["failed"] += 1
        elif "skipped" in phases.values():
            counts["skipped"] += 1
        else:
            counts["passed"] += 1
    if sum(counts[key] for key in ("passed", "failed", "errors", "skipped")) != counts["executed"]:
        problems.append("case outcome totals do not reconcile")
    if counts["failed"] or counts["errors"] or exit_code != 0:
        problems.append("pytest failed")
    return counts, sorted(set(problems))


def junit_identity(nodeid):
    address, bracket, parameters = nodeid.partition("[")
    parts = address.split("::")
    parts[0] = parts[0].replace("/", ".").removesuffix(".py")
    parts[-1] += bracket + parameters
    return ".".join(parts[:-1]), parts[-1]


def reconcile_junit(path, manifest):
    try:
        with path.open("rb") as stream:
            raw = stream.read(24 * 1024 * 1024 + 1)
        if len(raw) > 24 * 1024 * 1024:
            return ["junit report exceeds size bound"]
        tree = ET.fromstring(raw)
    except ET.ParseError:
        return ["invalid junit report"]
    cases = tree.findall(".//testcase")
    suites = [tree] if tree.tag == "testsuite" else tree.findall(".//testsuite")
    try:
        totals = {key: sum(int(suite.attrib.get(key, "0")) for suite in suites)
                  for key in ("tests", "failures", "errors", "skipped")}
    except ValueError:
        return ["invalid junit declared counts"]
    total = totals["tests"]
    # A failing call followed by a failing teardown produces two JUnit cases.
    extra_ids = [nodeid for nodeid in manifest["started"] if
                any(r["nodeid"] == nodeid and r["when"] == "call" and r["outcome"] == "failed"
                    for r in manifest["reports"]) and
                any(r["nodeid"] == nodeid and r["when"] == "teardown" and r["outcome"] == "failed"
                    for r in manifest["reports"])]
    if total != len(cases) or total != len(manifest["started"]) + len(extra_ids):
        return ["junit case totals do not reconcile"]
    expected_ids = Counter(junit_identity(nodeid) for nodeid in manifest["started"] + extra_ids)
    if Counter((case.get("classname"), case.get("name")) for case in cases) != expected_ids:
        return ["junit case identities do not reconcile"]
    for key, tag in (("failures", "failure"), ("errors", "error"), ("skipped", "skipped")):
        if totals[key] != len(tree.findall(".//testcase/" + tag)):
            return ["junit declared outcome totals do not reconcile"]
    for outcome, tag in (("failed", "failure"), ("skipped", "skipped"), ("failed", "error")):
        phases = {"call"} if tag == "failure" else {"setup", "call"} if tag == "skipped" else {"setup", "teardown"}
        expected = sum(r["outcome"] == outcome and r["when"] in phases for r in manifest["reports"])
        if len(tree.findall(".//testcase/" + tag)) != expected:
            return ["junit outcome totals do not reconcile"]
    by_node = {nodeid: [] for nodeid in manifest["started"]}
    for report in manifest["reports"]:
        if report["outcome"] == "failed":
            by_node[report["nodeid"]].append("failure" if report["when"] == "call" else "error")
        elif report["outcome"] == "skipped":
            by_node[report["nodeid"]].append("skipped")
    expected_outcomes = Counter(
        (*junit_identity(nodeid), tag)
        for nodeid, tags in by_node.items() for tag in (tags or ["passed"]))
    actual_outcomes = Counter()
    for case in cases:
        tags = [child.tag for child in case if child.tag in {"failure", "error", "skipped"}]
        actual_outcomes.update((case.get("classname"), case.get("name"), tag)
                               for tag in (tags or ["passed"]))
    if actual_outcomes != expected_outcomes:
        return ["junit per-case outcomes do not reconcile"]
    return []
