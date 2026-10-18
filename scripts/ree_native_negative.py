"""Require the pinned Ghidra procedure-resolution refusal, not any failed process."""
from pathlib import Path
from verify_ree_artifact import digest, require, same_file, strict_json


def validate_missing_procedure(directory, target, selector):
    directory=Path(directory)
    manifest=strict_json((directory/'manifest.json').read_bytes())
    require(manifest.get('state')=='failed' and not (directory/'report.json').exists(), 'missing procedure became successful evidence')
    require(same_file(manifest.get('target'),target) and manifest.get('query')=={'operation':'function','selector':selector},
            'missing-procedure request binding differs')
    capture=strict_json((directory/'analysis.json').read_bytes())
    require(type(capture.get('exit_code')) is int and capture['exit_code']!=0
            and capture.get('capture')=='file-streamed','negative control lacks completed nonzero capture')
    for stream in ('stdout','stderr'):
        file=directory/('analysis.'+stream)
        require(capture.get(stream+'_sha256')==digest(file)
                and type(capture.get(stream+'_bytes')) is int and capture[stream+'_bytes']==file.stat().st_size,
                'negative-control capture changed')
    raw=strict_json((directory/'analysis.stdout').read_bytes())
    require(raw.get('error')=='Analysis failed' and raw.get('code')=='invalid_request',
            'negative control is not a procedure-resolution refusal')
    details=raw.get('details',{})
    expected=[{'path':[],'reason':'invalid_value','message':'Unknown Ghidra procedure name or address: '+selector}]
    require(details.get('operation')=='analyze_function' and details.get('issues')==expected,
            'negative control failed for a different reason')
    return {'code':raw['code'],'operation':details['operation'],'selector':selector,
            'stdout_sha256':digest(directory/'analysis.stdout'),'stderr_sha256':digest(directory/'analysis.stderr')}
