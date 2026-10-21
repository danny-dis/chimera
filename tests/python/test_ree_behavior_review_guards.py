"""Synthetic qualification guards; only Unicode output exercises the actual Python CLI.

These fixtures are not real observer, Cargo, Node or provider execution evidence.
"""
import copy
import importlib
import json
import os
from pathlib import Path
import subprocess
import sys

import pytest
import test_ree_behavior_proposals as fixtures

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))


@pytest.fixture
def evidence():
    fixture = fixtures.BehaviorProposalTests()
    fixture.setUp()
    try:
        yield fixture
    finally:
        fixture.doCleanups()


def test_actual_unicode_cli_emits_utf8_under_cp1252(evidence):
    evidence.manifest['probes'][0]['input'] = {'text': '\u96ea\U0001f642'}
    evidence.receipt['probes'][0]['input'] = evidence.manifest['probes'][0]['input']
    blob = fixtures.encoded(evidence.manifest)
    (evidence.evidence / 'probe-manifest.json').write_bytes(blob)
    evidence.receipt['probes_sha256'] = fixtures.hashed(blob)
    pin = evidence.retain()
    env = dict(os.environ, PYTHONIOENCODING='cp1252', PYTHONUTF8='0')
    result = subprocess.run([sys.executable, str(ROOT / 'scripts/ree_behavior_proposals.py'),
        '--observations', str(evidence.evidence), '--receipt-sha256', pin],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env, check=False)
    assert result.returncode == 0, result.stderr.decode('ascii', errors='replace')
    report = json.loads(result.stdout.decode('utf-8'))
    assert report['proposals'][0]['input'] == {'text': '\u96ea\U0001f642'}
    assert '\u96ea\U0001f642'.encode('utf-8') in result.stdout


def test_synthetic_observation_binding_rejects_substituted_identities(evidence):
    qualifier = importlib.import_module('verify_ree_behavior_discovery')
    validate = getattr(qualifier, 'validate_observation_binding', None)
    assert callable(validate), 'qualifier lacks requested observation identity validation'
    source = evidence.root / 'source'
    source.mkdir()
    (source / 'main.cjs').write_bytes(b'// synthetic, not executed')
    node = evidence.root / 'node.exe'
    node.write_bytes(b'synthetic, not executable')
    manifest = evidence.root / 'public.json'
    manifest.write_bytes(fixtures.encoded(evidence.manifest))
    binding = dict(source=source, node=node, manifest=manifest,
        source_sha256=qualifier.source_digest(source), node_sha256=qualifier.digest(node),
        probes_sha256=qualifier.digest(manifest))
    receipt = dict(evidence.receipt, **{key: binding[key] for key in
        ['source_sha256', 'node_sha256', 'probes_sha256']})
    validate(receipt, **binding)
    for key in ['source_sha256', 'node_sha256', 'probes_sha256',
                'source_root', 'entry', 'node', 'probe_manifest']:
        for value in [True, 1, None, [], {}, '0' * 64, str(manifest) if key != 'probe_manifest' else str(node)]:
            with pytest.raises(RuntimeError):
                validate(dict(receipt, **{key: value}), **binding)
    for change in [dict(receipt['probes'][0], input=True),
                   dict(receipt['probes'][0], input=1),
                   dict(receipt['probes'][0], id=True),
                   dict(receipt['probes'][0], expected='extra')]:
        with pytest.raises(RuntimeError):
            validate(dict(receipt, probes=[change]), **binding)
    # Existing-file identity, not lexical equality, admits Windows verbatim aliases.
    if os.name == 'nt':
        alias = dict(receipt, entry='\\\\?\\' + receipt['entry'])
        validate(alias, **binding)


def test_final_reconciliation_rejects_late_evidence_corruption(evidence):
    qualifier = importlib.import_module('verify_ree_behavior_discovery')
    reconcile = getattr(qualifier, 'reconcile_observations', None)
    assert callable(reconcile), 'final accepted-evidence reconciliation missing'
    source = evidence.root / 'source'
    source.mkdir()
    (source / 'main.cjs').write_bytes(b'// synthetic, not executed')
    node = evidence.root / 'node.exe'
    node.write_bytes(b'synthetic, not executable')
    manifest = evidence.root / 'public.json'
    manifest.write_bytes(fixtures.encoded(evidence.manifest))
    request = dict(source=source, node=node, manifest=manifest,
        source_sha256=qualifier.source_digest(source), node_sha256=qualifier.digest(node),
        probes_sha256=qualifier.digest(manifest))
    evidence.receipt.update({key: request[key] for key in ['source_sha256', 'node_sha256', 'probes_sha256']})
    pin = evidence.retain()
    proposal = qualifier.derive_proposals(evidence.evidence, pin)
    records = [{'directory': evidence.evidence, 'receipt_sha256': pin,
                'receipt': copy.deepcopy(evidence.receipt), 'request': request}]
    reconcile(records, [proposal])
    (evidence.evidence / '0-0.stdout').write_bytes(b'late corruption')
    with pytest.raises(RuntimeError):
        reconcile(records, [proposal])
