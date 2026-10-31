"""Frozen local overlay qualification; no model or real Git commands are run."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import sys
from unittest import mock

import pytest

ROOT = Path(__file__).resolve().parents[2]
WORKERS = ROOT / 'examples/workers'
sys.path.insert(0, str(WORKERS))
MODEL = 'openrouter/cohere/north-mini-code:free'


def module():
    path = WORKERS / 'opencode_frozen_profile.py'
    assert path.is_file(), 'frozen profile implementation is missing'
    spec = importlib.util.spec_from_file_location('frozen_profile_tests', path)
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


@pytest.fixture
def boundary(tmp_path):
    api = module()
    program = tmp_path / 'native.exe'
    program.write_bytes(b'actual executable fixture bytes\x00\xff')
    common = tmp_path / '.git'
    common.mkdir()
    policy = tmp_path / 'policy.json'
    config = {'provider': {'secret': 'PRIVATE_PROVIDER'}, 'prompt': 'PRIVATE_PROMPT',
              'agent': {'custom rôle': {'prompt': 'PRIVATE_AGENT'}},
              'mcp': {'local-tools': {'command': ['PRIVATE_COMMAND']}}}
    def run(argv, **kwargs):
        if argv[0] == 'git':
            return mock.Mock(returncode=0, stdout=str(common) + '\n')
        return mock.Mock(returncode=0, stdout=json.dumps(config))
    with mock.patch('subprocess.run', side_effect=run) as process, \
            mock.patch('subprocess.Popen', side_effect=AssertionError('LLM dispatch forbidden')):
        yield api, program, tmp_path, policy, common, process


def prepare(boundary, **changes):
    api, program, workspace, policy, _, _ = boundary
    args = dict(program=str(program), model=MODEL, steps=8, workspace=workspace,
                env={'PRIVATE_ENV': 'PRIVATE_VALUE'}, output_path=policy)
    args.update(changes)
    return api.prepare_profile(**args)


def load(boundary, digest, **changes):
    api, program, workspace, policy, _, _ = boundary
    args = dict(path=policy, expected_sha256=digest, program=str(program),
                model=MODEL, steps=8, workspace=workspace)
    args.update(changes)
    return api.load_profile(**args)


def test_prepare_roundtrip_exact_bytes_safe_overlay_and_bounded_discovery(boundary):
    _, program, workspace, policy, common, process = boundary
    before = dict(os.environ)
    digest = prepare(boundary)
    raw = policy.read_bytes()
    assert digest == hashlib.sha256(raw).hexdigest()
    envelope = json.loads(raw)
    assert set(envelope) == {'schema_version', 'program_sha256', 'git_common_dir',
                             'model', 'steps', 'profile'}
    assert envelope['program_sha256'] == hashlib.sha256(program.read_bytes()).hexdigest()
    assert Path(envelope['git_common_dir']) == common
    assert envelope['model'] == MODEL and envelope['steps'] == 8
    assert load(boundary, digest) == envelope['profile']
    assert 'PRIVATE_' not in raw.decode()
    assert os.environ == before
    discovery = next(call for call in process.call_args_list if call.args[0][0] != 'git')
    assert discovery.kwargs['timeout'] == 120
    assert discovery.kwargs['env'] == {'PRIVATE_ENV': 'PRIVATE_VALUE'}
    for call in process.call_args_list:
        if call.args[0][0] == 'git':
            assert call.args[0] == ['git', '-C', str(workspace), 'rev-parse',
                                    '--path-format=absolute', '--git-common-dir']
            assert call.kwargs['timeout'] == 10
            assert call.kwargs.get('shell', False) is False


def rewrite(boundary, change):
    policy = boundary[3]
    data = json.loads(policy.read_bytes())
    change(data)
    raw = json.dumps(data).encode()
    policy.write_bytes(raw)
    return hashlib.sha256(raw).hexdigest()


@pytest.mark.parametrize('change', [
    lambda d: d.update(schema_version=True), lambda d: d.update(steps=True),
    lambda d: d.update(schema_version=1.0), lambda d: d.update(steps=8.0),
    lambda d: d.update(steps=0), lambda d: d.update(extra='PRIVATE_EXTRA'),
    lambda d: d.update(profile=[]), lambda d: d.update(model=MODEL + '\n'),
    lambda d: d.update(git_common_dir='relative'),
    lambda d: d['profile'].update(snapshot=0),
    lambda d: d['profile'].update(snapshot=True),
    lambda d: d['profile'].update(small_model='paid'),
    lambda d: d['profile'].update(provider={'secret': 'PRIVATE_SECRET'}),
    lambda d: d['profile']['agent']['build'].update(steps=True),
    lambda d: d['profile']['agent']['build'].update(steps=8.0),
    lambda d: d['profile']['agent']['build']['permission'].update(bash='allow'),
    lambda d: d['profile']['agent']['custom rôle'].update(model='paid'),
    lambda d: d['profile']['mcp']['local-tools'].update(enabled=0),
    lambda d: d['profile']['mcp']['local-tools'].update(enabled=True),
    lambda d: d['profile'].update(agent={str(i): {} for i in range(129)}),
    lambda d: d['profile'].update(mcp={str(i): {} for i in range(129)}),
    lambda d: d['profile']['agent'].update({'bad/name': {}}),
    lambda d: d['profile']['mcp'].update({'bad name': {}}),
    lambda d: d['profile']['agent'].update({'x' * 129: {}}),
    lambda d: d['profile']['agent'].update(build=[]),
    lambda d: d['profile'].update(mcp=None),
    lambda d: d.update(program_sha256='A' * 64),
])
def test_rejects_invalid_envelope_and_overlay(boundary, change):
    prepare(boundary)
    digest = rewrite(boundary, change)
    with pytest.raises(ValueError) as error:
        load(boundary, digest)
    assert 'PRIVATE_' not in str(error.value)


@pytest.mark.parametrize('raw', [b'{"schema_version":1,"schema_version":1}',
                               b'[]', b'null', b'{broken', b' ' * 65537],
                         ids=['duplicate', 'list', 'null', 'syntax', 'oversize'])
def test_malformed_policy_rejected_before_any_subprocess(boundary, raw):
    boundary[3].write_bytes(raw)
    with pytest.raises(ValueError):
        load(boundary, hashlib.sha256(raw).hexdigest())
    boundary[5].assert_not_called()


@pytest.mark.parametrize('changes', [
    {'expected_sha256': 'A' * 64}, {'expected_sha256': 'a' * 63},
    {'expected_sha256': b'a' * 64}, {'expected_sha256': None},
    {'path': None}, {'path': 'relative.json'}, {'model': MODEL + '\n'},
    {'model': 1}, {'steps': True}, {'steps': '8'}, {'steps': 17},
])
def test_invalid_load_arguments_rejected_without_subprocess(boundary, changes):
    digest = prepare(boundary)
    boundary[5].reset_mock()
    with pytest.raises(ValueError):
        load(boundary, digest, **changes)
    boundary[5].assert_not_called()


def test_missing_and_tampered_raw_policy_rejected_before_subprocess(boundary):
    with pytest.raises(ValueError):
        load(boundary, 'a' * 64)
    boundary[5].assert_not_called()
    digest = prepare(boundary)
    boundary[3].write_bytes(boundary[3].read_bytes() + b' ')
    boundary[5].reset_mock()
    with pytest.raises(ValueError):
        load(boundary, digest)
    boundary[5].assert_not_called()


@pytest.mark.parametrize('drift', ['program', 'scope', 'model', 'steps'])
def test_rejects_current_program_repository_or_request_drift(boundary, drift):
    digest = prepare(boundary)
    changes = {}
    if drift == 'program':
        boundary[1].write_bytes(b'changed program')
    elif drift == 'scope':
        boundary[5].side_effect = None
        boundary[5].return_value = mock.Mock(returncode=0, stdout=str(boundary[2] / 'other.git'))
    else:
        changes[drift] = 'opencode/other-free' if drift == 'model' else 9
    with pytest.raises(ValueError):
        load(boundary, digest, **changes)


@pytest.mark.parametrize('failure', ['config', 'git', 'program', 'relative', 'exists'])
def test_failed_prepare_never_creates_or_overwrites_policy(boundary, failure):
    args = {}
    if failure in ('config', 'git'):
        boundary[5].side_effect = lambda argv, **kw: mock.Mock(
            returncode=1 if (argv[0] == 'git') == (failure == 'git') else 0,
            stdout='{}', stderr='PRIVATE_ERROR')
    elif failure == 'program':
        boundary[1].unlink()
    elif failure == 'relative':
        args['output_path'] = 'relative.json'
    else:
        boundary[3].write_bytes(b'original')
    with pytest.raises(ValueError) as error:
        prepare(boundary, **args)
    assert 'PRIVATE_' not in str(error.value)
    assert boundary[3].read_bytes() == b'original' if failure == 'exists' else not boundary[3].exists()


@pytest.mark.parametrize('kind', ['file', 'ancestor'])
def test_symlink_policy_or_ancestor_is_rejected(boundary, kind):
    digest = prepare(boundary)
    target = boundary[3] if kind == 'file' else boundary[2]
    link = boundary[2] / 'linked'
    try:
        link.symlink_to(target, target_is_directory=kind == 'ancestor')
    except OSError:
        pytest.skip('host does not permit symlink creation')
    with pytest.raises(ValueError):
        load(boundary, digest, path=link if kind == 'file' else link / 'policy.json')


@pytest.mark.parametrize('nested', [False, True])
def test_duplicate_fields_in_otherwise_valid_policy_are_rejected(boundary, nested):
    prepare(boundary)
    raw = boundary[3].read_bytes()
    token = b'"snapshot": false' if nested else b'"schema_version": 1'
    raw = raw.replace(token, token + b', ' + token)
    boundary[3].write_bytes(raw)
    boundary[5].reset_mock()
    with pytest.raises(ValueError):
        load(boundary, hashlib.sha256(raw).hexdigest())
    boundary[5].assert_not_called()


@pytest.mark.parametrize('failure', [OSError('PRIVATE_PATH'), UnicodeError('PRIVATE_BYTES')])
def test_metadata_exceptions_are_sanitized_without_policy_write(boundary, failure):
    boundary[5].side_effect = failure
    before = dict(os.environ)
    with pytest.raises(ValueError, match='^Frozen profile preparation failed$'):
        prepare(boundary)
    assert not boundary[3].exists()
    assert os.environ == before


def test_program_digest_streams_multiple_raw_chunks(boundary):
    boundary[1].write_bytes(bytes(range(256)) * 8193)
    digest = prepare(boundary)
    assert load(boundary, digest)['model'] == MODEL
    assert json.loads(boundary[3].read_bytes())['program_sha256'] == hashlib.sha256(
        boundary[1].read_bytes()).hexdigest()
