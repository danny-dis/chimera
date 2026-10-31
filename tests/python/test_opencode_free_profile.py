"""Process-only free profile tests; all OpenCode boundaries are mocked."""
import contextlib
import importlib.util
import io
import json
import os
from pathlib import Path
import sys
from unittest import mock

import pytest

ROOT = Path(__file__).resolve().parents[2]
ADAPTER = ROOT / 'examples/workers/opencode_worker.py'
MODEL = 'openrouter/cohere/north-mini-code:free'
SPEC = importlib.util.spec_from_file_location('free_profile_adapter', ADAPTER)
WORKER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(WORKER)
DENIED = {'external_directory', 'task', 'bash', 'question', 'webfetch', 'websearch', 'skill'}
CONFIG = {
    'model': 'fixture/paid', 'small_model': 'fixture/paid-small',
    'provider': {'fixture': {'options': {'apiKey': 'PRIVATE_PROVIDER'}}},
    'permission': {'edit': 'deny', 'read': {'private/*': 'deny'}},
    'agent': {'build': {'model': 'fixture/paid', 'permission': {'edit': 'deny'}},
              'custom-review': {'model': 'fixture/paid', 'prompt': 'PRIVATE_AGENT'}},
    'mcp': {'local-tools': {'command': ['PRIVATE_COMMAND']},
            'remote-tools': {'url': 'https://private.invalid', 'headers': {'key': 'PRIVATE_HEADER'}}},
}


@pytest.fixture
def boundary(tmp_path, monkeypatch):
    monkeypatch.chdir(tmp_path)
    monkeypatch.setattr(sys, 'stdin', io.StringIO(json.dumps({'workspace': str(tmp_path), 'prompt': 'PRIVATE_PROMPT'})))
    monkeypatch.setattr(WORKER.shutil, 'which', lambda _: 'C:/fixture/native-opencode.exe')
    child = mock.Mock()
    child.stdout = iter([json.dumps({'type': 'text', 'part': {'text': 'PRIVATE_REPLY'}}),
                         json.dumps({'type': 'step_finish', 'part': {'reason': 'stop'}})])
    child.wait.return_value = 0
    with mock.patch('subprocess.run', return_value=mock.Mock(returncode=0, stdout=json.dumps(CONFIG))) as discover, \
            mock.patch('subprocess.Popen', return_value=child) as spawn:
        def execute(*flags):
            monkeypatch.setattr(sys, 'argv', ['worker', *flags])
            output, errors = io.StringIO(), io.StringIO()
            with contextlib.redirect_stdout(output), contextlib.redirect_stderr(errors):
                result = WORKER.main()
            return result, output.getvalue(), errors.getvalue()
        yield execute, discover, spawn, tmp_path


def test_free_profile_pins_roles_disables_mcp_without_copying_private_config(boundary):
    execute, discover, spawn, workspace = boundary
    before = dict(os.environ)
    status, output, errors = execute('--free-only', '--model', MODEL)
    assert status == 0
    assert os.environ == before
    command = spawn.call_args.args[0]
    assert command[command.index('--agent') + 1] == 'build'
    assert command[command.index('--model') + 1] == MODEL
    profile = json.loads(spawn.call_args.kwargs['env']['OPENCODE_CONFIG_CONTENT'])
    assert profile == {
        'snapshot': False, 'model': MODEL, 'small_model': MODEL,
        'agent': {name: dict({'model': MODEL}, **({'steps': 8, 'permission': {tool: 'deny' for tool in DENIED}} if name == 'build' else {}))
                  for name in ('build', 'custom-review', 'title', 'summary', 'compaction')},
        'mcp': {name: {'enabled': False} for name in CONFIG['mcp']},
    }
    call = discover.call_args
    assert call.args[0] == ['C:/fixture/native-opencode.exe', 'debug', 'config', '--pure']
    assert call.kwargs['cwd'] == workspace.resolve()
    assert call.kwargs['timeout'] == 10
    assert call.kwargs['capture_output'] is True
    assert call.kwargs['stdin'] == WORKER.subprocess.DEVNULL
    assert json.loads(call.kwargs['env']['OPENCODE_CONFIG_CONTENT']) == {'snapshot': False}
    assert 'PRIVATE_' not in output + errors + json.dumps(profile)


@pytest.mark.parametrize('model', [
    'opencode/big-pickle', 'opencode/paid', 'openrouter/paid',
    'other/name:free', 'opencode/route:free', 'openrouter/name:free/paid',
    'openrouter/name:free\n', 'openrouter/name:free?paid', '',
])
def test_nonexplicit_free_sku_rejected_before_any_process(boundary, model):
    execute, discover, spawn, _ = boundary
    with pytest.raises(ValueError, match='free SKU'):
        execute('--free-only', '--model', model)
    discover.assert_not_called()
    spawn.assert_not_called()


@pytest.mark.parametrize('flags', [
    ['--max-agent-steps', '8'],
    *[['--free-only', '--max-agent-steps', value] for value in ('0', '-1', '17', 'True', '1.2', 'x')],
])
def test_invalid_steps_fail_before_any_process(boundary, flags):
    execute, discover, spawn, _ = boundary
    with pytest.raises(SystemExit) as error:
        execute(*flags)
    assert error.value.code == 2
    discover.assert_not_called()
    spawn.assert_not_called()


@pytest.mark.parametrize('steps,model', [(1, 'opencode/longcat-2.5-preview-free'), (16, 'openrouter/a_b.c~d:x/y-z:free')])
def test_explicit_valid_step_bounds_and_free_skus(boundary, steps, model):
    execute, _, spawn, _ = boundary
    assert execute('--free-only', '--model', model, '--max-agent-steps', str(steps))[0] == 0
    profile = json.loads(spawn.call_args.kwargs['env']['OPENCODE_CONFIG_CONTENT'])
    assert profile['agent']['build']['steps'] == steps
    assert all(agent['model'] == model for agent in profile['agent'].values())


@pytest.mark.parametrize('resolved', [
    'PRIVATE_NOT_JSON', '[]', 'null', '42', '{"agent": []}', '{"mcp": null}',
    json.dumps({'agent': {'https://PRIVATE.invalid': {}}}),
    json.dumps({'mcp': {'PRIVATE_COMMAND --flag': {}}}),
    json.dumps({'mcp': {'x' * 129: {}}}),
])
def test_invalid_discovery_fails_closed_without_config_in_exception(boundary, resolved):
    execute, discover, spawn, _ = boundary
    discover.return_value.stdout = resolved
    with pytest.raises(ValueError) as error:
        execute('--free-only')
    assert str(error.value) == 'Unable to resolve safe OpenCode profile names'
    spawn.assert_not_called()


@pytest.mark.parametrize('failure', ['exit', 'timeout', 'os', 'decode'])
def test_discovery_failures_are_sanitized_before_worker_spawn(boundary, failure):
    execute, discover, spawn, _ = boundary
    if failure == 'exit':
        discover.return_value.returncode = 1
        discover.return_value.stderr = 'PRIVATE_PROVIDER_FAILURE'
    else:
        discover.side_effect = {
            'timeout': WORKER.subprocess.TimeoutExpired('PRIVATE_COMMAND', 10, output='PRIVATE_CONFIG'),
            'os': OSError('PRIVATE_PATH'),
            'decode': UnicodeError('PRIVATE_BYTES'),
        }[failure]
    with pytest.raises(ValueError) as error:
        execute('--free-only')
    assert str(error.value) == 'Unable to resolve safe OpenCode profile names'
    spawn.assert_not_called()


def test_default_argv_and_process_config_are_unchanged(boundary):
    execute, discover, spawn, workspace = boundary
    assert execute('--model', 'fixture/paid')[0] == 0
    discover.assert_not_called()
    assert spawn.call_args.args[0] == [
        'C:/fixture/native-opencode.exe', 'run', '--pure', '--format', 'json',
        '--model', 'fixture/paid', '--dir', str(workspace.resolve()),
        'PRIVATE_PROMPT\nDo not commit, push, change Git settings, access other directories, or alter verification inputs.',
    ]
    assert spawn.call_args.kwargs['env']['OPENCODE_CONFIG_CONTENT'] == json.dumps({'snapshot': False})


@pytest.mark.parametrize('steps', [True, 0, 17, '8'])
def test_reusable_constructor_rejects_invalid_step_types_before_discovery(boundary, steps):
    _, discover, spawn, workspace = boundary
    spec = importlib.util.spec_from_file_location('constructor', ROOT / 'examples/workers/opencode_free_profile.py')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    with pytest.raises(ValueError, match='steps'):
        module.free_profile('fixture.exe', MODEL, steps, workspace, {})
    discover.assert_not_called()
    spawn.assert_not_called()


@pytest.mark.parametrize('events', [
    [{'type': 'text', 'part': {'text': 'PRIVATE_INCOMPLETE'}}],
    [{'type': 'text', 'part': {'text': 'PRIVATE_PARTIAL'}}, {'type': 'step_finish', 'part': {'reason': 'length'}}],
    [{'type': 'text', 'part': {'text': 'PRIVATE_REPLY'}}, {'type': 'step_finish', 'part': {'reason': 'stop'}}, {'type': 'error', 'message': 'PRIVATE_ERROR'}],
])
def test_free_mode_retains_terminal_completion_and_privacy_guards(boundary, events):
    execute, _, spawn, _ = boundary
    spawn.return_value.stdout = iter(map(json.dumps, events))
    status, output, errors = execute('--free-only')
    assert status != 0
    assert 'PRIVATE_' not in output + errors


def test_empty_resolved_config_still_pins_builtin_roles(boundary):
    execute, discover, spawn, _ = boundary
    discover.return_value.stdout = '{}'
    assert execute('--free-only')[0] == 0
    profile = json.loads(spawn.call_args.kwargs['env']['OPENCODE_CONFIG_CONTENT'])
    assert set(profile['agent']) == {'build', 'title', 'summary', 'compaction'}
    assert profile['mcp'] == {}
