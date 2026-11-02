"""Independent publication criteria; reads exact remote refs, tree and clone bytes."""
from pathlib import Path
import hashlib
import json
import sys
from admission import load_qualification
from publication_api import ROOT,C,CON,TARGET,URL,api,identity,git,save,auth_args,metadata_check,remote_refs
from guards import check_payload,scan,assert_commit

mode=sys.argv[1]
assert mode in {'prepare','publish','final'} and not sys.flags.optimize
pins=json.loads((ROOT/'frozen-inputs.json').read_bytes())
for name,digest in pins['files'].items():assert hashlib.sha256((ROOT/name).read_bytes()).hexdigest()==digest,'Frozen control drift'
assert hashlib.sha256(Path(pins['factory_path']).read_bytes()).hexdigest()==pins['factory_sha256']
qualified=load_qualification(Path(CON['qualification']['path']),CON['qualification'])
assert qualified['source_commit']==CON['source_commit'] and qualified['source_tree']==CON['qualified_source_tree']
assert qualified['whole_app_accepted'] is CON['whole_app_accepted'] and qualified['scope_label']==CON['scope_label']
workspace=Path.cwd();check_payload(workspace/'publication')
if mode=='prepare':
    scan(workspace/'publication','independent-preflight')
    admission={'passed':True,'files':CON['files'],'publication_tree':CON['publication_tree'],
               'qualification':CON['qualification'],'whole_app_accepted':CON['whole_app_accepted'],'scope_label':CON['scope_label']}
    if (ROOT/'prepare-admission.json').exists():assert json.loads((ROOT/'prepare-admission.json').read_bytes())==admission
    else:save(ROOT/'prepare-admission.json',admission)
    print(json.dumps({'passed':True,'stage':mode,'qualified_scope':qualified['kind']}))
else:
    receipt=json.loads((workspace/'receipts/publication.json').read_bytes())
    assert receipt==json.loads((ROOT/'publication-receipt.json').read_bytes())
    assert receipt['factory_worker'] is True and receipt['files']==CON['files'] and receipt['target']==TARGET and receipt['ref']==CON['ref']
    actor=identity();meta=metadata_check(api('repos/'+TARGET),receipt['repository_id'])
    permissions=api('repos/'+TARGET+'/actions/permissions')
    if CON['mode']=='new_project':
        assert permissions['enabled'] is False and meta['default_branch']=='main'
    else:
        assert permissions==CON['remote_before']['actions']
        assert api('repos/'+TARGET+'/git/ref/heads/main')['object']['sha']==CON['base_commit']
    commit=receipt['published_commit']
    assert api('repos/'+TARGET+'/git/ref/'+CON['ref'].removeprefix('refs/'))['object']['sha']==commit
    detail=api('repos/'+TARGET+'/git/commits/'+commit)
    assert detail['tree']['sha']==CON['publication_tree']
    assert [p['sha'] for p in detail['parents']]==([] if CON['mode']=='new_project' else [CON['base_commit']])
    tree=api('repos/'+TARGET+'/git/trees/'+CON['publication_tree']+'?recursive=1')
    assert tree['truncated'] is False
    blobs={i['path']:(i['mode'],i['sha']) for i in tree['tree'] if i['type']=='blob'}
    assert not any(i['type']=='commit' for i in tree['tree'])
    assert blobs=={i['path']:(i['mode'],i['blob']) for i in CON['files']}
    expected_refs={} if CON['mode']=='new_project' else dict(CON['remote_before']['refs'])
    expected_refs[CON['ref']]=commit
    assert remote_refs()==expected_refs,'Unrelated remote refs changed'
    clone=ROOT/('independent-clone-'+mode)
    if not clone.exists():git([*auth_args(),'-c','core.autocrlf=false','clone','--single-branch','--branch',CON['ref'].removeprefix('refs/heads/'),URL,str(clone)],ROOT)
    assert git(['rev-parse','HEAD'],clone).decode().strip()==commit
    assert_commit(clone)
    files=[]
    for item in CON['files']:
        raw=(clone/item['path']).read_bytes();assert hashlib.sha256(raw).hexdigest()==item['sha256']
        files.append({'path':item['path'],'sha256':item['sha256'],'blob':item['blob']})
    result={'passed':True,'stage':mode,'target':TARGET,'ref':CON['ref'],'commit':commit,'tree':CON['publication_tree'],
            'repository_id':meta['id'],'private':meta['private'],'api_actor':actor,'file_count':len(files),'files':files,
            'clean_clone':str(clone),'whole_app_accepted':CON['whole_app_accepted'],'scope_label':CON['scope_label'],
            'main_and_settings_preserved':CON['mode']=='checkpoint','remote_refs':expected_refs}
    save(ROOT/('remote-verified-'+mode+'.json'),result)
    print(json.dumps({k:v for k,v in result.items() if k not in {'files','remote_refs'}}))
