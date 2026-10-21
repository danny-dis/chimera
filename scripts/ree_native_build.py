"""Local Cargo source/artifact binding. Hash receipts are not signed attestations."""
import json
from pathlib import Path
import tomllib
from verify_ree_artifact import digest, require, same_file, strict_json


def native_artifact(log, root):
    root=Path(root)
    artifacts=[]
    finished=[]
    for line in Path(log).read_text(errors='strict').splitlines():
        try:
            event=json.loads(line)
        except ValueError:
            continue
        if event.get('reason')=='compiler-artifact' and event.get('target',{}).get('name')=='ghost-ree-native':
            artifacts.append(event)
        if event.get('reason')=='build-finished':
            finished.append(event)
    require(len(artifacts)==1 and len(finished)==1 and finished[0].get('success') is True,
            'native compiler artifact/completion missing')
    artifact=artifacts[0]
    package=root/'crates/ghost-ree'
    version=tomllib.loads((root/'Cargo.toml').read_text())['workspace']['package']['version']
    require(artifact.get('package_id')=='path+'+package.as_uri()+'#'+version, 'wrong native Cargo package identity')
    require(same_file(artifact.get('manifest_path'),package/'Cargo.toml'), 'wrong native Cargo manifest')
    target=artifact['target']
    require(target.get('kind')==['bin'] and target.get('crate_types')==['bin']
            and same_file(target.get('src_path'),package/'src/bin/ghost-ree-native.rs'),
            'wrong native binary source/kind')
    require(artifact.get('profile',{}).get('test') is False, 'test-profile artifact is not a native operator build')
    return artifact


def capture_native_build(log, root):
    """Call directly after successful Cargo exit, before any executable consumer."""
    artifact=native_artifact(log,root)
    binary=Path(artifact['executable']).resolve(strict=True)
    require(binary.is_file(), 'Cargo native executable missing')
    return [{'path':str(binary),'sha256':digest(binary),
             **{key:artifact[key] for key in ('package_id','manifest_path','target','profile')}}]


def validate_native_build(receipt, binary, root, sources):
    data=strict_json(Path(receipt).read_bytes())
    require(data['state']=='passed' and data['exit_code']==0, 'native build did not pass')
    require(data['source_before']==data['source_after']==sources, 'native build source mismatch')
    log=Path(data['log'])
    require(digest(log)==data['log_sha256'], 'native build log changed')
    artifact=native_artifact(log,root)
    require(same_file(artifact['executable'],binary), 'native binary differs from Cargo artifact')
    entries=data.get('built_executables')
    require(isinstance(entries,list), 'missing build-time native executable digest')
    matching=[row for row in entries if isinstance(row,dict) and same_file(row.get('path'),binary)]
    require(len(matching)==1, 'native executable build binding missing or ambiguous')
    binding=matching[0]
    require(binding.get('sha256')==digest(binary), 'native executable replaced after its build receipt')
    require(all(binding.get(key)==artifact[key] for key in ('package_id','manifest_path','target','profile')),
            'native executable metadata differs from compiler artifact')
    return {'receipt':str(Path(receipt).resolve()),'sha256':digest(receipt),'log_sha256':digest(log),
            'executable_sha256':binding['sha256'],'package_id':artifact['package_id']}
