"""Actual Node checks against approved public examples, never unseen correctness."""
import base64
from pathlib import Path
import uuid

from bridge_common import (capture, check_pin, file_pin, new_json, require, safe_path)
from system_context import validate_cases
from system_contract import fields, pinned_document


def check_candidate(examples, digest, criterion='all'):
    value, evidence_pin = pinned_document(examples, digest)
    fields(value, {'schema_version', 'scope', 'node', 'cases'}, 'public examples')
    require(type(value['schema_version']) is int and value['schema_version'] == 1
            and value['scope'] == 'recorded-input-only', 'unsupported example scope')
    cases = validate_cases(value['cases'])
    node = check_pin(value['node'])
    entry = safe_path(Path.cwd() / 'main.cjs', must_exist=True)
    entry_pin = file_pin(entry)
    require(criterion in ('all', 'syntax', 'examples'), 'invalid criterion')
    parent = safe_path(Path(examples).parent / 'checks')
    parent.mkdir(exist_ok=True)
    output = parent / uuid.uuid4().hex
    output.mkdir()
    receipt = {'passed': False, 'scope': 'recorded-input-only', 'general_equivalence': False,
               'candidate': entry_pin, 'cases_checked': 0, 'criterion': criterion}
    try:
        if criterion in ('all', 'syntax'):
            result = capture([str(node), '--check', str(entry)], output / 'syntax', 20, limit=65536)
            require(result['exit_code'] == 0 and not result['unknown_effect'], 'Node syntax check failed')
        if criterion in ('all', 'examples'):
            from bridge_common import canonical
            for index, case in enumerate(cases):
                argument = canonical(case['input']).decode()
                require(len(argument.encode()) <= 16384, 'public input exceeds command bound')
                result = capture([str(node), str(entry), argument], output / ('case-%02d' % index),
                                 20, limit=65536)
                require(not result['unknown_effect'] and not result['timed_out']
                        and not result['output_limit_exceeded'], 'candidate execution uncertain')
                require(result['exit_code'] == case['exit_code']
                        and result['stdout'] == base64.b64decode(case['stdout_base64'], validate=True)
                        and result['stderr'] == base64.b64decode(case['stderr_base64'], validate=True),
                        'exact public example mismatch: ' + case['id'])
                receipt['cases_checked'] += 1
        check_pin(evidence_pin)
        check_pin(value['node'])
        check_pin(entry_pin)
        receipt['passed'] = True
        return receipt
    except (Exception, KeyboardInterrupt) as error:
        receipt['error'] = type(error).__name__ + ': ' + str(error)
        raise
    finally:
        new_json(output / 'receipt.json', receipt)
