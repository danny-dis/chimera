"""Qualify authored native PE analysis; no target launch or model call.

Requires a successful source-bound Cargo JSON build receipt, explicit Ghidra/JDK
and per-effect permission. GNU objdump is an independent static oracle, not a
behavioral-equivalence proof. This tool does not install or configure engines.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import time
from ree_native_fixture import SOURCE, oracle, validate_result
from ree_native_build import validate_native_build
from ree_native_negative import validate_missing_procedure
from verify_ree_artifact import digest, require, sha, snapshot_tree, strict_json

ROOT = Path(__file__).resolve().parents[1]


def source_inventory():
    paths = set((ROOT/'crates').rglob('*.rs')) | set((ROOT/'crates').rglob('Cargo.toml'))
    paths.update([ROOT/'Cargo.toml', ROOT/'Cargo.lock', ROOT/'rust-toolchain.toml', ROOT/'tasks/ree/parity.json'])
    for name in ('.cargo/config','.cargo/config.toml'):
        if (ROOT/name).is_file():
            paths.add(ROOT/name)
    paths.update((ROOT/'scripts').glob('*.py'))
    paths.update((ROOT/'scripts').glob('*.mjs'))
    paths.update((ROOT/'tests/python').glob('*.py'))
    return {p.relative_to(ROOT).as_posix():digest(p) for p in sorted(paths) if p.is_file()}


def validate_build(receipt, binary):
    return validate_native_build(receipt,binary,ROOT,source_inventory())


def run(command, directory, name, env, timeout=600, success=True):
    start = time.monotonic()
    command = [str(value) for value in command]
    try:
        result = subprocess.run(command, cwd=directory, env=env, capture_output=True, timeout=timeout)
    except subprocess.TimeoutExpired as exc:
        (directory/(name+'.stdout')).write_bytes(exc.stdout or b'')
        (directory/(name+'.stderr')).write_bytes(exc.stderr or b'')
        raise RuntimeError(name+' exceeded deadline; not an accepted negative result') from exc
    (directory/(name+'.stdout')).write_bytes(result.stdout)
    (directory/(name+'.stderr')).write_bytes(result.stderr)
    require((result.returncode == 0) is success, name+' returned unexpected status; see retained diagnostics')
    return {'command':command, 'exit_code':result.returncode, 'elapsed_seconds':time.monotonic()-start,
            'stdout_sha256':sha(result.stdout), 'stderr_sha256':sha(result.stderr)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('binary','build-receipt','node','rea','ghidra','java-home','cc','objdump','output'):
        parser.add_argument('--'+name, required=True)
    for name in ('trusted-local','allow-engine-execution','allow-loopback-ipc'):
        parser.add_argument('--'+name, action='store_true')
    parser.add_argument('--deadline-ms', type=int, default=300000)
    args = parser.parse_args()
    require(not sys.flags.optimize and args.trusted_local and args.allow_engine_execution and args.allow_loopback_ipc,
            'ordinary Python and explicit trusted-local/engine/loopback permissions required')
    require(1 <= args.deadline_ms <= 300000, 'deadline out of range')
    paths = {key:Path(getattr(args,key)).resolve(strict=True)
             for key in ('binary','node','rea','ghidra','java_home','cc','objdump')}
    require(all(paths[key].is_file() for key in ('binary','node','rea','cc','objdump')), 'explicit tool file required')
    build = validate_build(args.build_receipt, paths['binary'])
    output = Path(args.output).absolute()
    allowed = (ROOT/'.agent-work/ree').resolve(strict=True)
    parent = output.parent.resolve(strict=True)
    require(parent.is_relative_to(allowed) and not output.exists(), 'fresh ignored REE output required')
    output = parent/output.name
    require(not any(path.is_relative_to(output) or output.is_relative_to(path)
                    for key,path in paths.items() if key in ('ghidra','java_home')), 'output overlaps engine')
    package = paths['rea'].parent.parent
    baseline = strict_json((ROOT/'tasks/ree/parity.json').read_bytes())['installed_release']
    for item in baseline['files']:
        require(digest(package/item['path']) == item['sha256'], 'REA package differs from pinned catalogue')
    frozen = {'sources':source_inventory(), 'build':build,
              'tools':{key:digest(path) for key,path in paths.items() if path.is_file()},
              'provider':snapshot_tree(package), 'ghidra':snapshot_tree(paths['ghidra']),
              'java_home':snapshot_tree(paths['java_home'])}
    output.mkdir()
    record = {'schema':'ghost-ree-native-qualification-v1','state':'running','identity':frozen,'records':[], 'commands':[]}
    receipt = output/'qualification.json'
    def save():
        receipt.write_text(json.dumps(record,indent=2),encoding='utf-8')
    env = {k:v for k,v in os.environ.items() if k.upper() in ('SYSTEMROOT','WINDIR','SYSTEMDRIVE','COMSPEC','PATHEXT')}
    env.update(PATH=os.pathsep.join([str(paths['cc'].parent),str(paths['node'].parent),os.path.join(os.environ['SYSTEMROOT'],'System32')]),
               HOME=str(output),USERPROFILE=str(output),TEMP=str(output),TMP=str(output),NO_COLOR='1')
    try:
        save()
        fixtures=output/'fixtures'
        fixtures.mkdir()
        source=fixtures/'native.c'
        source.write_text(SOURCE,encoding='utf-8')
        target=fixtures/'NativeFixture.dll'
        record['commands'].append(run([paths['cc'],source,'-shared','-nostdlib','-O0','-fno-inline',
            '-fno-stack-protector','-Wl,--entry,0','-Wl,--image-base,0x180000000','-Wl,--no-insert-timestamp','-o',target],output,'compile',env))
        record['commands'].append(run([paths['objdump'],'-d','-Mintel',target],output,'objdump',env))
        facts=oracle((output/'objdump.stdout').read_text())
        original=snapshot_tree(fixtures)
        record.update(fixture_inventory=original,oracle=facts)
        base=[paths['binary'],'--node',paths['node'],'--rea',paths['rea'],'--ghidra',paths['ghidra'],
              '--java-home',paths['java_home'],'--allowed-root',fixtures,'--target',target,'--trusted-local',
              '--allow-engine-execution','--allow-loopback-ipc','--deadline-ms',str(args.deadline_ms),'--jvm-heap-mb','512']
        cases=[('function','ghost_score'),('instructions','ghost_scale'),('instructions','ghost_score')]
        for index,(operation,selector) in enumerate(cases):
            destination=output/('record-'+str(index))
            command=base+['--operation',operation,'--selector='+selector,'--output',destination]
            record['commands'].append(run(command,output,'run-'+str(index),env,timeout=args.deadline_ms/1000*3+30))
            raw=strict_json((destination/'analysis.stdout').read_bytes())
            report=strict_json((destination/'report.json').read_bytes())
            manifest=strict_json((destination/'manifest.json').read_bytes())
            record['commands'].append(run([paths['node'],ROOT/'scripts/ree_native_authenticate.mjs',
                package,destination/'analysis.stdout'],output,'authenticate-'+str(index),env,timeout=60))
            authenticated=strict_json((output/('authenticate-'+str(index)+'.stdout')).read_bytes())
            require(authenticated['evidence_id']==raw['evidence_id'], 'semantic evidence authentication differs')
            require(report == strict_json((output/('run-'+str(index)+'.stdout')).read_bytes()), 'CLI/persisted report differs')
            require(manifest['state']=='complete' and report['runtime_verified'] is False
                    and report['reconstruction_authorized'] is False, 'analysis promoted or incomplete')
            require(report['normalized_result']==raw['normalized_result'] and report['raw_sha256']==digest(destination/'analysis.stdout'),
                    'raw/result projection changed')
            require(raw['parameters'].get('procedure')==selector and raw['provider']['version']=='12.1.4'
                    and raw['subject']['digest']['sha256']==digest(target), 'request/provider/target identity differs')
            checked=validate_result(report['normalized_result'],operation,selector,facts)
            pins={name:digest(destination/name) for name in ('manifest.json','report.json','analysis.stdout','analysis.stderr')}
            record['records'].append({'directory':str(destination),'operation':operation,'selector':selector,'pins':pins,'facts':checked})
            require(snapshot_tree(fixtures)==original, 'fixture changed during native analysis')
            save()
        missing=output/'missing-procedure'
        tampered=strict_json((output/'record-0/analysis.stdout').read_bytes())
        tampered['normalized_result']['pseudocode']='forged output'
        tampered_file=output/'tampered-evidence.json'
        tampered_file.write_text(json.dumps(tampered),encoding='utf-8')
        record['commands'].append(run([paths['node'],ROOT/'scripts/ree_native_authenticate.mjs',package,tampered_file],
            output,'tampered-evidence',env,timeout=60,success=False))
        record['commands'].append(run(base+['--operation','function','--selector=ghost_missing','--output',missing],
            output,'missing',env,timeout=args.deadline_ms/1000*3+30,success=False))
        record['missing_procedure']=validate_missing_procedure(missing,target,'ghost_missing')
        for saved in record['records']:
            directory=Path(saved['directory'])
            require(saved['pins']=={name:digest(directory/name) for name in saved['pins']}, 'saved native record changed')
            validate_result(strict_json((directory/'report.json').read_bytes())['normalized_result'],
                            saved['operation'],saved['selector'],facts)
        require(source_inventory()==frozen['sources'] and snapshot_tree(fixtures)==original, 'sources/fixtures changed')
        require({key:digest(path) for key,path in paths.items() if path.is_file()}==frozen['tools']
                and snapshot_tree(package)==frozen['provider'] and snapshot_tree(paths['ghidra'])==frozen['ghidra']
                and snapshot_tree(paths['java_home'])==frozen['java_home'], 'tool/provider changed')
        record.update(state='passed',target_execution='not requested; static oracle only',
                      general_equivalence=False,hostile_code_isolation=False,resumability=False)
    except BaseException as exc:
        record.update(state='failed',error=repr(exc))
        raise
    finally:
        save()
        print(json.dumps({'state':record['state'],'receipt':str(receipt),'record_count':len(record['records'])}))

if __name__=='__main__':
    main()
