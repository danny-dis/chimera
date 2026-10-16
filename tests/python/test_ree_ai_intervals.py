"""Operator-authored interval oracle checks; no model/build/provider execution.

Expectations live in protected scenarios.json, never derived from original.cjs.
Only public.json is intended for candidate feedback. These tests do not establish
source-derived behavior or general program equivalence.
"""
import json
import os
from pathlib import Path
import shutil
import subprocess

import pytest


ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "examples/ree/ai-intervals"
NODE = os.environ.get("REE_TEST_NODE") or shutil.which("node") or "C:/Users/pc/bin/node.exe"


def load(name):
    path = FIXTURE / name
    assert path.is_file(), f"missing authored interval fixture: {path}"
    return json.loads(path.read_text(encoding="utf-8"))


def compact(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"), allow_nan=False)


def invoke(argv, expected):
    entry = FIXTURE / "original.cjs"
    assert entry.is_file(), f"missing authored interval fixture: {entry}"
    result = subprocess.run(
        [NODE, str(entry), *argv], cwd=ROOT, input=b"ignored stdin", capture_output=True,
        timeout=5, check=False,
    )
    assert result.returncode == 0, result.stderr
    assert result.stderr == b""
    # Exact bytes also distinguish booleans, numbers, extra fields and extra output.
    assert result.stdout == (compact(expected) + "\n").encode("utf-8")


def test_inventory_and_public_contract():
    data = load("scenarios.json")
    assert set(data) == {"schema", "scenarios"}
    assert data["schema"] == "ghost-ree-scenarios-v1"
    rows = data["scenarios"]
    assert len(rows) == 36
    assert len({row["id"] for row in rows}) == 36
    assert all(set(row) == {"id", "obligation_id", "input", "expected"} for row in rows)
    assert all(row["obligation_id"] == "interval-union-v1" for row in rows)
    assert all(isinstance(row["id"], str) and row["id"] for row in rows)
    assert len({compact(row["input"]) for row in rows}) == 36
    public = load("public.json")
    assert set(public) == {"input", "expected"}
    assert public["expected"]["ok"] is True
    assert public["expected"]["merged"]
    assert public["expected"]["covered"] > 0
    assert compact(public["expected"]) != compact({"ok": True, "merged": [], "covered": 0})
    matches = [row for row in rows if compact(row["input"]) == compact(public["input"])]
    assert len(matches) == 1
    assert compact(matches[0]["expected"]) == compact(public["expected"])
    holdouts = [row for row in rows if row["id"].startswith("holdout-")]
    assert len(holdouts) >= 12
    assert all(compact(row["input"]) != compact(public["input"]) for row in holdouts)
    contract = FIXTURE / "CONTRACT.md"
    assert contract.is_file(), f"missing authored interval fixture: {contract}"
    text = contract.read_text(encoding="utf-8")
    assert 0 < len(text) < 3500
    assert "main.cjs" in text and "write tool" in text
    assert "operator-authored" in text and "observations" in text
    # Cases and oracle remain protected; contract must not embed their identifiers.
    assert not any(row["id"] in text for row in holdouts)


@pytest.mark.parametrize("index", range(36), ids=lambda i: f"authored-{i + 1:02}")
def test_authored_scenario(index):
    row = load("scenarios.json")["scenarios"][index]
    invoke([compact(row["input"])], row["expected"])


def test_public_sample():
    public = load("public.json")
    invoke([compact(public["input"])], public["expected"])


@pytest.mark.parametrize("argv", [[], ["{}", "{}"], ["not-json", "{}"], ["{}", "{}", "{}"]])
def test_argv_arity_precedes_json(argv):
    invoke(argv, {"ok": False, "error": "ARGV"})


@pytest.mark.parametrize("text", ["", "{", "undefined", "NaN", "Infinity", '{"intervals":[]} trailing', '{"intervals":[[1,2]],}'])
def test_malformed_json(text):
    invoke([text], {"ok": False, "error": "JSON"})


def test_repeated_output_is_deterministic():
    public = load("public.json")
    for _ in range(3):
        invoke([compact(public["input"])], public["expected"])


def test_json_numeric_spelling_and_unknown_keys():
    invoke(['{"intervals":[[-0,2.0],[2e0,3]],"ignored":{"anything":true}}'],
           {"ok": True, "merged": [[0, 3]], "covered": 3})


def test_json_duplicate_keys_use_last_value():
    invoke(['{"intervals":null,"intervals":[[1,4]]}'],
           {"ok": True, "merged": [[1, 4]], "covered": 3})
