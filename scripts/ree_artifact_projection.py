"""Independently derive the Rust operator's bounded projection from raw evidence."""
import json


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def validate_report_projection(raw, report, profile):
    n = raw['normalized_result']
    limited = False
    limitations = []
    for items in (raw['limitations'], n['limitations']):
        require(isinstance(items, list), 'invalid limitations array')
        for item in items:
            require(isinstance(item, str), 'invalid limitation string')
            if len(limitations) < 64:
                short = item[:512]
                limited |= short != item
                if short not in limitations:
                    limitations.append(short)
            else:
                limited = True

    def bound(value):
        nonlocal limited
        if isinstance(value, str):
            limited |= len(value) > 512
            return value[:512]
        if isinstance(value, list):
            limited |= len(value) > 32
            return [bound(item) for item in value[:32]]
        if isinstance(value, dict):
            limited |= len(value) > 64
            return {key: bound(value[key]) for key in sorted(value)[:64]}
        return value

    if profile == 'managed-artifact':
        samples = {key: n.get(key) for key in ('classification', 'assembly', 'module', 'references')}
    elif profile == 'managed-members':
        samples = {'types': [v['full_name'] for v in n['types']],
                   'methods': [v['name'] for v in n['methods']],
                   'fields': [v['name'] for v in n['fields']]}
    elif profile == 'inventory':
        inv = n['substeps'][0]['evidence']['normalized_result']
        samples = {'paths': [v['logical_path'] for v in inv['occurrences']],
                   'formats': [v['format'] for v in inv['nodes']],
                   'next_operations': [v['operation'] for v in n['next_probes']],
                   'hypotheses': n['hypotheses'], 'unexplored_branches': n['unexplored_branches']}
    else:
        samples = {key: n[key] for key in ('resources', 'icon_groups', 'machine')}
    expected = {'provider': bound(raw['provider']), 'coverage': bound(n['coverage']),
                'samples': bound(samples), 'limitations': limitations}
    for key, value in expected.items():
        # Canonical JSON equality avoids Python bool/int aliases.
        require(json.dumps(report.get(key), sort_keys=True, ensure_ascii=True, allow_nan=False)
                == json.dumps(value, sort_keys=True, ensure_ascii=True, allow_nan=False),
                'report projection changed: ' + key)
    require(type(report.get('projection_limited')) is bool and report['projection_limited'] is limited,
            'projection truncation flag changed')
