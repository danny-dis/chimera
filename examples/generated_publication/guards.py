"""Complete canonical payload, history and limited secret-pattern admission."""
import hashlib
import json
from pathlib import Path
import re
import stat
import shutil
from publication_api import C,ROOT,git,save,run

def contract():return json.loads((C/'contract.json').read_text(encoding='utf-8'))
def staged_diagnostic(root,base=None):
    args=['git','--no-replace-objects','diff','--cached','--check']
    if base:args.append(base)
    code,stdout,stderr=run(args,root,check=False)
    assert code in (0,2),'Git staging verification did not complete normally'
    return {'exit_code':code,'stdout_sha256':hashlib.sha256(stdout).hexdigest(),'stderr_sha256':hashlib.sha256(stderr).hexdigest()}

def check_staged(root):
    con=contract()
    actual=staged_diagnostic(root,con.get('base_commit') if con['mode']=='checkpoint' else None)
    assert actual==con['staged_check'],'Staging diagnostics differ from the approved canonical delta'
    save(ROOT/'staged-diagnostic-readback.json',actual)

def check_payload(root):
    root=Path(root);expected=contract()['files']
    paths=[p for p in root.rglob('*') if '.git' not in p.relative_to(root).parts]
    assert not any(stat.S_ISLNK(p.lstat().st_mode) or getattr(p.lstat(),'st_file_attributes',0)&0x400 for p in paths),'Payload links forbidden'
    files={p.relative_to(root).as_posix():p for p in paths if p.is_file()}
    assert set(files)=={i['path'] for i in expected},'Payload file allowlist mismatch'
    for item in expected:
        raw=files[item['path']].read_bytes()
        assert len(raw)==item['bytes'] and hashlib.sha256(raw).hexdigest()==item['sha256'],'Canonical payload drift'
    return len(files)

def scan(root,label,committed=False):
    patterns={'private-key':rb'-----BEGIN (?:RSA |EC |DSA |OPENSSH )?PRIVATE KEY-----',
              'github-token':rb'(?<![A-Za-z0-9_-])(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{25,})',
              'aws-key':rb'(?:AKIA|ASIA)[A-Z0-9]{16}',
              'service-token':rb'(?<![A-Za-z0-9_-])(?:sk-(?:proj-)?[A-Za-z0-9_-]{24,}|xox[baprs]-[A-Za-z0-9-]{20,})',
              'credential-url':rb'https?://[^\s/:@]{1,80}:[^\s/@]{5,}@'}
    findings=[]
    for item in contract()['files']:
        name=item['path']
        assert not any(p in {'.env','.venv','venv','__pycache__'} for p in Path(name).parts)
        raw=git(['show','HEAD:'+name],root) if committed else (Path(root)/name).read_bytes()
        findings += [{'path':name,'category':category} for category,pattern in patterns.items() if re.search(pattern,raw)]
    record={'files_scanned':len(contract()['files']),'findings':findings,'scope':'Known key/token/credential-URL patterns only; not exhaustive'}
    scanner=shutil.which('gitleaks')
    record['gitleaks_available']=bool(scanner)
    if scanner:
        code,_,_=run([scanner,'dir',str(root),'--no-banner','--redact=100','--report-format','json','--report-path',str(ROOT/(label+'-gitleaks-private.json'))],check=False)
        record['gitleaks_exit']=code
        assert code==0,'Gitleaks blocks publication; inspect only redacted path/category'
    save(ROOT/(label+'-scan.json'),record)
    assert not findings,'Secret-pattern finding blocks publication'
    return record

def assert_commit(root):
    con=contract();head=git(['rev-parse','HEAD'],root).decode().strip()
    assert git(['rev-parse','HEAD^{tree}'],root).decode().strip()==con['publication_tree']
    assert not git(['status','--porcelain','--untracked-files=all'],root).strip()
    count=1 if con['mode']=='new_project' else 2
    assert len(git(['rev-list','--all'],root).splitlines())==count,'Unexpected/private reachable history'
    parents=git(['rev-parse','HEAD^@'],root).decode().strip()
    assert parents==('' if con['mode']=='new_project' else con['base_commit']),'Wrong publication parent'
    actual={}
    for line in git(['ls-tree','-r','HEAD'],root).decode().splitlines():
        prefix,name=line.split('\t');mode,kind,blob=prefix.split();actual[name]=(mode,kind,blob)
    assert actual=={i['path']:(i['mode'],'blob',i['blob']) for i in con['files']}
    if con['mode']=='checkpoint':
        delta=sorted(git(['diff','--name-only',con['base_commit'],head],root).decode().splitlines())
        assert delta==con['delta_paths'],'Checkpoint scope mismatch'
    check_payload(root)
