"""Actual CLI admission and command forwarding; no model or Factory is executed."""
import importlib.util
from pathlib import Path
import subprocess
import sys
from unittest import mock
import pytest
ROOT=Path(__file__).resolve().parents[2]
HARNESS=ROOT/'scripts/verify_model_run.py'
MODEL='openrouter/cohere/north-mini-code:free'


def invoke(tmp_path,*flags):
    command=[sys.executable,'-B',str(HARNESS),'--cli',str(tmp_path/'ghost.exe'),
             '--output',str(tmp_path/'result'),'--model',MODEL,*flags]
    return subprocess.run(command,cwd=tmp_path,capture_output=True,text=True,timeout=10)


def test_cli_documents_opt_in_free_profile():
    result=subprocess.run([sys.executable,'-B',str(HARNESS),'--help'],capture_output=True,text=True,timeout=10)
    assert result.returncode==0
    assert '--free-only' in result.stdout and '--max-agent-steps' in result.stdout


def test_free_profile_rejects_other_adapters_before_output(tmp_path):
    result=invoke(tmp_path,'--adapter','ollama','--free-only')
    assert result.returncode==2
    assert '--free-only requires the opencode adapter' in result.stderr
    assert not (tmp_path/'result').exists()


def test_steps_without_profile_rejected_before_output(tmp_path):
    result=invoke(tmp_path,'--max-agent-steps','8')
    assert result.returncode==2
    assert '--max-agent-steps requires --free-only' in result.stderr
    assert not (tmp_path/'result').exists()


class CapturedCommand(Exception):
    def __init__(self,command):self.command=command


@pytest.mark.parametrize('free',[False,True])
def test_actual_main_forwards_only_requested_profile(tmp_path,monkeypatch,free):
    monkeypatch.syspath_prepend(str(ROOT/'scripts'))
    spec=importlib.util.spec_from_file_location('free_harness_under_test',HARNESS)
    module=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    argv=['harness','--cli',str(tmp_path/'ghost.exe'),'--output',str(tmp_path/'result'),
          '--model',MODEL,'--program','C:/fixture/opencode.exe']
    if free:argv+=['--free-only','--max-agent-steps','8']
    monkeypatch.setattr(sys,'argv',argv)
    monkeypatch.setattr(module,'git',lambda *args:'baseline')
    prepared=mock.Mock(return_value=(tmp_path/'safe-profile.json','a'*64))
    monkeypatch.setattr(module,'prepare_worker_profile',prepared)
    def capture(command,*args,**kwargs):raise CapturedCommand(command)
    with mock.patch.object(module.subprocess,'run',side_effect=capture),pytest.raises(CapturedCommand) as error:
        module.main()
    command=error.value.command
    assert command[1]=='run'
    assert ('--worker-arg=--free-only' in command)==free
    assert ('--worker-arg=--max-agent-steps' in command)==free
    assert ('--worker-arg=8' in command)==free
    assert '--worker-arg='+MODEL in command
    assert '--worker-arg=C:/fixture/opencode.exe' in command
