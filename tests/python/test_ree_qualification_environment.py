"""Synthetic environment-delivery guards for the local qualification runner."""
import subprocess
from pathlib import Path
import sys
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
from ree_qualification_support import capture_run


def test_capture_run_delivers_explicit_minimal_environment(tmp_path):
    result = subprocess.CompletedProcess(['synthetic-not-executed'], 0, b'out', b'err')
    environment = {'SystemRoot': 'synthetic-root'}
    with mock.patch('ree_qualification_support.subprocess.run', return_value=result) as run:
        capture_run(['synthetic-not-executed'], tmp_path / 'out', tmp_path / 'err',
                    cwd=tmp_path, timeout=1, env=environment)
    assert run.call_args.kwargs['env'] == environment
    assert (tmp_path / 'out').read_bytes() == b'out'


def test_capture_run_keeps_existing_default_environment_behavior(tmp_path):
    result = subprocess.CompletedProcess(['synthetic-not-executed'], 0, b'', b'')
    with mock.patch('ree_qualification_support.subprocess.run', return_value=result) as run:
        capture_run(['synthetic-not-executed'], tmp_path / 'out', tmp_path / 'err', cwd=tmp_path, timeout=1)
    assert run.call_args.kwargs.get('env') is None
