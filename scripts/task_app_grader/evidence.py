"""Reuse Factory's existing bounded evidence and path primitives."""
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'research/factory-bridge'))
from bridge_common import check_pin, file_pin, new_json, safe_path
