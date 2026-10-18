"""Opt-in, native-authoritative Research lifecycle; no inference adapter."""
import re
import uuid

from bridge_common import (BridgeError, capture, check_pin, new_json, parse_json,
                           read_json, require, safe_path)


def _config(value):
    require(type(value) is dict and set(value) == {"schema_version", "research", "timeout_secs"}, "invalid bridge fields")
    require(type(value["schema_version"]) is int and value["schema_version"] == 1, "unsupported bridge schema")
    require(type(value["timeout_secs"]) is int and 1 <= value["timeout_secs"] <= 86400, "invalid timeout_secs")
    check_pin(value["research"])
    return value


def bridge_configure(root, research_pin, timeout_secs=60):
    config = _config({"schema_version": 1, "research": research_pin, "timeout_secs": timeout_secs})
    root = safe_path(root)
    try:
        root.mkdir(exist_ok=False)
        (root / "store").mkdir()
        (root / "operations").mkdir()
        (root / "dispatch").mkdir()
    except OSError as error:
        raise BridgeError(str(error)) from error
    new_json(root / "bridge.json", config)
    return config


def _arguments(root, action, extra):
    require(type(extra) in (list, tuple) and all(type(v) is str for v in extra), "literal extra arguments required")
    if action == "init":
        require(len(extra) == 4 and extra[0] == "--benchmark-root" and extra[2] == "--python", "init flag allowlist")
        benchmark = safe_path(extra[1], must_exist=True)
        python = safe_path(extra[3], must_exist=True)
        require(benchmark.is_dir() and python.is_file(), "invalid init paths")
        return ["--benchmark-root", str(benchmark), "--python", str(python)]
    if action == "export":
        require(len(extra) == 2 and extra[0] == "--output", "export flag allowlist")
        output = safe_path(extra[1])
        require(not output.exists() and (root / "store") not in output.parents and output != root / "store", "export must be new and outside native store")
        require(output.parent.is_dir(), "export parent missing")
        return ["--output", str(output)]
    require(not extra, "extra flags forbidden")
    return []


def _invoke(root, config, action, study_id, extra):
    binary = check_pin(config["research"])
    command = [str(binary), action, "--store", str(root / "store"), "--study-id", study_id, *extra]
    operation = root / "operations" / (action + "-" + uuid.uuid4().hex)
    def cancel_run():
        # Separate operation, no global lock and no execution retry. A timeout
        # or successful cancel response cannot resolve unknown child effects.
        bounded = {**config, "timeout_secs": min(5, config["timeout_secs"])}
        return _invoke(root, bounded, "cancel", study_id, [])

    try:
        result = capture(command, operation, config["timeout_secs"],
                         cancel=cancel_run if action == "run" else None)
    finally:
        check_pin(config["research"])
    require(not result["unknown_effect"] and not result["timed_out"] and not result["output_limit_exceeded"], "native output uncertain; inspect " + str(operation))
    value = parse_json(result["stdout"])
    require(type(value) is dict, "native result must be object")
    code, status = result["exit_code"], value.get("status")
    non_success = action == "run" and ((code == 4 and status == "failed") or
                  (code == 3 and status in {"cancelled", "interrupted", "blocked_unknown_effect"}))
    require(code == 0 or non_success, "native nonzero exit; inspect " + str(operation))
    if action == "status":
        require(value.get("study_id") == study_id, "native status study_id mismatch")
    return value


def native(root, action, study_id, extra=(), *, allow_trusted_local=False):
    require(type(action) is str and action in {"init", "run", "status", "cancel", "export"}, "native action forbidden")
    require(type(study_id) is str and re.fullmatch(r"[A-Za-z0-9_-]{1,64}", study_id), "invalid study_id")
    require(type(allow_trusted_local) is bool, "literal consent required")
    root = safe_path(root, must_exist=True)
    config = load_bridge(root)
    arguments = _arguments(root, action, extra)
    if action == "run":
        require(allow_trusted_local, "run requires explicit trusted-local consent")
        arguments.append("--allow-trusted-local")
        new_json(root / "dispatch" / ("study-" + study_id + ".json"),
                 {"study_id": study_id, "research": config["research"], "status": "intent", "allow_trusted_local": True})
    return _invoke(root, config, action, study_id, arguments)


def load_bridge(root):
    root = safe_path(root, must_exist=True)
    require(root.is_dir(), "bridge root must be directory")
    for name in ("store", "operations", "dispatch"):
        require(safe_path(root / name, must_exist=True).is_dir(), "missing dedicated bridge directory")
    return _config(read_json(root / "bridge.json"))
