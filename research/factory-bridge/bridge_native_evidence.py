"""Typed read-only bindings for the native trusted-local bundle and campaign."""
import json
import re
from bridge_common import canonical, parse_json, require, sha256

CONFIG_FIELDS = ('case_sensitive', 'path_weight', 'body_weight', 'min_match_score',
                 'chunk_bytes', 'overlap_bytes')


def native_digest(value):
    require(type(value) is str and re.fullmatch(r'sha256:[0-9a-f]{64}', value),
            'invalid native digest')
    return value


def native_config(value):
    require(type(value) is dict and set(value) == set(CONFIG_FIELDS), 'invalid native configuration fields')
    require(type(value['case_sensitive']) is bool, 'invalid native case flag')
    require(all(type(value[key]) is int and value[key] >= 0 for key in CONFIG_FIELDS[1:]),
            'invalid native configuration integer')
    require(value['path_weight'] <= 16 and value['body_weight'] <= 16
            and value['path_weight'] + value['body_weight'] > 0, 'invalid native weights')
    require(value['min_match_score'] <= 1000000 and 16 <= value['chunk_bytes'] <= 65536
            and value['overlap_bytes'] < value['chunk_bytes'], 'invalid native configuration bounds')
    return value


def native_config_wire(value):
    value = native_config(value)
    # Exact field order from CandidateConfig, not sorted object serialization.
    return json.dumps({key: value[key] for key in CONFIG_FIELDS},
                      separators=(',', ':'), allow_nan=False).encode('utf-8')


def native_campaign_events(snapshot):
    require(type(snapshot) is dict and type(snapshot.get('schema_version')) is int
            and snapshot['schema_version'] == 1 and type(snapshot.get('plan')) is dict
            and type(snapshot.get('events')) is list, 'invalid native snapshot/plan/history')
    events = []
    for value in snapshot['events']:
        if type(value) is dict and 'campaign' in value:
            campaign = value['campaign']
            require(type(campaign) is dict and type(campaign.get('event')) is dict
                    and type(campaign['event'].get('kind')) is str, 'invalid native campaign history')
            events.append(campaign['event'])
        else:
            require(type(value) in (str, dict), 'invalid native study history')
    return events


def verify_native_bundle(plan, events, report, read_artifact):
    require(type(plan) is dict and type(plan.get('schema_version')) is int
            and plan['schema_version'] == 1 and plan.get('evidence_kind') == 'fixture_conformance'
            and type(plan.get('claim_scope')) is str and plan['claim_scope'].strip(),
            'invalid native plan evidence scope')
    configurations = [event for event in events if event['kind'] in
                      ('configure', 'configure_budgeted', 'configure_scheduled', 'configure_adaptive')]
    require(len(configurations) == 1, 'expected one native bundle configuration')
    reference = configurations[0].get('manifest')
    manifest = parse_json(read_artifact(reference))
    require(type(manifest) is dict and set(manifest) ==
            {'schema_version', 'python', 'python_digest', 'baseline', 'candidates', 'files', 'parent_study'}
            and type(manifest['schema_version']) is int and manifest['schema_version'] == 1,
            'invalid native bundle schema')
    require(type(manifest['python']) is str and 0 < len(manifest['python']) <= 4096,
            'invalid native interpreter metadata')
    native_digest(manifest['python_digest'])  # Metadata only: never open a claimed interpreter path.
    require(manifest['parent_study'] is None or type(manifest['parent_study']) is str,
            'invalid native parent identity')
    baseline = native_config(manifest['baseline'])
    require(sha256(native_config_wire(baseline)) == native_digest(plan.get('baseline_digest')),
            'bundle baseline differs from native plan')
    require(type(manifest['candidates']) is list and 0 < len(manifest['candidates']) <= 16,
            'invalid native bundle search space')
    for config in manifest['candidates']:
        native_config(config)
    files = manifest['files']
    required = {'benchmark.json', 'evaluator.py', 'protocol.py', 'ranker.py'}
    optional = {'exploration.json', 'confirmation.json'}
    require(type(files) is dict and required <= set(files) <= required | optional
            and ('exploration.json' in files) == ('confirmation.json' in files),
            'invalid native bundle files')
    for member in files.values():
        read_artifact(member)  # Every typed member, not arbitrary .json blob decoding.
    require(files['benchmark.json']['digest'] == native_digest(plan.get('benchmark_digest'))
            and files['evaluator.py']['digest'] == native_digest(plan.get('evaluator_digest')),
            'native bundle dataset/evaluator identity mismatch')
    if report.get('manifest') is not None:
        require(canonical(report['manifest']) == canonical(reference), 'report manifest differs from native event')
    return {'reference': reference, 'manifest': manifest, 'files': files}


def verify_native_trials(plan, events, report, read_artifact):
    """Bind report projections to reservations/observations, not each other."""
    attempts, schedules = {}, []
    purposes = {'baseline', 'proposal', 'selection', 'confirmation_baseline',
                'confirmation_finalist', 'reproduction'}
    for event in events:
        kind = event['kind']
        if kind in ('reserve', 'reserve_scheduled'):
            ident, purpose = event.get('attempt_id'), event.get('purpose')
            require(type(ident) is str and re.fullmatch(r'[A-Za-z0-9_-]{1,128}', ident)
                    and ident not in attempts and type(purpose) is str
                    and purpose in purposes, 'invalid native reservation')
            attempts[ident] = {'candidate_digest': native_digest(event.get('candidate_digest')),
                               'purpose': purpose, 'observed': False, 'successful': False,
                               'unknown_effect': False, 'artifacts': []}
        elif kind in ('observed', 'proposal_observed'):
            ident = event.get('attempt_id')
            require(type(ident) is str and ident in attempts
                    and not attempts[ident]['observed'], 'invalid native observation')
            success = event.get('successful') if kind == 'observed' else True
            unknown = event.get('unknown_effect') if kind == 'observed' else False
            require(type(success) is bool and type(unknown) is bool
                    and type(event.get('artifacts')) is list, 'invalid native observation fields')
            attempts[ident].update(observed=True, successful=success, unknown_effect=unknown,
                                   artifacts=event['artifacts'])
        elif kind == 'freeze_schedule':
            schedules.append(event.get('schedule'))
    require(all(value['observed'] and not value['unknown_effect'] for value in attempts.values()),
            'unresolved native reservation/observation')
    if report['status'] == 'completed':
        require(all(value['successful'] for value in attempts.values()),
                'completed report contradicts unsuccessful native attempts')
    require(len(schedules) <= 1, 'duplicate native finalist schedule')
    schedule = schedules[0] if schedules else None
    if schedule is not None:
        require(type(schedule) is dict and set(schedule) == {'finalist_digest', 'confirmation_session'},
                'invalid native finalist schedule')
        finalist = native_digest(schedule['finalist_digest'])
        session = schedule['confirmation_session']
        require(session is None or type(session) is dict, 'invalid confirmation session')
        if session is not None:
            require(session.get('study_id') == plan['study_id']
                    and session.get('baseline_digest') == plan['baseline_digest']
                    and session.get('finalist_digest') == finalist, 'confirmation finalist identity mismatch')
        for value in attempts.values():
            if value['purpose'] in ('reproduction', 'confirmation_finalist'):
                require(value['candidate_digest'] == finalist, 'frozen finalist differs from final-phase reservation')
            elif value['purpose'] == 'confirmation_baseline':
                require(value['candidate_digest'] == plan['baseline_digest'], 'confirmation baseline mismatch')
    trials = report.get('trials')
    if 'trials' in report:
        require(type(trials) is list, 'invalid native report trials')
        seen = set()
        for trial in trials:
            require(type(trial) is dict and type(trial.get('trial_id')) is str,
                    'invalid report trial identity')
            ident = trial['trial_id']
            require(ident in attempts and ident not in seen, 'report/native trial identity mismatch')
            seen.add(ident)
            actual = attempts[ident]
            for field in ('purpose', 'successful', 'unknown_effect'):
                require(field in trial and canonical(trial[field]) == canonical(actual[field]),
                        'report trial differs from native ' + field)
            for field in ('candidate_digest', 'observed', 'artifacts'):
                if field in trial:
                    require(canonical(trial[field]) == canonical(actual[field]),
                            'report trial differs from native ' + field)
        require(seen == set(attempts), 'report omitted native trials')
    else:
        require(report['status'] in ('cancelled', 'failed'), 'completed report lacks trial detail')
    candidates = report.get('candidates', [])
    require(type(candidates) is list and len(candidates) <= 128, 'invalid report candidates')
    configs = []
    seen = set()
    for candidate in candidates:
        require(type(candidate) is dict and type(candidate.get('trial_id')) is str,
                'invalid report candidate identity')
        ident = candidate['trial_id']
        require(ident in attempts and ident not in seen, 'candidate/native trial identity mismatch')
        seen.add(ident)
        actual = attempts[ident]
        require(actual['purpose'] == 'selection', 'candidate is not a native selection')
        config = native_config(candidate.get('config'))
        digest = actual['candidate_digest']
        require(sha256(native_config_wire(config)) == digest,
                'configuration differs from native reservation digest')
        refs = [ref for ref in actual['artifacts'] if type(ref) is dict and ref.get('digest') == digest]
        if refs:
            raw = read_artifact(refs[0])
            require(canonical(native_config(parse_json(raw))) == canonical(config),
                    'configuration differs from native trial artifact')
            actual['configuration_evidence'] = 'retained_raw_artifact'
        else:
            require(actual['successful'] is False and report['status'] in ('failed', 'cancelled'),
                    'successful configuration missing from native trial observation')
            actual['configuration_evidence'] = 'reservation_digest_only_failed_trial'
        configs.append({'config': config, 'reference': refs[0] if refs else None, 'trial_id': ident})
    index = report.get('selected_candidate_index')
    if index is None:
        if report['status'] == 'completed' and schedule is not None:
            require(schedule['finalist_digest'] == plan['baseline_digest'],
                    'report omitted the native non-baseline finalist')
        return None, attempts, schedule
    require(type(index) is int and 0 <= index < len(configs), 'invalid selected candidate index')
    selected = configs[index]
    require(attempts[selected['trial_id']]['successful'] is True and selected['reference'] is not None,
            'selected native trial was unsuccessful or lacks retained configuration')
    require(schedule is not None and schedule['finalist_digest'] == selected['reference']['digest'],
            'selected configuration differs from frozen native finalist')
    return selected, attempts, schedule
