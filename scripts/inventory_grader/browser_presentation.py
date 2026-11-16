"""Persist raw rendered observations around the selected exact-text matcher."""
import json


def observe(policy, rows, output, phase, raw_text):
    observation = dict(phase=phase, raw_text=raw_text, observed_text=raw_text.strip(),
                       policy_sha256=policy.sha256, policy_id=policy.policy_id, matched=False)
    rows.append(observation)
    try:
        observation.update(policy.check(phase, observation['observed_text']))
    finally:
        (output / 'inventory-error-presentation.json').write_text(
            json.dumps(rows, indent=2), encoding='utf-8')
