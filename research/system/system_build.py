"""Bind selected native artifacts to one trusted-local combined Cargo build.

Logs and hashes establish cooperative local provenance, not signed compiler or
hostile-writer execution attestation. The complete consuming tests are separate.
"""
from pathlib import Path
import re

from bridge_common import check_pin, file_pin, parse_json, read_bytes, read_json, require, safe_path

NAMES = {'factory': 'ghost-cli', 'research': 'ghost-research',
         'observer': 'ghost-ree-observe', 'native': 'ghost-ree-native'}


def native_inventory(root):
    root = safe_path(root, must_exist=True)
    paths = [root / 'Cargo.lock', root / 'Cargo.toml']
    paths += sorted((root / 'crates').rglob('Cargo.toml'))
    paths += sorted((root / 'crates').rglob('*.rs'))
    return {p.relative_to(root).as_posix(): file_pin(p)['sha256'][7:] for p in paths}


def verify_component_build(receipt, expected_root):
    value = read_json(receipt)
    require(type(value.get('schema_version')) is int and value['schema_version'] == 1
            and value.get('state') == 'passed' and value.get('passed') is True,
            'combined component build did not pass')
    root = safe_path(value.get('source_root'), must_exist=True)
    require(root == safe_path(expected_root, must_exist=True), 'wrong combined source root')
    sources = value.get('source_before')
    require(type(sources) is dict and sources and sources == value.get('source_after'),
            'native source changed during build')
    require(all(type(p) is str and type(h) is str and re.fullmatch('[0-9a-f]{64}', h)
                for p, h in sources.items()), 'invalid native source manifest')
    require(sources == native_inventory(root), 'native source set or bytes changed since build')
    log_pin = value.get('build_log')
    require(type(log_pin) is dict and set(log_pin) == {'path', 'sha256'}, 'invalid build log pin')
    actual = file_pin(log_pin['path'])
    require(actual['sha256'] == log_pin['sha256'], 'build log bytes changed')
    events = []
    for line in read_bytes(log_pin['path']).splitlines():
        try:
            event = parse_json(line)
        except Exception:
            continue  # Cargo's diagnostic text can accompany its JSON stream.
        if type(event) is dict and event.get('reason') == 'compiler-artifact':
            events.append(event)
    binaries = value.get('binaries')
    require(type(binaries) is dict and set(binaries) == set(NAMES), 'missing combined binary roles')
    pins = {}
    for role, name in NAMES.items():
        entry = binaries[role]
        require(type(entry) is dict and set(entry) == {'path', 'sha256', 'byte_len', 'compiler_artifact'},
                'invalid combined binary entry')
        pin = {k: entry[k] for k in ('path', 'sha256', 'byte_len')}
        check_pin(pin)
        event = entry['compiler_artifact']
        require(event in events and event.get('target', {}).get('name') == name
                and event.get('target', {}).get('kind') == ['bin']
                and event.get('profile', {}).get('test') is False
                and type(event.get('executable')) is str and event['executable'],
                'binary missing its actual Cargo compiler-artifact record')
        pins[role] = pin
    require(file_pin(log_pin['path']) == actual and sources == native_inventory(root),
            'combined source or build log drift during readback')
    return pins
