"""Configuration metadata cases, not model responses or live coding proof."""
import importlib.util
import json
from pathlib import Path
from types import SimpleNamespace
from unittest import mock
import pytest
ROOT=Path(__file__).resolve().parents[2]
SPEC=importlib.util.spec_from_file_location('real_agent_name_profile',ROOT/'examples/workers/opencode_free_profile.py')
PROFILE=importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PROFILE)


@pytest.mark.parametrize('name',['Fixture Code Reviewer','Équipe Code'])
def test_display_name_with_spaces_is_pinned_without_normalization_or_private_fields(tmp_path,name):
    config={'agent':{name:{'model':'fixture/paid','prompt':'PRIVATE_PROMPT'}},'mcp':{}}
    response=SimpleNamespace(returncode=0,stdout=json.dumps(config))
    with mock.patch.object(PROFILE.subprocess,'run',return_value=response):
        result=PROFILE.free_profile('native.exe','openrouter/cohere/north-mini-code:free',8,tmp_path,{})
    assert result['agent'][name]=={'model':'openrouter/cohere/north-mini-code:free'}
    assert 'PRIVATE_PROMPT' not in json.dumps(result)
    assert config['agent'][name]['model']=='fixture/paid'


def test_agent_display_name_support_does_not_expand_mcp_identifier_policy():
    with pytest.raises(ValueError):
        PROFILE._names({'mcp':{'Fixture Server':{}}},'mcp')


def test_shared_builder_is_pure_and_matches_discovered_overlay(tmp_path):
    config={'agent':{'Fixture Reviewer':{}},'mcp':{'fixture-server':{}}}
    model='openrouter/cohere/north-mini-code:free'
    with mock.patch.object(PROFILE.subprocess,'run') as discover:
        expected=PROFILE.build_profile(config,model,8)
        discover.assert_not_called()
        discover.return_value=SimpleNamespace(returncode=0,stdout=json.dumps(config))
        assert PROFILE.free_profile('native.exe',model,8,tmp_path,{})==expected


def test_operator_preparation_has_explicit_separate_bound(tmp_path):
    response=SimpleNamespace(returncode=0,stdout='{}')
    with mock.patch.object(PROFILE.subprocess,'run',return_value=response) as discover:
        PROFILE.free_profile('native.exe','openrouter/cohere/north-mini-code:free',8,tmp_path,{},discovery_timeout=120)
    assert discover.call_args.kwargs['timeout']==120


@pytest.mark.parametrize('timeout',[0,121,True,120.0])
def test_invalid_preparation_bound_fails_before_subprocess(tmp_path,timeout):
    with mock.patch.object(PROFILE.subprocess,'run') as discover,pytest.raises(ValueError):
        PROFILE.free_profile('native.exe','openrouter/cohere/north-mini-code:free',8,tmp_path,{},discovery_timeout=timeout)
    discover.assert_not_called()
