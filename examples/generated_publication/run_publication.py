"""Prepare and execute one source-bound trusted Factory publication."""
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import shlex
import sys
import time

O=Path('C:/Users/pc/Documents/projects/ghost-autonomy')
sys.path[:0]=[str(O/'scripts'),str(O/'research/factory-bridge')]
from task_app_grader.owned_process import OwnedProcess
from bridge_common import file_pin,new_bytes,new_json,require
from admission import load_qualification

parser=argparse.ArgumentParser()
parser.add_argument('--qualification',type=Path,required=True)
parser.add_argument('--qualification-sha256',required=True)
parser.add_argument('--name',required=True)
parser.add_argument('--output',type=Path)
parser.add_argument('--checkpoint',action='store_true')
parser.add_argument('--authorize-zoey',action='store_true')
args=parser.parse_args()
require(args.authorize_zoey and not sys.flags.optimize,'explicit trusted publication authority required')
require(re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]{0,99}',args.name) is not None,'invalid repository name')
require(not args.checkpoint or args.name=='mote-go-factory-XP','checkpoint target is fixed')
qpin={'path':str(args.qualification),'sha256':'sha256:'+args.qualification_sha256,'byte_len':args.qualification.stat().st_size}
qualified=load_qualification(args.qualification,qpin)
mode='checkpoint' if args.checkpoint else 'new_project'
require((qualified['kind']=='verified_foundation_checkpoint')==args.checkpoint,'qualification/publication scope mismatch')
template=Path(__file__).resolve().parent
source=Path(qualified['source'])
if args.output is None:
    base=template.parents[1]/'.agent-work/delivery-publications';base.mkdir(parents=True,exist_ok=True)
    out=base/(mode+'-'+time.strftime('%Y%m%d-%H%M%S'))
else:
    out=args.output
    require(out.is_absolute() and not out.resolve().is_relative_to(source.resolve()),'publication output must be absolute and outside accepted source')
    require(out.parent.resolve()==out.parent,'publication output parent must not be redirected')
out.mkdir()
new_json(out/'intent.json',{'qualification':qpin,'mode':mode,'target':'zoey-bots/'+args.name,'automatic_retry':False,'authorization':'User selected All 3; scoped backlog publication'})
control=out/'control';control.mkdir()
runtime_names=('admission.py','policy.py','publication_api.py','guards.py','publication_worker.py','check_publication.py')
for name in runtime_names:new_bytes(control/name,(template/name).read_bytes())
new_bytes(control/'qualification.json',args.qualification.read_bytes())
new_bytes(control/'controller-source.py',Path(__file__).read_bytes())
con={'schema_version':1,'mode':mode,'repository_name':args.name,'target':'zoey-bots/'+args.name,'private':True,
     'ref':'refs/heads/main','source_repo':str(source),'source_commit':qualified['source_commit'],
     'qualified_source_tree':qualified['source_tree'],'publication_tree':'pending','files':[],
     'qualification':file_pin(control/'qualification.json'),'whole_app_accepted':qualified['whole_app_accepted'],
     'scope_label':qualified['scope_label']}
allowed={'PATH','PATHEXT','SYSTEMROOT','WINDIR','COMSPEC','HOME','USERPROFILE','APPDATA','LOCALAPPDATA'}
clean={k:v for k,v in os.environ.items() if k.upper() in allowed}
clean.update(TEMP=str(out),TMP=str(out),TMPDIR=str(out),PYTHONDONTWRITEBYTECODE='1',GH_PROMPT_DISABLED='1')
GH='C:/Program Files/GitHub CLI/gh.exe'
bot=dict(clean,GH_CONFIG_DIR='C:/Users/pc/AppData/Local/GhostFactory/github')
def capture(command,env=bot,missing=False):
    owner=OwnedProcess(command,out,env=env)
    try:
        stdout,stderr=owner.process.communicate(timeout=120)
        if owner.process.returncode:
            if missing:
                value=json.loads(stdout)
                if isinstance(value,dict) and str(value.get('status'))=='404':return None
            raise RuntimeError('Read-only publication admission failed; no automatic retry')
        return stdout
    finally:require(owner.stop()['owned_tree_stopped'] is True,'admission child lifetime uncertain')
def get(endpoint,missing=False):
    raw=capture([GH,'api',endpoint,'--method','GET'],missing=missing)
    return json.loads(raw) if raw is not None else None
actor=get('user');require((actor['login'],actor['id'])==('zoey-bots',292583889),'wrong bot actor')
personal=json.loads(capture([GH,'api','user'],clean));require(personal['login']=='danny-dis','unexpected personal default')
new_json(out/'personal-before.json',{'login':personal['login'],'id':personal['id']})
if args.checkpoint:
    meta=get('repos/'+con['target']);require(meta['owner']['id']==292583889 and meta['full_name']==con['target'],'wrong existing target')
    refs=capture(['git','--no-replace-objects','-c','credential.helper=','-c','credential.helper=!"'+GH+'" auth git-credential','ls-remote','https://github.com/'+con['target']+'.git'])
    refs={ref:sha for line in refs.decode().splitlines() for sha,ref in [line.split()] if ref!='HEAD'}
    con.update(private=meta['private'],ref='refs/heads/checkpoint/verified-file-agent-foundation',base_commit=qualified['base_commit'],delta_paths=qualified['delta_paths'])
    require(refs.get('refs/heads/main')==con['base_commit'] and con['ref'] not in refs,'main changed or checkpoint branch exists')
    con['remote_before']={'id':meta['id'],'private':meta['private'],'default_branch':meta['default_branch'],
                          'main_commit':con['base_commit'],'actions':get('repos/'+con['target']+'/actions/permissions'),'refs':refs}
else:require(get('repos/'+con['target'],missing=True) is None,'target already exists; never adopt')
new_json(control/'contract.json',con)
sys.path.insert(0,str(control))
import publication_api as api
from guards import check_payload,staged_diagnostic
calculation=out/'tree-calculation';calculation.mkdir()
api.git(['init','-b','main'],calculation)
api.git(['config','--local','core.autocrlf','false'],calculation)
for item in qualified['files']:
    name=item['path'];raw=api.git(['show',con['source_commit']+':'+name],source)
    require(hashlib.sha256(raw).hexdigest()==item['sha256'],'canonical source changed')
    published={k:item[k] for k in ('path','mode','blob','bytes','sha256')}
    if args.checkpoint and name=='HANDOFF.md':
        raw=(template/'go-foundation-status.md').read_bytes();new_bytes(control/'public-status.md',raw)
        published.update(bytes=len(raw),sha256=hashlib.sha256(raw).hexdigest(),override=file_pin(control/'public-status.md'))
        published['blob']=api.git(['hash-object','--stdin'],calculation,data=raw).decode().strip()
    path=calculation/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(raw)
    con['files'].append(published)
api.git(['add','--',*sorted(i['path'] for i in con['files'])],calculation)
con['publication_tree']=api.git(['write-tree'],calculation).decode().strip()
if args.checkpoint:
    api.git(['fetch','--no-tags',str(source),con['base_commit']],calculation)
con['staged_check']=staged_diagnostic(calculation,con.get('base_commit') if args.checkpoint else None)
if not args.checkpoint:require(con['publication_tree']==qualified['source_tree'],'legacy canonical tree changed')
api.save(control/'contract.json',con)
seed=out/'seed';seed.mkdir();new_bytes(seed/'PUBLICATION-SEED.md',b'Trusted Factory control only; never published.\n')
for command in [('init','-b','main'),('config','user.name','zoey-bots'),('config','user.email','292583889+zoey-bots@users.noreply.github.com'),
                ('config','commit.gpgsign','false'),('config','core.autocrlf','false'),('add','--','PUBLICATION-SEED.md'),('commit','-m','chore: initialize private publication control')]:api.git(list(command),seed)
quote=lambda values:' '.join(shlex.quote(str(v).replace('\\','/')) for v in values)
criteria={'prepare':'The frozen qualified source and exact source-only payload pass independent admission before remote writes.',
          'publish':'The actual Factory worker publishes only the approved project ref and independently verified source tree.'}
for stage,criterion in criteria.items():
    text='# Spec: Trusted publication '+stage+'\n\n## Goal\n'+criterion+'\n\n## Acceptance Criteria\n- [ ] '+criterion+'\n\n## Context\nPUBLICATION_STAGE='+stage+'\nUse only the frozen mechanical worker. No model, replay, force, unrelated changes or credential output.\n'
    new_bytes(control/(stage+'.md'),text.encode())
    command=quote([sys.executable,'-B',control/'check_publication.py',stage])
    new_json(control/(stage+'.md.checks.json'),{'schema_version':1,'policy_id':'qualified-source-zoey-v2','checks':[{'criterion_id':'criterion-1','criterion_text':criterion,'evaluator_id':'independent-publication','command':command}]})
plan={'schema_version':1,'repair':{'max_repairs':0},'nodes':[{'id':stage,'depends_on':[] if stage=='prepare' else ['prepare'],'spec':stage+'.md',
      'test_command':quote([sys.executable,'-B',control/'check_publication.py',stage]),'owns':['publication/'] if stage=='prepare' else ['receipts/']} for stage in criteria],
      'final_command':quote([sys.executable,'-B',control/'check_publication.py','final'])}
new_json(control/'plan.json',plan)
binary=O/'.agent-work/autonomy-quality/c05b-native-build-v1/ghost-cli.exe'
digest=hashlib.file_digest(binary.open('rb'),'sha256').hexdigest()
require(digest=='ac10b49062a3b0ea1f243f8519874382b81f8859b958f6d6c7dc36fa8a3ee480','qualified Factory binary changed')
new_json(out/'frozen-inputs.json',{'files':{p.relative_to(out).as_posix():hashlib.sha256(p.read_bytes()).hexdigest() for p in control.iterdir() if p.is_file()},'factory_path':str(binary),'factory_sha256':digest})
command=[str(binary),'workflow','run','--plan',str(control/'plan.json'),'--repo',str(seed),'--state-dir',str(out/'factory-state'),
         '--worker-program',sys.executable,'--worker-arg=-B','--worker-arg='+str(control/'publication_worker.py'),'--allow-trusted-local','--max-workers','1','--worker-timeout-secs','600']
new_json(out/'dispatch.json',{'command':command,'target':con['target'],'ref':con['ref'],'qualified_source':qualified['source_commit'],'publication_tree':con['publication_tree']})
print(json.dumps({'stage':'actual Factory publication launched','output':str(out),'target':con['target'],'ref':con['ref']}),flush=True)
report={'passed':False,'unknown_effect':True,'output':str(out)}
with (out/'stdout.bin').open('xb') as stdout,(out/'stderr.bin').open('xb') as stderr:
    owner=OwnedProcess(command,out,stdout=stdout,stderr=stderr,env=clean)
    try:report['exit_code']=owner.process.wait(timeout=1800)
    finally:report['cleanup']=owner.stop();new_json(out/'process-result.json',report)
require(report['exit_code']==0 and report['cleanup']['owned_tree_stopped'] is True,'publication incomplete; reconcile effects without retry')
state=json.loads((out/'factory-state/state.json').read_bytes());require(state['accepted'] is True,'native publication not accepted')
remote=json.loads((out/'remote-verified-final.json').read_bytes());require(remote['passed'] is True and remote['tree']==con['publication_tree'],'remote readback missing')
load_qualification(args.qualification,qpin)
after=json.loads(capture([GH,'api','user'],clean));require((after['login'],after['id'])==(personal['login'],personal['id']),'personal default changed')
report.update(passed=True,unknown_effect=False,repository_url='https://github.com/'+con['target'],ref=con['ref'],commit=remote['commit'],
              publication_tree=con['publication_tree'],whole_app_accepted=con['whole_app_accepted'],scope_label=con['scope_label'],
              source_preserved=True,personal_default_preserved=True,remote_readback=file_pin(out/'remote-verified-final.json'))
new_json(out/'result.json',report)
print(json.dumps(report),flush=True)
