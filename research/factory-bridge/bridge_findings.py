"""Read-back qualification of native Research evidence; never adoption authority."""
from pathlib import Path
import re

from bridge_common import (canonical, new_bytes, new_json, parse_json, read_bytes,
                           read_json, require, safe_path, sha256)
from bridge_native_evidence import native_campaign_events, verify_native_bundle, verify_native_trials

MAX_ARTIFACT = 4 * 1024 * 1024
MAX_REFERENCES = 4096
MAX_VERIFIED_BYTES = 128 * 1024 * 1024


def bridge_artifact(store, reference):
    require(isinstance(reference, dict) and set(reference) == {'digest', 'byte_len'},
            'invalid artifact reference')
    digest, length = reference['digest'], reference['byte_len']
    require(isinstance(digest, str) and re.fullmatch(r'sha256:[0-9a-f]{64}', digest),
            'invalid literal artifact digest')
    require(type(length) is int and 0 <= length <= MAX_ARTIFACT,
            'invalid artifact length')
    path = safe_path(Path(store) / 'artifacts' / (digest[7:] + '.json'), must_exist=True)
    raw = read_bytes(path, MAX_ARTIFACT)
    require(len(raw) == length and sha256(raw) == digest, 'artifact integrity mismatch')
    return raw


def verify_bridge_finding(status, store):
    """Verify all referenced bytes and bind the exact native snapshot/report."""
    require(isinstance(status, dict), 'native status must be an object')
    study = status.get('study_id')
    require(isinstance(study, str) and re.fullmatch(r'[A-Za-z0-9_-]{1,64}', study),
            'invalid study identity')
    require(status.get('status') in ('completed', 'cancelled'),
            'native lifecycle is not terminal or is blocked')
    require(status.get('unresolved_attempts') == [], 'unresolved native effects')
    revision = status.get('revision')
    require(type(revision) is int and revision > 0, 'invalid native revision')
    snapshot, report = status.get('snapshot'), status.get('report')
    require(isinstance(snapshot, dict) and isinstance(report, dict), 'missing native report/snapshot')
    events = native_campaign_events(snapshot)
    require(snapshot['plan'].get('study_id') == study
            and report.get('study_id') == study, 'native identity mismatch')
    require(report.get('status') in ('completed', 'failed', 'cancelled'),
            'unsupported native report status')
    require(type(report.get('schema_version')) is int and report['schema_version'] == 1,
            'unsupported native report version')
    plan = snapshot['plan']
    if 'evidence_kind' in report:
        require(report['evidence_kind'] == 'fixture_conformance',
                'unqualified evidence kind is not supported by this experimental bridge')
    else:
        require(report['status'] in ('failed', 'cancelled'),
                'completed report is missing evidence kind')
    if 'claim_scope' in report:
        require(type(report['claim_scope']) is str and report['claim_scope'] == plan.get('claim_scope'),
                'report claim scope differs from native plan')
    if 'unknown_effect' in report:
        require(report['unknown_effect'] is False, 'unknown native report effects')
    finding = report.get('finding')
    require(isinstance(finding, dict) and finding.get('decision') in ('adopt', 'reject', 'defer')
            and finding.get('adoption_eligible') is False, 'invalid or promoted native finding')
    bundle = verify_native_bundle(snapshot['plan'], events, report,
                                  lambda reference: bridge_artifact(store, reference))
    conclusions = [event for event in events if event['kind'] == 'conclude']
    require(len(conclusions) == 1, 'expected exactly one native conclusion')
    report_ref = conclusions[0].get('report')
    raw_report = bridge_artifact(store, report_ref)
    require(canonical(parse_json(raw_report)) == canonical(report),
            'native report differs from concluded artifact')
    references = {}
    stack = [snapshot, report, bundle['files']]
    while stack:
        value = stack.pop()
        if isinstance(value, dict):
            if set(value) == {'digest', 'byte_len'}:
                digest = value['digest']
                require(isinstance(digest, str), 'invalid artifact digest')
                previous = references.setdefault(digest, value)
                require(canonical(previous) == canonical(value), 'conflicting artifact lengths')
                require(len(references) <= MAX_REFERENCES, 'too many artifact references')
            else:
                stack.extend(value.values())
        elif isinstance(value, list):
            stack.extend(value)
    verified_bytes = 0
    for reference in references.values():
        verified_bytes += len(bridge_artifact(store, reference))
        require(verified_bytes <= MAX_VERIFIED_BYTES, 'verification byte budget exceeded')
    selected, attempts, schedule = verify_native_trials(
        snapshot['plan'], events, report, lambda reference: bridge_artifact(store, reference))
    if 'frozen_schedule' in status:
        require(canonical(status['frozen_schedule']) == canonical(schedule),
                'native schedule projection mismatch')
    return {'schema_version': 1, 'study_id': study, 'revision': revision,
            'snapshot_digest': sha256(canonical(snapshot)), 'report_ref': report_ref,
            'report_status': report.get('status'), 'finding': finding,
            'evidence_kind': plan['evidence_kind'], 'claim_scope': plan['claim_scope'],
            'evidence_scope_source': 'report_and_plan' if 'evidence_kind' in report else 'native_plan_only',
            'report_detail_fields': sorted(report),
            'limitations': report.get('limitations'), 'selected_candidate': selected,
            'native_attempts_digest': sha256(canonical(attempts)),
            'unretained_failed_configurations': sorted(ident for ident, value in attempts.items()
                if value.get('configuration_evidence') == 'reservation_digest_only_failed_trial'),
            'artifacts': sorted(references.values(), key=lambda v: v['digest']),
            'verified_artifacts': len(references), 'verified_bytes': verified_bytes,
            'production_adoption_allowed': False}


def collect_bridge_finding(root, study_id, output):
    from bridge_lifecycle import load_bridge, native
    root, output = safe_path(root, must_exist=True), safe_path(output)
    require(not output.is_relative_to(root / 'store'), 'collection must be outside native store')
    require(not output.exists(), 'collection output already exists')
    config = load_bridge(root)
    status = native(root, 'status', study_id)
    finding = verify_bridge_finding(status, root / 'store')
    output.mkdir()
    raw = bridge_artifact(root / 'store', finding['report_ref'])
    new_bytes(output / 'report.json', raw)
    binding = {'schema_version': 1, 'bridge_root': str(root), 'research': config['research'],
               'finding': finding, 'report_digest': sha256(raw)}
    new_json(output / 'finding.json', binding)
    # A new native read blocks publication acceptance if source state changed while reading.
    verify_collected_finding(root, output)
    return binding


def verify_collected_finding(root, output):
    from bridge_lifecycle import load_bridge, native
    root, output = safe_path(root, must_exist=True), safe_path(output, must_exist=True)
    config = load_bridge(root)
    binding = read_json(output / 'finding.json')
    require(isinstance(binding, dict) and set(binding) ==
            {'schema_version', 'bridge_root', 'research', 'finding', 'report_digest'},
            'invalid collection binding')
    require(type(binding['schema_version']) is int and binding['schema_version'] == 1,
            'unsupported collection schema')
    require(binding['bridge_root'] == str(root)
            and canonical(binding['research']) == canonical(config['research']),
            'collection belongs to different bridge or executable')
    require(type(binding['finding']) is dict and type(binding['finding'].get('study_id')) is str
            and re.fullmatch(r'[A-Za-z0-9_-]{1,64}', binding['finding']['study_id']),
            'invalid collected finding identity')
    require(type(binding['report_digest']) is str
            and re.fullmatch(r'sha256:[0-9a-f]{64}', binding['report_digest']),
            'invalid collected report digest')
    raw = read_bytes(output / 'report.json', MAX_ARTIFACT)
    require(sha256(raw) == binding['report_digest'], 'collected report changed')
    status = native(root, 'status', binding['finding']['study_id'])
    current = verify_bridge_finding(status, root / 'store')
    require(canonical(current) == canonical(binding['finding']), 'stale or mutated native finding')
    require(canonical(parse_json(raw)) == canonical(status['report']), 'collected report mismatch')
    return binding
