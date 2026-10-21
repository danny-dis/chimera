"""Rebuild/validate REA release inventory; Python stdlib plus one explicit Node import.

No target execution, setup, device access or qualification is performed. Source git
objects and installed release bytes have separate identities; version is not parity.
"""
import argparse
import hashlib
import io
import json
from pathlib import Path
import subprocess
import tarfile

PIN = "f75b1a416ba67b8421e7dbd248160afedb79581f"
VERSION = "6.4.0"
ROOT = Path(__file__).resolve().parents[1]
EFFECTS = {"mutatesTarget", "mutatesSession", "writesFilesystem", "launchesProcess",
           "accessesNetwork", "changesUiState", "mayDiscardData", "idempotent"}
NODE = r'''
import fs from 'node:fs';
import path from 'node:path';
import {pathToFileURL} from 'node:url';
import {createRequire} from 'node:module';
import {execFileSync} from 'node:child_process';
const [pkg, source, pin] = process.argv.slice(2);
const load = p => import(pathToFileURL(path.join(pkg,p)).href);
const {TOOL_CONTRACTS} = await load('dist/contracts/toolContracts.js');
const cli = await load('dist/cliCommandNames.js');
const require = createRequire(path.join(pkg,'package.json'));
const {z} = require('zod');
const sourceText = execFileSync('git',['-C',source,'show',pin+':src/cliCommandNames.ts'],{encoding:'utf8',maxBuffer:8*1024*1024});
const sourceCli = await import('data:text/javascript;base64,'+Buffer.from(sourceText).toString('base64'));
const pick = x => Object.fromEntries(['CLI_COMMANDS','CLI_COMMAND_NAMES','CLI_COMMAND_ALIASES','CLI_COMMAND_TOOL_ALIASES','MCP_TOOLS_WITHOUT_DEDICATED_CLI'].map(k=>[k,x[k]]));
const contracts = TOOL_CONTRACTS.map(c => {
 let input_schema, schema_conversion_error=null;
 try { input_schema=z.toJSONSchema(c.inputSchema); }
 catch(e) { schema_conversion_error=String(e.message);input_schema=z.toJSONSchema(c.inputSchema,{unrepresentable:'any'}); }
 return {name:c.name,title:c.title,kind:c.kind,description:c.description,effects:c.effects,
 annotations:c.annotations,examples:c.examples,input_schema,schema_conversion_error,
 required_inputs:Object.entries(c.inputSchema.shape??{}).filter(([k,v])=>!v.isOptional()).map(([k])=>k)};
});
console.log(JSON.stringify({contracts,cli:pick(cli),source_cli:pick(sourceCli),node_version:process.version,package:JSON.parse(fs.readFileSync(path.join(pkg,'package.json'),'utf8'))}));
'''


def sha256(value):
    return hashlib.sha256(value).hexdigest()


def check(condition, message):
    if not condition:
        raise ValueError(message)


def mapping(definitions, names):
    """Exact declared aliases, otherwise conventional hyphen/underscore identity."""
    result = []
    for command in definitions["CLI_COMMAND_NAMES"] + definitions["CLI_COMMAND_ALIASES"]:
        candidates = definitions["CLI_COMMAND_TOOL_ALIASES"].get(command, [command.replace("-", "_")])
        operations = [name for name in candidates if name in names]
        result.append({"command": command, "alias": command in definitions["CLI_COMMAND_ALIASES"],
                       "declared_candidates": candidates, "operations": operations,
                       "classification": "tool-backed" if operations else "cli-only",
                       "effects": None, "prerequisites_status": "not-independently-qualified"})
    return result


def reconcile(release, source, names):
    return {"release_equals_source": release == source,
            "source_only_cli": sorted(set(source["CLI_COMMAND_NAMES"]) - set(release["CLI_COMMAND_NAMES"])),
            "release_only_cli": sorted(set(release["CLI_COMMAND_NAMES"]) - set(source["CLI_COMMAND_NAMES"])),
            "source_only_mcp_without_cli": sorted(set(source["MCP_TOOLS_WITHOUT_DEDICATED_CLI"]) - set(release["MCP_TOOLS_WITHOUT_DEDICATED_CLI"])),
            "source_cli": mapping(source, names),
            "source_only_cli_status": "blocked-installed-release-has-no-command",
            "source_only_mcp_status": "blocked-installed-release-has-no-contract"}


def source_archive(source):
    raw = subprocess.run(["git", "-C", str(source), "archive", PIN, "src", "package.json"],
                         check=True, capture_output=True).stdout
    with tarfile.open(fileobj=io.BytesIO(raw)) as archive:
        return {member.name: archive.extractfile(member).read()
                for member in archive.getmembers() if member.isfile()}


def validate_files(root, entries):
    root = Path(root).resolve()
    for entry in entries:
        relative = Path(entry["path"])
        check(not relative.is_absolute() and ".." not in relative.parts, "unsafe source path")
        target = (root / relative).resolve()
        check(target.is_relative_to(root), "source escapes root")
        check(target.is_file() and sha256(target.read_bytes()) == entry["sha256"],
              "source hash mismatch: " + entry["path"])


def validate(data):
    check(data["schema_version"] == 1, "unknown schema")
    check(data["research_source"]["git_commit"] == PIN, "wrong source pin")
    check(data["installed_release"]["version"] == VERSION, "wrong package version")
    operations = data["operations"]
    names = {x["name"] for x in operations}
    check(len(operations) == len(names) == 170, "incomplete/duplicate release contracts")
    check(data["cli"] == mapping(data["release_cli_definitions"], names), "CLI mapping changed")
    expected = reconcile(data["release_cli_definitions"], data["source_cli_definitions"], names)
    check(data["source_reconciliation"] == expected, "source reconciliation changed")
    used = {name for command in data["cli"] for name in command["operations"]}
    declared = set(data["release_cli_definitions"]["MCP_TOOLS_WITHOUT_DEDICATED_CLI"])
    check(names - used == declared, "unreconciled CLI/MCP-only operations")
    for operation in operations:
        name = operation["name"]
        check(set(operation["effects"]) == EFFECTS and
              all(type(v) is bool for v in operation["effects"].values()), "invalid effects")
        check(operation["cli_commands"] == [c["command"] for c in data["cli"] if name in c["operations"]], "operation mapping changed")
        check(operation["mcp_only"] == (name in declared), "MCP status changed")
        check(operation["qualified"] is False and operation["qualification_receipts"] == [], "catalog is not qualification")
        check(operation["source_ids"] and operation["prerequisites"]["qualification"] == "unverified", "missing provenance/prerequisites")
    counts = {"release_contracts": len(operations), "release_cli_commands": len(data["release_cli_definitions"]["CLI_COMMAND_NAMES"]),
              "release_cli_aliases": len(data["release_cli_definitions"]["CLI_COMMAND_ALIASES"]),
              "release_mcp_only": len(declared), "release_cli_only": sum(not c["operations"] for c in data["cli"]),
              "source_cli_commands": len(data["source_cli_definitions"]["CLI_COMMAND_NAMES"]),
              "source_mcp_without_dedicated_cli": len(data["source_cli_definitions"]["MCP_TOOLS_WITHOUT_DEDICATED_CLI"]),
              "qualified_operations": 0}
    check(data["counts"] == counts, "incorrect totals")
    return counts


def build(node, package, source):
    package, source = Path(package).resolve(), Path(source).resolve()
    imported = json.loads(subprocess.run([str(node), "--input-type=module", "-", str(package), str(source), PIN],
                                        input=NODE, text=True, encoding="utf-8", capture_output=True, check=True).stdout)
    check(imported["package"]["version"] == VERSION, "wrong installed release")
    sources = source_archive(source)
    research = [{"path": p, "sha256": sha256(raw)} for p, raw in sorted(sources.items())
                if p.startswith("src/contracts/") or "cli" in p.lower() or p == "package.json"]
    installed = [{"path": str(p.relative_to(package)).replace("\\", "/"), "sha256": sha256(p.read_bytes())}
                 for p in sorted((package / "dist").rglob("*.js"))]
    installed.append({"path": "package.json", "sha256": sha256((package / "package.json").read_bytes())})
    lock = json.loads((package.parent.parent / "package-lock.json").read_text(encoding="utf-8"))
    release = lock["packages"]["node_modules/rea-agents"]
    names = {x["name"] for x in imported["contracts"]}
    cli = mapping(imported["cli"], names)
    operations = []
    contract_texts = {record["path"]: (package / record["path"]).read_text(encoding="utf-8")
                      for record in installed if "/contracts/" in record["path"]}
    for contract in imported["contracts"]:
        name = contract["name"]
        references = [path for path, text in contract_texts.items() if ('"' + name + '"') in text]
        source_references = [p for p, raw in sources.items() if p.startswith("src/contracts/") and
                             ('"' + name + '"').encode() in raw]
        operations.append({**contract,
            "source_ids": ["npm:rea-agents@6.4.0:" + p for p in references] +
                          ["git:" + PIN + ":" + p for p in sorted(source_references)],
            "cli_commands": [x["command"] for x in cli if name in x["operations"]],
            "mcp_only": name in imported["cli"]["MCP_TOOLS_WITHOUT_DEDICATED_CLI"],
            "prerequisites": {"required_inputs": contract["required_inputs"],
                "upstream_declaration": contract["description"],
                "dedicated_upstream_prerequisite_field": None,
                "qualification": "unverified",
                "admission_gates": ["explicit scope and per-effect authorization", "exact provider/environment readiness",
                    "trusted local inputs or independently qualified isolation", "operation-specific platform, tool and license checks"]},
            "qualified": False, "qualification_receipts": []})
    data = {"schema_version": 1,
        "research_source": {"repository": "https://github.com/morluto/rea", "git_commit": PIN, "files": research},
        "installed_release": {"name": "rea-agents", "version": VERSION, "resolved": release["resolved"],
                              "integrity": release["integrity"], "files": installed},
        "extractor": {"node_version": imported["node_version"], "method": "dynamic import of actual installed TOOL_CONTRACTS and CLI exports"},
        "schema_note": "JSON Schema is a structural projection, not exact Zod refinements/transforms. Conversion errors retained; exact installed source hashes bind authoritative definitions.",
        "release_cli_definitions": imported["cli"], "source_cli_definitions": imported["source_cli"],
        "cli": cli, "operations": operations,
        "source_reconciliation": reconcile(imported["cli"], imported["source_cli"], names)}
    data["counts"] = {"release_contracts": len(operations), "release_cli_commands": len(imported["cli"]["CLI_COMMAND_NAMES"]),
        "release_cli_aliases": len(imported["cli"]["CLI_COMMAND_ALIASES"]),
        "release_mcp_only": len(imported["cli"]["MCP_TOOLS_WITHOUT_DEDICATED_CLI"]),
        "release_cli_only": sum(not c["operations"] for c in cli),
        "source_cli_commands": len(imported["source_cli"]["CLI_COMMAND_NAMES"]),
        "source_mcp_without_dedicated_cli": len(imported["source_cli"]["MCP_TOOLS_WITHOUT_DEDICATED_CLI"]), "qualified_operations": 0}
    validate(data)
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--node", type=Path)
    parser.add_argument("--package", type=Path)
    parser.add_argument("--source", type=Path)
    parser.add_argument("--output", type=Path, default=ROOT / "tasks/ree/parity.json")
    parser.add_argument("--check", action="store_true", help="validate without rewriting; when paths are supplied also compare imported definitions and pinned git bytes")
    args = parser.parse_args()
    if args.check:
        data = json.loads(args.output.read_text(encoding="utf-8"))
        validate(data)
        if args.package:
            validate_files(args.package, data["installed_release"]["files"])
        if args.source:
            sources = source_archive(args.source)
            for record in data["research_source"]["files"]:
                check(sha256(sources[record["path"]]) == record["sha256"], "pinned git blob mismatch")
        if args.node and args.package and args.source:
            check(build(args.node, args.package, args.source) == data, "imported contract drift")
    else:
        check(args.node and args.package and args.source, "explicit --node --package --source required")
        data = build(args.node, args.package, args.source)
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(validate(data), sort_keys=True))


if __name__ == "__main__":
    main()
