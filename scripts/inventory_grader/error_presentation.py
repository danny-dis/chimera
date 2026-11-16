"""Conformance to an externally selected error-copy policy, not text understanding."""
import hashlib
import re

from bridge_common import BridgeError, parse_json
from .api import OracleFailure

CASES = frozenset(('invalid-item-name', 'invalid-item-quantity',
                   'invalid-reservation-quantity', 'conflict'))


def configuration_error(reason):
    return OracleFailure('error-presentation-policy', reason, 'infrastructure_failure')


class ErrorPresentation:
    """Caller supplies the frozen operator digest, never a candidate's approval."""
    def __init__(self, raw, expected_sha256):
        if (type(raw) is not bytes or len(raw) > 8192
                or type(expected_sha256) is not str
                or re.fullmatch('[0-9a-f]{64}', expected_sha256) is None):
            raise configuration_error('bounded bytes and literal lowercase SHA-256 required')
        digest = hashlib.sha256(raw).hexdigest()
        if digest != expected_sha256:
            raise configuration_error('selected policy digest mismatch')
        try:
            value = parse_json(raw)
        except BridgeError as error:
            raise configuration_error('invalid selected policy JSON') from error
        if (type(value) is not dict
                or set(value) != {'schema_version', 'policy_id', 'match', 'cases'}
                or type(value['schema_version']) is not int or value['schema_version'] != 1
                or value['policy_id'] != 'inventory-error-presentation-v1'
                or value['match'] != 'exact-observed-status-text'
                or type(value['cases']) is not dict or set(value['cases']) != CASES):
            raise configuration_error('supported exact policy shape and all four cases required')
        self._cases = {}
        for phase, words in value['cases'].items():
            if (type(words) is not list or not 1 <= len(words) <= 8
                    or any(type(word) is not str or not word.strip() or len(word) > 200
                           or word != word.strip() for word in words)):
                raise configuration_error('bounded nonblank observed-text choices required')
            if len(set(words)) != len(words):
                raise configuration_error('duplicate observed-text choices')
            self._cases[phase] = tuple(words)
        self.sha256 = digest
        self.policy_id = value['policy_id']

    def check(self, phase, observed_text):
        if type(phase) is not str or phase not in self._cases or type(observed_text) is not str:
            raise configuration_error('known case and observed status string required')
        if observed_text not in self._cases[phase]:
            raise OracleFailure('ui-' + phase + '-error-presentation',
                                'Visible status does not match selected error presentation')
        return {'phase': phase, 'observed_text': observed_text, 'policy_sha256': self.sha256,
                'policy_id': self.policy_id, 'matched': True}
