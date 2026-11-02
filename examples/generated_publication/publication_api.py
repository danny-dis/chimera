"""Credential-safe fixed-owner transport for a frozen publication envelope."""
from pathlib import Path
import datetime
import hashlib
import json
import os
import subprocess
import urllib.request
from policy import validate,authorize,metadata,OWNER,BOT_ID,DESCRIPTION

ROOT=Path(__file__).resolve().parents[1]
C=ROOT/'control'
CON=validate(json.loads((C/'contract.json').read_text(encoding='utf-8')))
NAME=CON['repository_name']
TARGET=CON['target']
URL='https://github.com/'+TARGET+'.git'
GH='C:/Program Files/GitHub CLI/gh.exe'
CFG='C:/Users/pc/AppData/Local/GhostFactory/github'
HELPER='!"'+GH+'" auth git-credential'

def now():return datetime.datetime.now(datetime.timezone.utc).isoformat()
def save(path,value):Path(path).write_text(json.dumps(value,indent=2),encoding='utf-8')
def environment(bot=True):
    allowed={'SYSTEMROOT','WINDIR','COMSPEC','PATH','PATHEXT','HOME','USERPROFILE','APPDATA','LOCALAPPDATA','PROCESSOR_ARCHITECTURE','NUMBER_OF_PROCESSORS'}
    env={k:v for k,v in os.environ.items() if k.upper() in allowed}
    scratch=ROOT/'scratch';scratch.mkdir(exist_ok=True)
    env.update(TEMP=str(scratch),TMP=str(scratch),TMPDIR=str(scratch),GIT_TERMINAL_PROMPT='0',GCM_INTERACTIVE='Never',GIT_NO_REPLACE_OBJECTS='1',GH_PROMPT_DISABLED='1',PYTHONDONTWRITEBYTECODE='1',NO_COLOR='1',GOMAXPROCS='1')
    if bot:env['GH_CONFIG_DIR']=CFG
    return env

def run(argv,cwd=ROOT,data=None,sensitive=False,timeout=180,check=True):
    entry={'at':now(),'caller_pid':os.getpid(),'argv':list(map(str,argv)),'cwd':str(cwd),'sensitive_output_omitted':sensitive}
    process=subprocess.Popen(argv,cwd=cwd,env=environment(),stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    entry['pid']=process.pid
    try:out,err=process.communicate(data,timeout=timeout)
    except subprocess.TimeoutExpired:
        entry.update(outcome='timeout_unknown',finished_at=now())
        with (ROOT/'timeline.jsonl').open('a',encoding='utf-8') as f:f.write(json.dumps(entry)+'\n')
        raise RuntimeError('Child timeout; retain uncertain effects, never replay')
    entry.update(exit_code=process.returncode,finished_at=now())
    if not sensitive:entry.update(stdout_sha256=hashlib.sha256(out).hexdigest(),stderr_sha256=hashlib.sha256(err).hexdigest())
    with (ROOT/'timeline.jsonl').open('a',encoding='utf-8') as f:f.write(json.dumps(entry)+'\n')
    if check and process.returncode:raise RuntimeError('Command failed; inspect retained timeline without replay')
    return process.returncode,out,err

def git(args,cwd,**kwargs):return run(['git','--no-replace-objects',*args],cwd,**kwargs)[1]
def auth_args():return ['-c','credential.helper=','-c','credential.helper='+HELPER,'-c','credential.useHttpPath=false']
def api(path,method='GET',data=None,missing=False):
    authorize(CON,path,method,data)
    argv=[GH,'api',path,'--method',method,'-H','Accept: application/vnd.github+json']
    if data is not None:argv+=['--input','-']
    code,out,_=run(argv,data=json.dumps(data).encode() if data is not None else None,check=False,timeout=90)
    value=json.loads(out) if out.strip() else None
    if code:
        if missing and isinstance(value,dict) and str(value.get('status'))=='404':return None
        raise RuntimeError('GitHub operation failed; reconcile exact target, no replay: '+method+' '+path)
    return value

def identity():
    actor=api('user')
    assert (actor['login'],actor['id'])==(OWNER,BOT_ID),'Wrong API actor'
    return {'login':actor['login'],'id':actor['id']}
def git_identity(cwd):
    raw=git([*auth_args(),'credential','fill'],cwd,data=b'protocol=https\nhost=github.com\n\n',sensitive=True)
    fields=dict(line.split('=',1) for line in raw.decode().splitlines() if '=' in line)
    assert fields.get('password'),'No selected Git credential'
    request=urllib.request.Request('https://api.github.com/user',headers={'Authorization':'Bearer '+fields['password'],'Accept':'application/vnd.github+json','User-Agent':'GhostFactoryPublication'})
    with urllib.request.urlopen(request,timeout=45) as response:actor=json.load(response)
    del raw,fields,request
    assert (actor['login'],actor['id'])==(OWNER,BOT_ID),'Wrong Git selected actor'
    return {'login':actor['login'],'id':actor['id']}
def metadata_check(meta,expected_id=None):
    metadata(CON,meta)
    if expected_id is not None:assert meta['id']==expected_id
    return meta

def remote_refs():
    raw=git([*auth_args(),'ls-remote',URL],ROOT)
    return {ref:sha for line in raw.decode().splitlines() for sha,ref in [line.split()] if ref!='HEAD'}
