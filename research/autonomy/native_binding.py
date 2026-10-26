"""Reuse an existing controlled native build only across byte-identical sources.

This does not fabricate a new build receipt or claim a rebuild in this checkout.
"""
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'research/factory-bridge'))
sys.path.insert(0, str(ROOT / 'research/system'))
from bridge_common import file_pin, read_json, require, safe_path
from system_build import native_inventory, verify_component_build


def verify_native(receipt, role, consuming_root=ROOT):
    require(role in ('factory', 'research', 'observer', 'native'), 'unknown native role')
    receipt = safe_path(receipt, must_exist=True)
    before = file_pin(receipt)
    document = read_json(receipt)
    source_root = safe_path(document.get('source_root'), must_exist=True)
    pins = verify_component_build(receipt, source_root)
    consuming_root = safe_path(consuming_root, must_exist=True)
    current = native_inventory(consuming_root)
    require(current == document['source_before'], 'consuming native source differs from built source')
    require(file_pin(receipt) == before, 'build receipt changed during readback')
    return {'schema_version': 1, 'passed': True, 'role': role, 'binary': pins[role],
            'build_receipt': before, 'built_source_root': str(source_root),
            'consuming_source_root': str(consuming_root), 'native_files': len(current),
            'native_source_byte_identical': True, 'rebuilt_here': False,
            'claim': 'existing controlled build reused for byte-identical native source'}
