"""Frozen-profile CLI integration with labeled fake subprocess boundaries."""
import importlib.util
import io
import json
from pathlib import Path
import sys
from types import SimpleNamespace
from unittest import mock
import pytest
ROOT=Path(__file__).resolve().parents[2]
MODEL='openrouter/cohere/north-mini-code:free'
DIGEST='a'*64


def load(path,name):
    spec=importlib.util.spec_from_file_location(name,ROOT/path)
    module=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


@pytest.mark.parametrize('flags',[
    ['--free-only','--frozen-free-profile','policy.json'],
    ['--free-only','--frozen-free-profile-sha256',DIGEST],
    ['--frozen-free-profile','policy.json','--frozen-free-profile-sha256',DIGEST],
])
def test_incomplete_frozen_flags_refused_before_input_or_process(monkeypatch,flags,capsys):
    worker=load('examples/workers/opencode_worker.py','frozen_flags_worker')
    monkeypatch.setattr(sys,'argv',['worker',*flags])
    with mock.patch.object(worker.subprocess,'Popen') as spawn,pytest.raises(SystemExit) as error:
        worker.main()
    assert error.value.code==2
    assert 'Frozen profile requires --free-only, file and SHA-256 together' in capsys.readouterr().err
    spawn.assert_not_called()


def test_worker_consumes_verified_snapshot_without_config_discovery(tmp_path,monkeypatch,capsys):
    worker=load('examples/workers/opencode_worker.py','frozen_loader_worker')
    policy=tmp_path/'policy.json'
    overlay={'snapshot':False,'model':MODEL}
    loader=mock.Mock(return_value=overlay)
    monkeypatch.setitem(sys.modules,'opencode_frozen_profile',SimpleNamespace(load_profile=loader))
    monkeypatch.chdir(tmp_path)
    monkeypatch.setattr(sys,'argv',['worker','--free-only','--model',MODEL,'--program','native.exe',
                                  '--frozen-free-profile',str(policy),'--frozen-free-profile-sha256',DIGEST])
    monkeypatch.setattr(sys,'stdin',io.StringIO(json.dumps({'workspace':str(tmp_path),'prompt':'PRIVATE_PROMPT'})))
    monkeypatch.setattr(worker.shutil,'which',lambda _: 'C:/fixture/native.exe')
    child=SimpleNamespace(stdout=iter([json.dumps({'type':'text','part':{'text':'PRIVATE_REPLY'}}),
                                     json.dumps({'type':'step_finish','part':{'reason':'stop'}})]),wait=lambda:0)
    with mock.patch.object(worker.subprocess,'Popen',return_value=child) as spawn, \
            mock.patch.object(worker.subprocess,'run') as discover:
        assert worker.main()==0
    discover.assert_not_called()
    loader.assert_called_once_with(policy,DIGEST,'C:/fixture/native.exe',MODEL,8,tmp_path.resolve())
    assert json.loads(spawn.call_args.kwargs['env']['OPENCODE_CONFIG_CONTENT'])==overlay
    assert 'PRIVATE_' not in capsys.readouterr().out


def test_harness_prepares_and_forwards_one_profile_before_factory(tmp_path,monkeypatch):
    monkeypatch.syspath_prepend(str(ROOT/'scripts'))
    harness=load('scripts/verify_model_run.py','frozen_harness')
    monkeypatch.setattr(sys,'argv',['harness','--cli',str(tmp_path/'ghost.exe'),'--output',str(tmp_path/'result'),
                                  '--model',MODEL,'--program','C:/fixture/native.exe','--free-only'])
    monkeypatch.setattr(harness,'git',lambda *args:'baseline')
    prepared=mock.Mock(return_value=(tmp_path/'safe-profile.json',DIGEST))
    monkeypatch.setattr(harness,'prepare_worker_profile',prepared,raising=False)
    class FactoryCommand(Exception):pass
    commands=[]
    def capture(command,*args,**kwargs):
        commands.append(command)
        raise FactoryCommand
    with mock.patch.object(harness.subprocess,'run',side_effect=capture),pytest.raises(FactoryCommand):harness.main()
    prepared.assert_called_once_with('C:/fixture/native.exe',MODEL,8,tmp_path/'result/target',tmp_path/'result')
    assert '--worker-arg=--frozen-free-profile' in commands[0]
    assert '--worker-arg='+str(tmp_path/'safe-profile.json') in commands[0]
    assert '--worker-arg=--frozen-free-profile-sha256' in commands[0]
    assert '--worker-arg='+DIGEST in commands[0]


@pytest.mark.parametrize('valid',[True,False])
def test_native_utf8_request_is_independent_of_windows_stdin_codepage(tmp_path,monkeypatch,valid):
    worker=load('examples/workers/opencode_worker.py','utf8_worker')
    prompt='Fixture: Café Straße 中文'
    raw=json.dumps({'workspace':str(tmp_path),'prompt':prompt},ensure_ascii=False).encode('utf-8')
    if not valid:raw=b'{"prompt":"\xff"}'
    stdin=io.TextIOWrapper(io.BytesIO(raw),encoding='cp1252')
    monkeypatch.chdir(tmp_path)
    monkeypatch.setattr(sys,'stdin',stdin)
    monkeypatch.setattr(sys,'argv',['worker'])
    monkeypatch.setattr(worker.shutil,'which',lambda _: 'C:/fixture/native.exe')
    child=SimpleNamespace(stdout=iter([json.dumps({'type':'text','part':{'text':'fixture'}}),
                                     json.dumps({'type':'step_finish','part':{'reason':'stop'}})]),wait=lambda:0)
    with mock.patch.object(worker.subprocess,'Popen',return_value=child) as spawn:
        if valid:
            assert worker.main()==0
            assert spawn.call_args.args[0][-1].startswith(prompt+'\n')
        else:
            with pytest.raises(UnicodeDecodeError):worker.main()
            spawn.assert_not_called()


@pytest.mark.parametrize('drift',['program','scope'])
def test_preparation_refuses_program_or_repository_changes_during_discovery(tmp_path,monkeypatch,drift):
    monkeypatch.syspath_prepend(str(ROOT/'examples/workers'))
    api=load('examples/workers/opencode_frozen_profile.py','frozen_prepare_drift')
    program=tmp_path/'native.exe'
    program.write_bytes(b'original fixture executable')
    output=tmp_path/'policy.json'
    common=tmp_path/'common.git'
    common.mkdir()
    def discover(*args,**kwargs):
        if drift=='program':program.write_bytes(b'changed fixture executable')
        return api.build_profile({'agent':{},'mcp':{}},MODEL,8)
    monkeypatch.setattr(api,'free_profile',discover)
    answers=[str(common),str(tmp_path/'other.git')] if drift=='scope' else [str(common)]*2
    monkeypatch.setattr(api,'_git_common',mock.Mock(side_effect=answers))
    with pytest.raises(ValueError,match='^Frozen profile preparation failed$'):
        api.prepare_profile(str(program),MODEL,8,tmp_path,{},output)
    assert not output.exists()
