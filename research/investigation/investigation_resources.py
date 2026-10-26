"""Resource admission for real engine dispatch; replay never re-observes resources."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'autonomy'))
from readiness import assess
from bridge_common import check_pin, file_pin, read_json, require, safe_path


def admit(policy_path, policy_sha256, *, injected_runner=False):
    if policy_path is None:
        require(injected_runner, 'frozen resource policy required before real native dispatch')
        return {'kind': 'injected-runner-fixture', 'model_or_engine_readiness_claimed': False}
    pin = file_pin(safe_path(policy_path, must_exist=True))
    require(pin['sha256'] == policy_sha256, 'resource policy identity changed')
    policy = read_json(pin['path'])
    require(type(policy) is dict, 'resource policy must be an object')
    require(policy.get('purpose') == 'ree-native', 'REE native resource purpose required')
    report = assess(policy)
    require(report['passed'] is True, 'native prerequisites blocked: ' + ','.join(report['blockers']))
    return {'kind': 'host-prerequisites', 'policy': pin, 'report': report,
            'model_or_engine_readiness_claimed': False}


def verify(admission):
    require(type(admission) is dict, 'resource admission missing')
    if admission.get('kind') == 'injected-runner-fixture':
        require(admission == {'kind': 'injected-runner-fixture',
                              'model_or_engine_readiness_claimed': False}, 'invalid fixture admission')
        return
    require(set(admission) == {'kind', 'policy', 'report', 'model_or_engine_readiness_claimed'}
            and admission['kind'] == 'host-prerequisites'
            and admission['model_or_engine_readiness_claimed'] is False, 'invalid resource admission')
    check_pin(admission['policy'])
    report = admission['report']
    require(type(report) is dict and report.get('passed') is True
            and report.get('qualified') is False and report.get('purpose') == 'ree-native'
            and report.get('observation_source') == 'host', 'invalid historical resource observation')
