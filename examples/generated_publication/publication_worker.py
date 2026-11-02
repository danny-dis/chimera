"""Trusted mechanical worker; credentials never enter a coding worker."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import sys
from publication_api import C,ROOT,CON,TARGET,URL,OWNER,BOT_ID,DESCRIPTION,now,save,git,api,identity,git_identity,auth_args,metadata_check,remote_refs
from guards import check_payload,scan,assert_commit,check_staged

request=json.loads(sys.stdin.buffer.read().decode('utf-8','strict'))
workspace=Path(request['workspace']).resolve()
assert workspace.is_relative_to(ROOT) and workspace.name.startswith('ghost-run-')
stage='prepare' if 'PUBLICATION_STAGE=prepare' in request['prompt'] else 'publish' if 'PUBLICATION_STAGE=publish' in request['prompt'] else None
assert stage and not sys.flags.optimize
terminal={'stage':stage,'pid':os.getpid(),'status':'running','started_at':now(),'effects':[],
          'boundary':'trusted-local mechanical execution; not hostile-code isolation or per-node credential brokering'}
terminal_path=ROOT/('worker-'+stage+'-terminal.json')
save(terminal_path,terminal)
def emit(kind,**values):print(json.dumps({'type':kind,**values}),flush=True)
def stable_existing():
    meta=metadata_check(api('repos/'+TARGET))
    assert api('repos/'+TARGET+'/git/ref/heads/main')['object']['sha']==CON['base_commit'],'Published main changed'
    assert api('repos/'+TARGET+'/actions/permissions')==CON['remote_before']['actions'],'Existing settings changed'
    return meta
try:
    emit('started',worker_id='trusted-generated-publication-'+stage,model=None)
    payload=workspace/'publication'
    if stage=='prepare':
        assert not payload.exists(),'No prepare replay'
        payload.mkdir()
        overridden=set()
        for item in CON['files']:
            if item.get('override'):
                assert CON['mode']=='checkpoint' and item['path']=='HANDOFF.md','Only the approved public status note may replace metadata'
                data=Path(item['override']['path']).read_bytes()
                assert hashlib.sha256(data).hexdigest()==item['override']['sha256'].removeprefix('sha256:')
                overridden.add(item['path'])
            else:data=git(['-C',CON['source_repo'],'show',CON['source_commit']+':'+item['path']],workspace)
            assert hashlib.sha256(data).hexdigest()==item['sha256']
            path=payload/item['path'];assert path.resolve().is_relative_to(payload)
            path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
        assert overridden==({'HANDOFF.md'} if CON['mode']=='checkpoint' else set()),'Private checkpoint handoff must not be published'
        check_payload(payload);scan(payload,'prepared-payload')
    else:
        check_payload(payload)
        admission=json.loads((ROOT/'prepare-admission.json').read_bytes())
        assert admission['passed'] is True and admission['files']==CON['files'] and admission['publication_tree']==CON['publication_tree']
        actor=identity();export=ROOT/'export';assert not export.exists(),'No publication replay'
        if CON['mode']=='checkpoint':
            stable_existing();assert remote_refs()==CON['remote_before']['refs'],'Remote refs changed before publication'
            git([*auth_args(),'-c','core.autocrlf=false','clone','--single-branch','--branch','main',URL,str(export)],ROOT)
            assert git(['rev-parse','HEAD'],export).decode().strip()==CON['base_commit']
            shutil.copytree(payload,export,dirs_exist_ok=True)
        else:
            shutil.copytree(payload,export);git(['init','-b','main','--object-format=sha1'],export)
        for key,value in [('user.name',OWNER),('user.email',str(BOT_ID)+'+'+OWNER+'@users.noreply.github.com'),('core.autocrlf','false'),('commit.gpgsign','false')]:git(['config','--local',key,value],export)
        selected=git_identity(export);terminal.update(api_actor=actor,git_selected_actor=selected);save(terminal_path,terminal)
        check_payload(export);scan(export,'before-commit')
        names=sorted(i['path'] for i in CON['files']);git(['add','--',*names],export)
        assert sorted(filter(None,git(['ls-files','-z'],export).decode().split('\0')))==names
        check_staged(export)
        for item in CON['files']:assert hashlib.sha256(git(['show',':'+item['path']],export)).hexdigest()==item['sha256']
        assert git(['write-tree'],export).decode().strip()==CON['publication_tree']
        git(['commit','-m','checkpoint: publish verified unfinished Go foundation' if CON['mode']=='checkpoint' else 'feat: publish accepted legacy Factory demo'],export)
        commit=git(['rev-parse','HEAD'],export).decode().strip();assert_commit(export);scan(export,'committed-source',committed=True)
        identity();git_identity(export)
        with (ROOT/'external-intent.json').open('x',encoding='utf-8') as stream:json.dump({'target':TARGET,'ref':CON['ref'],'mode':CON['mode'],'commit':commit,'tree':CON['publication_tree'],'actor':actor,'git_actor':selected,'replay':False,'force':False},stream,indent=2)
        with (ROOT/'external-phase-exclusive.fence').open('x',encoding='utf-8') as stream:json.dump({'pid':os.getpid(),'at':now()},stream)
        if CON['mode']=='new_project':
            assert api('repos/'+TARGET,missing=True) is None,'Existing target is never adopted'
            meta=metadata_check(api('user/repos','POST',{'name':CON['repository_name'],'private':True,'auto_init':False,'description':DESCRIPTION}))
            terminal['effects'].append({'create_repository':meta['id']});save(terminal_path,terminal)
            api('repos/'+TARGET+'/actions/permissions','PUT',{'enabled':False})
            assert api('repos/'+TARGET+'/actions/permissions')['enabled'] is False
            git(['remote','add','origin',URL],export)
            assert not git([*auth_args(),'ls-remote','origin'],export).strip(),'New repository not empty'
        else:
            meta=stable_existing();assert remote_refs()==CON['remote_before']['refs']
            assert api('repos/'+TARGET+'/git/ref/'+CON['ref'].removeprefix('refs/'),missing=True) is None,'Checkpoint branch already exists'
            created=api('repos/'+TARGET+'/git/refs','POST',{'ref':CON['ref'],'sha':CON['base_commit']})
            assert created['ref']==CON['ref'] and created['object']['sha']==CON['base_commit']
            terminal['effects'].append({'atomic_create_checkpoint_ref':CON['ref']});save(terminal_path,terminal)
        assert git(['remote','get-url','origin'],export).decode().strip()==URL,'Unexpected Git transport target'
        git([*auth_args(),'-c','http.version=HTTP/1.1','-c','pack.threads=1','push','origin','HEAD:'+CON['ref']],export)
        assert api('repos/'+TARGET+'/git/ref/'+CON['ref'].removeprefix('refs/'))['object']['sha']==commit
        assert_commit(export)
        receipt={'factory_worker':True,'worker_pid':os.getpid(),'target':TARGET,'ref':CON['ref'],'repository_id':meta['id'],
                 'published_commit':commit,'publication_tree':CON['publication_tree'],'qualified_source_commit':CON['source_commit'],
                 'mode':CON['mode'],'whole_app_accepted':CON['whole_app_accepted'],'scope_label':CON['scope_label'],
                 'api_actor':actor,'git_selected_actor':selected,'files':CON['files'],'force':False,'automatic_retry':False}
        (workspace/'receipts').mkdir(exist_ok=True);save(workspace/'receipts/publication.json',receipt);save(ROOT/'publication-receipt.json',receipt)
        terminal['effects'].append({'verified_push':commit})
    terminal['status']='completed';emit('final',message='Authorized '+stage+' complete; independent criteria decide acceptance')
except Exception as error:
    terminal.update(status='failed',error=type(error).__name__+': '+str(error));emit('error',message=terminal['error'],recoverable=False)
    raise
finally:
    terminal['finished_at']=now();save(terminal_path,terminal)
