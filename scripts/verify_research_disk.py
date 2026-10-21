"""Frozen-CLI disk inventory and interrupted-initialization acceptance."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--benchmark-root', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    benchmark = args.benchmark_root.resolve(strict=True)
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    store = output / 'store'
    checks, commands = [], []
    identity = hashlib.sha256(binary.read_bytes()).hexdigest()

    def save():
        (output / 'receipt.json').write_text(json.dumps({'passed': bool(checks) and all(c['passed'] for c in checks), 'checks': checks, 'commands': commands, 'binary_sha256': identity, 'scope': 'regular-file payload accounting; not filesystem blocks or a hostile-writer quota'}, indent=2), encoding='utf-8')

    def check(name, valid):
        checks.append({'name': name, 'passed': bool(valid)})
        save()
        assert valid, name

    def cli(command, study, *extra, expected=0, fault=None):
        env = dict(os.environ)
        if fault:
            env['GHOST_RESEARCH_TEST_FAILPOINT'] = fault
        argv = [str(binary), command, '--store', str(store), '--study-id', study, *map(str, extra)]
        result = subprocess.run(argv, capture_output=True, timeout=60, env=env)
        index = len(commands)
        (output / f'command-{index}.stdout').write_bytes(result.stdout)
        (output / f'command-{index}.stderr').write_bytes(result.stderr)
        commands.append({'argv': argv, 'exit_code': result.returncode, 'fault': fault})
        save()
        assert result.returncode == expected, (argv, result.returncode, result.stderr.decode(errors='replace'))
        return json.loads(result.stdout) if result.stdout.strip() else None

    options = ('--benchmark-root', benchmark, '--python', sys.executable)
    cli('init', 'partial', *options, expected=86, fault='after_initial_materialization_admission')
    check('interrupted_init_has_no_unconfigured_snapshot', not (store / 'partial.json').exists())
    journal = store / '.materialization/partial.json'
    check('interrupted_init_retains_admission_journal', journal.is_file())
    check('admission_journal_declares_scope_and_limit', json.loads(journal.read_text())['scope'].startswith('regular-file payload'))
    before = sum(p.stat().st_size for p in store.rglob('*') if p.is_file())
    created = cli('init', 'fresh', *options)
    snapshot = created['snapshot']
    configured = snapshot['events'][0]['campaign']['event']
    check('new_study_uses_versioned_accounting', configured['kind'] == 'configure_scheduled')
    check('initial_allowance_carries_preexisting_partial_payload', configured['bundle_bytes'] >= before)
    inventory = created['disk_accounting']['store_inventory']
    files = [p for p in store.rglob('*') if p.is_file()]
    check('initial_inventory_counts_every_regular_file', inventory['files'] == len(files))
    check('initial_inventory_matches_independent_size_sum', inventory['payload_bytes'] == sum(p.stat().st_size for p in files))
    check('initial_physical_payload_below_retained_capacity', inventory['payload_bytes'] <= created['reserved_bytes'])
    extra = store / 'unreferenced-fixture.bin'
    extra.write_bytes(b'unreferenced fixture bytes')
    state = cli('status', 'fresh')
    check('unreferenced_file_not_omitted_from_inventory', state['disk_accounting']['store_inventory']['payload_bytes'] == inventory['payload_bytes'] + extra.stat().st_size)
    cli('cancel', 'fresh')
    before_export = sum(p.stat().st_size for p in store.rglob('*') if p.is_file())
    cli('export', 'fresh', '--output', store / 'inside-export', expected=2)
    check('managed_export_refused_without_materialization', not (store / 'inside-export').exists() and before_export == sum(p.stat().st_size for p in store.rglob('*') if p.is_file()))
    cli('export', 'fresh', '--output', output / 'outside-export')
    state = cli('status', 'fresh')
    check('external_export_preserves_authoritative_report', json.loads((output / 'outside-export/report.json').read_text()) == state['report'])
    check('cancelled_inventory_counts_retained_failure_journal', journal.is_file() and state['disk_accounting']['store_inventory']['payload_bytes'] == sum(p.stat().st_size for p in store.rglob('*') if p.is_file()))
    check('binary_unchanged', hashlib.sha256(binary.read_bytes()).hexdigest() == identity)
    check('check_names_unique', len(checks) == len({c['name'] for c in checks}))
    print(json.dumps({'passed': len(checks), 'receipt': str(output / 'receipt.json')}))


if __name__ == '__main__':
    main()
