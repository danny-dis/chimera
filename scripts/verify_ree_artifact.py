"""Qualify authored trusted-local non-JS artifacts using an explicit operator binary.

No Cargo, install, network request, CLR load, or target execution is performed by
this harness. Local byte/source identity is NOT compiler provenance for the Rust
binary. Helper unit tests do not constitute real-provider qualification.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import time
import zipfile
from ree_artifact_checks import validate_inventory_fixture, validate_fixture_members
from ree_artifact_projection import validate_report_projection

ROOT = Path(__file__).resolve().parents[1]


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def strict_json(data):
    def pairs(items):
        result = {}
        for key, value in items:
            require(key not in result, 'duplicate JSON key: ' + key)
            result[key] = value
        return result

    def constant(value):
        raise ValueError('nonfinite JSON: ' + value)

    return json.loads(data, object_pairs_hook=pairs, parse_constant=constant)


def digest(path):
    h = hashlib.sha256()
    with Path(path).open('rb') as handle:
        for data in iter(lambda: handle.read(65536), b''):
            h.update(data)
    return h.hexdigest()


def sha(data):
    return hashlib.sha256(data).hexdigest()


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':'), allow_nan=False)


def same_file(value, path):
    try:
        return Path(value).samefile(path)
    except (OSError, TypeError, ValueError):
        return False


def snapshot_tree(root):
    root = Path(root)
    require(root.is_dir() and not root.is_symlink(), 'snapshot requires ordinary directory')
    result = {'.': {'kind': 'directory'}}
    for path in sorted(root.rglob('*')):
        require(not path.is_symlink() and not (getattr(path.lstat(), 'st_file_attributes', 0) & 0x400),
                'snapshot link/reparse point')
        key = path.relative_to(root).as_posix()
        if path.is_dir():
            result[key] = {'kind': 'directory'}
        else:
            require(path.is_file(), 'snapshot special file')
            result[key] = {'kind': 'file', 'bytes': path.stat().st_size, 'sha256': digest(path)}
    return result


def source_inventory():
    paths = set((ROOT / 'crates').rglob('*.rs'))
    paths.update((ROOT / 'crates').rglob('Cargo.toml'))
    paths.update([ROOT / 'Cargo.toml', ROOT / 'Cargo.lock', Path(__file__),
                  ROOT / 'scripts/ree_fixture_metadata.py', ROOT / 'scripts/ree_artifact_checks.py', ROOT / 'scripts/ree_artifact_projection.py', ROOT / 'tasks/ree/parity.json'])
    paths.update((ROOT / 'tests/python').glob('test_ree_artifact*.py'))
    for name in ('.cargo/config', '.cargo/config.toml', 'rust-toolchain.toml'):
        if (ROOT / name).is_file():
            paths.add(ROOT / name)
    return {p.relative_to(ROOT).as_posix(): digest(p) for p in sorted(paths)}


def validate_evidence(data, report, target, profile):
    """Independent current-fixture checks; not full upstream schema authentication."""
    raw = strict_json(data)
    operation, provider = {
        'inventory': ('inspect_artifact', 'rea-artifact-graph'),
        'managed-artifact': ('inspect_managed_artifact', 'rea-dotnet-static'),
        'managed-members': ('inspect_managed_members', 'rea-dotnet-static'),
        'pe-resources': ('inspect_pe_resources', 'rea-pe-resources'),
    }[profile]
    require(raw.get('operation') == report.get('operation') == operation, 'operation changed')
    require(raw.get('provider', {}).get('id') == provider and raw['provider'].get('version') == '1', 'wrong provider')
    require(raw.get('predicate_type') == 'rea.analysis' and raw.get('confidence') == 'observed'
            and raw.get('authority') == 'shipped-artifact' and 'analysis_profile' in raw
            and raw['analysis_profile'] is None and 'raw_result' in raw and raw['raw_result'] is None,
            'wrong static evidence envelope')
    require(raw['subject']['format'] == report.get('format'), 'subject/report format changed')
    require(raw.get('evidence_id') == report.get('evidence_id'), 'evidence ID changed')
    require(same_file(raw['subject']['local_path'], target), 'wrong subject file identity')
    expected_hash = digest(target)
    require(raw['subject']['digest']['sha256'] == report.get('artifact_sha256') == expected_hash,
            'artifact bytes changed')
    require(report.get('schema') == 'ghost-ree-artifact-report-v1', 'wrong report schema')
    require(report.get('raw_sha256') == sha(data), 'raw evidence bytes changed')
    require(report.get('runtime_verified') is False and report.get('reconstruction_authorized') is False,
            'static evidence promoted to runtime/reconstruction')
    n = raw['normalized_result']
    validate_report_projection(raw, report, profile)
    facts = {}
    if profile == 'inventory':
        arrays, facts = validate_inventory_fixture(raw, target)
    else:
        require(same_file(n['artifact']['path'], target) and n['artifact']['sha256'] == expected_hash,
                'result artifact identity changed')
        if profile.startswith('managed'):
            require(raw['parameters'] == {}, 'managed parameters changed')
            require(n['artifact']['byte_length'] == target.stat().st_size, 'managed byte length changed')
            require(n['coverage']['state'] == 'complete' and n['coverage']['issues'] == [], 'authored managed fixture incomplete')
        if profile == 'managed-artifact':
            require(n['classification']['status'] == 'managed' and n['classification']['implementation'] == 'cil',
                    'authored managed classification missing')
            require(n['assembly']['name'] == 'ManagedFixture' and n['assembly']['version'] == '1.2.3.4',
                    'wrong authored assembly identity')
            arrays = {k: n[k] for k in ('references', 'resources', 'attributes')}
            facts = {'assembly_version': n['assembly']['version'], 'assembly_name': n['assembly']['name']}
        elif profile == 'managed-members':
            require(n['identity_scope']['requires_artifact_sha256'] == expected_hash, 'member token digest changed')
            require(n['identity_scope'].get('requires_mvid') == n.get('module', {}).get('mvid'), 'member MVID changed')
            facts = validate_fixture_members(n, Path(target).read_bytes())
            arrays = {k: n[k] for k in ('types', 'fields', 'methods', 'member_refs', 'call_edges', 'field_accesses')}
        else:
            require(n['artifact']['bytes'] == target.stat().st_size and n['coverage']['status'] == 'complete',
                    'PE resource identity/coverage changed')
            require(raw['parameters']['max_file_bytes'] == 67108864 and raw['parameters']['max_entries'] == 4096,
                    'resource admission limits changed')
            require(same_file(raw['parameters']['path'], target), 'resource parameter file changed')
            contents = Path(target).read_bytes()
            for resource in n['resources']:
                location = resource['payload']['location']
                start, length = location['offset'], location['bytes']
                require(type(start) is int and type(length) is int and 0 <= start <= len(contents)
                        and 0 <= length <= len(contents) - start, 'resource payload outside file')
                require(sha(contents[start:start + length]) == resource['payload']['sha256'], 'resource payload digest changed')
            arrays = {k: n[k] for k in ('resources', 'directories', 'icon_groups')}
            facts = {'resource_count': len(n['resources']), 'machine': n['machine']}
    expected_counts = {k: len(v) for k, v in arrays.items()}
    counts = report.get('counts', {})
    required = set(expected_counts) - ({'attributes'} if profile == 'managed-artifact' else set())
    require(required.issubset(counts), 'required counts missing')
    for key, value in counts.items():
        require(key in expected_counts and type(value) is int and value == expected_counts[key], 'report count changed')
    return {'facts': facts, 'counts': counts, 'raw_sha256': sha(data)}


def pin_record(record):
    record = Path(record)
    return {name: digest(record / name) for name in ('manifest.json', 'report.json', 'analysis.stdout', 'analysis.stderr')}


def require_pinned(record, pinned):
    require(pin_record(record) == pinned, 'saved artifact record changed')


def run(command, directory, name, timeout=600):
    start = time.monotonic()
    try:
        result = subprocess.run([str(v) for v in command], cwd=directory, capture_output=True, timeout=timeout)
    except subprocess.TimeoutExpired as exc:
        (directory / (name + '.stdout')).write_bytes(exc.stdout or b'')
        (directory / (name + '.stderr')).write_bytes(exc.stderr or b'')
        raise RuntimeError(name + ' exceeded explicit deadline') from exc
    (directory / (name + '.stdout')).write_bytes(result.stdout)
    (directory / (name + '.stderr')).write_bytes(result.stderr)
    require(result.returncode == 0, name + ' failed; see retained stderr')
    return {'command': [str(v) for v in command], 'returncode': result.returncode,
            'elapsed_seconds': time.monotonic() - start, 'stdout_sha256': sha(result.stdout), 'stderr_sha256': sha(result.stderr)}


def main():
    if sys.flags.optimize:
        raise RuntimeError('optimized Python is not qualified')
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ('binary', 'node', 'rea', 'csc', 'cc', 'output'):
        parser.add_argument('--' + flag, required=True)
    parser.add_argument('--trusted-local', action='store_true')
    parser.add_argument('--deadline-ms', type=int, default=180000)
    args = parser.parse_args()
    require(args.trusted_local, 'explicit trusted-local acknowledgement required')
    require(1 <= args.deadline_ms <= 300000, 'deadline out of range')
    paths = {k: Path(getattr(args, k)).resolve(strict=True) for k in ('binary', 'node', 'rea', 'csc', 'cc')}
    require(all(p.is_file() for p in paths.values()), 'explicit tools must exist')
    output = Path(args.output).absolute()
    parent = output.parent.resolve(strict=True)
    allowed = (ROOT / '.agent-work/ree').resolve(strict=True)
    require(parent.is_relative_to(allowed) and not output.exists(), 'fresh output below existing ignored REE parent required')
    require(all(not p.is_relative_to(output) for p in paths.values()), 'output overlaps a tool')
    package = paths['rea'].parent.parent
    require(strict_json((package / 'package.json').read_bytes())['version'] == '6.4.0', 'wrong pinned REA release')
    baseline = strict_json((ROOT / 'tasks/ree/parity.json').read_bytes())['installed_release']
    require(baseline['name'] == 'rea-agents' and baseline['version'] == '6.4.0', 'wrong REA inventory baseline')
    for item in baseline['files']:
        require(digest(package / item['path']) == item['sha256'], 'installed REA file differs from pinned baseline: ' + item['path'])
    frozen = {'sources': source_inventory(), 'tools': {k: digest(p) for k, p in paths.items()},
              'provider': snapshot_tree(package)}
    output = parent / output.name
    output.mkdir()
    try:
        fixtures = output / 'fixtures'
        fixtures.mkdir()
        csharp = fixtures / 'ManagedFixture.cs'
        csharp.write_text('''using System; using System.Reflection;
[assembly: AssemblyVersion("1.2.3.4")]
namespace GhostReeFixture { public static class Calculator {
public static int Clamp(int x,int lo,int hi) { if(lo>hi) throw new ArgumentException("bounds"); return Math.Min(Math.Max(x,lo),hi); }
public static string Describe(int x) { return "value="+x.ToString(); }
} }
''', encoding='utf-8')
        native_source = fixtures / 'NativeFixture.c'
        native_source.write_text('#include <stdio.h>\nint main(void) { FILE *f=fopen("TARGET_EXECUTED", "w"); if(f){fputs("must not run",f);fclose(f);} return 0; }\n', encoding='utf-8')
        managed, native = fixtures / 'ManagedFixture.dll', fixtures / 'NativeFixture.exe'
        commands = [run([paths['csc'], '/nologo', '/target:library', '/out:' + str(managed), csharp], output, 'csc'),
                    run([paths['cc'], native_source, '-O0', '-o', native], output, 'cc')]
        archive = fixtures / 'MixedPackage.zip'
        with zipfile.ZipFile(archive, 'x', compression=zipfile.ZIP_DEFLATED) as z:
            z.write(native, 'native/NativeFixture.exe')
            z.write(managed, 'managed/ManagedFixture.dll')
            z.writestr('README.txt', 'Authored nonexecuted static fixtures, not an APK.\n')
        inputs = snapshot_tree(fixtures)
        cases = [('managed-artifact', managed), ('managed-members', managed),
                 ('pe-resources', native), ('pe-resources', managed), ('inventory', archive), ('inventory', native)]
        records = []
        for index, (profile, target) in enumerate(cases):
            record = output / ('record-' + str(index))
            command = [paths['binary'], '--node', paths['node'], '--rea', paths['rea'],
                       '--operation', profile, '--allowed-root', fixtures, '--target', target,
                       '--output', record, '--trusted-local', '--deadline-ms', str(args.deadline_ms)]
            commands.append(run(command, output, 'run-' + str(index), timeout=args.deadline_ms / 1000 * 4 + 30))
            raw = (record / 'analysis.stdout').read_bytes()
            report = strict_json((record / 'report.json').read_bytes())
            cli = strict_json((output / ('run-' + str(index) + '.stdout')).read_bytes())
            require(canonical(cli) == canonical(report), 'CLI/persisted report changed')
            manifest = strict_json((record / 'manifest.json').read_bytes())
            require(manifest['state'] == 'complete' and manifest['input_unchanged'] is True,
                    'inspection did not complete with unchanged inputs')
            require(same_file(manifest['target'], target) and manifest['operation'] == report['operation'], 'manifest request changed')
            require(manifest['report_sha256'] == digest(record / 'report.json') and manifest['analysis_sha256'] == sha(raw), 'manifest evidence changed')
            require(same_file(manifest['config']['node'], paths['node']) and same_file(manifest['config']['dispatcher'], paths['rea']), 'manifest runtime changed')
            require(manifest['dispatcher_sha256'] == frozen['tools']['rea'] and manifest['node_bytes'] == paths['node'].stat().st_size, 'manifest tool identity changed')
            checked = validate_evidence(raw, report, target, profile)
            records.append({'record': str(record), 'profile': profile, 'target': str(target), 'pins': pin_record(record), **checked})
        require(snapshot_tree(fixtures) == inputs, 'authored inputs changed')
        for record in records:
            require_pinned(record['record'], record['pins'])
            validate_evidence((Path(record['record']) / 'analysis.stdout').read_bytes(),
                              strict_json((Path(record['record']) / 'report.json').read_bytes()),
                              Path(record['target']), record['profile'])
        require(source_inventory() == frozen['sources'], 'sources changed during qualification')
        require({k: digest(p) for k, p in paths.items()} == frozen['tools'] and snapshot_tree(package) == frozen['provider'], 'tools/provider changed')
        require(not any(output.rglob('TARGET_EXECUTED')), 'native execution sentinel appeared')
        receipt = {'schema': 'ghost-ree-artifact-qualification-v1', 'state': 'passed', 'records': records,
                   'commands': commands, 'identity': frozen, 'fixture_inventory': inputs,
                   'target_execution': 'not-requested; no sentinel observed; not OS execution attestation',
                   'rust_compiler_provenance': 'not-claimed-by-this-harness', 'general_reconstruction': False,
                   'hostile_input_isolation': False, 'cross_host_execution': False}
        (output / 'qualification.json').write_text(json.dumps(receipt, indent=2), encoding='utf-8')
        print(json.dumps({'state': 'passed', 'receipt': str(output / 'qualification.json'), 'record_count': len(records),
                          'facts': [r['facts'] for r in records]}, indent=2))
    except Exception as exc:
        (output / 'failure.json').write_text(json.dumps({'state': 'failed', 'error': str(exc)}, indent=2), encoding='utf-8')
        raise


if __name__ == '__main__':
    main()
