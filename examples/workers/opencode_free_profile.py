"""Cooperative, process-only OpenCode policy; not a billing attestation or sandbox."""
import json
import re
import subprocess


def _names(config, field):
    values = config.get(field, {})
    pattern = r'[\w. -]{1,128}' if field == 'agent' else r'[A-Za-z0-9_.-]{1,128}'
    if not isinstance(values, dict) or any(
            not isinstance(name, str) or not re.fullmatch(pattern, name)
            for name in values):
        raise ValueError
    return set(values)


def validate_selection(model, steps):
    if not isinstance(model, str) or not re.fullmatch(
            r'(?:openrouter/[A-Za-z0-9_.~:/-]+:free|opencode/[A-Za-z0-9_.-]+-free)', model):
        raise ValueError('An explicit free SKU model ID is required')
    if type(steps) is not int or not 1 <= steps <= 16:
        raise ValueError('Build agent steps must be an integer from 1 to 16')


def build_profile(config, model, steps):
    """Build the restrictive overlay from complete resolved metadata."""
    validate_selection(model, steps)
    try:
        if not isinstance(config, dict):
            raise ValueError
        agents = _names(config, 'agent') | {'build', 'title', 'summary', 'compaction'}
        servers = _names(config, 'mcp')
    except (ValueError, TypeError):
        raise ValueError('Unable to resolve safe OpenCode profile names') from None
    profile = {
        'snapshot': False, 'model': model, 'small_model': model,
        'agent': {name: {'model': model} for name in sorted(agents)},
        'mcp': {name: {'enabled': False} for name in sorted(servers)},
    }
    profile['agent']['build'].update({
        'steps': steps,
        'permission': {tool: 'deny' for tool in (
            'external_directory', 'task', 'bash', 'question', 'webfetch', 'websearch', 'skill')},
    })
    return profile


def free_profile(program, model, steps, workspace, env, *, discovery_timeout=10):
    """Longer discovery bounds are explicit operator preparation only."""
    validate_selection(model, steps)
    if type(discovery_timeout) is not int or not 1 <= discovery_timeout <= 120:
        raise ValueError('Discovery timeout must be an integer from 1 to 120')
    try:
        resolved = subprocess.run(
            [program, 'debug', 'config', '--pure'], cwd=workspace, env=dict(env),
            stdin=subprocess.DEVNULL, capture_output=True, timeout=discovery_timeout,
            text=True, encoding='utf-8', errors='strict',
        )
        if resolved.returncode != 0:
            raise ValueError
        config = json.loads(resolved.stdout)
    except (OSError, subprocess.SubprocessError, ValueError, TypeError):
        raise ValueError('Unable to resolve safe OpenCode profile names') from None
    return build_profile(config, model, steps)
