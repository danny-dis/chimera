"""Fixed Zoey authority for a new private project or the approved Go checkpoint."""
import re

OWNER='zoey-bots'
BOT_ID=292583889
DESCRIPTION='Factory-generated accepted project-only export.'
CHECKPOINT_REF='refs/heads/checkpoint/verified-file-agent-foundation'

def validate(con):
    assert isinstance(con,dict)
    name=con.get('repository_name')
    assert type(name) is str and re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]{0,99}',name)
    assert con.get('target')==OWNER+'/'+name and type(con.get('private')) is bool
    if con.get('mode')=='new_project':
        assert con['private'] is True and con.get('ref')=='refs/heads/main'
    else:
        assert con.get('mode')=='checkpoint' and name=='mote-go-factory-XP' and con.get('ref')==CHECKPOINT_REF
        assert type(con.get('base_commit')) is str and re.fullmatch('[a-f0-9]{40}',con['base_commit'])
        before=con.get('remote_before')
        assert isinstance(before,dict) and type(before.get('id')) is int and before['id']>0
        assert type(before.get('private')) is bool and before['private']==con['private']
        assert before.get('default_branch')=='main' and before.get('main_commit')==con['base_commit']
    return con

def authorize(con,path,method='GET',data=None):
    validate(con)
    assert type(path) is str and not any(p=='..' for p in path.split('/')) and not any(c in path for c in '\r\n\0')
    target='repos/'+con['target']
    if method=='GET':
        assert data is None and (path=='user' or path==target or path.startswith(target+'/'))
    elif method=='POST' and con['mode']=='new_project':
        assert path=='user/repos' and isinstance(data,dict) and type(data.get('private')) is bool and type(data.get('auto_init')) is bool
        assert data=={'name':con['repository_name'],'private':True,'auto_init':False,'description':DESCRIPTION}
    elif method=='POST' and con['mode']=='checkpoint':
        assert path==target+'/git/refs' and data=={'ref':con['ref'],'sha':con['base_commit']}
    elif method=='PUT' and con['mode']=='new_project':
        assert path==target+'/actions/permissions' and isinstance(data,dict) and type(data.get('enabled')) is bool and data=={'enabled':False}
    else:
        raise ValueError('Unapproved publication operation')

def metadata(con,meta):
    validate(con)
    assert meta['full_name']==con['target'] and meta['owner']['id']==BOT_ID and meta['fork'] is False
    assert type(meta['private']) is bool and meta['private']==con['private']
    if con['mode']=='checkpoint':
        assert meta['id']==con['remote_before']['id'] and meta['default_branch']==con['remote_before']['default_branch']
    return meta
