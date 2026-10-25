"""Freeze real dependency-ready Factory actions -> loop -> CLI delivery."""
from pathlib import Path
import hashlib
import json
import re
import shutil
import subprocess
import uuid
from prepare import ROOT, OLD, CLI, PY
from fixture_tests import fixture_contract


def dump(path, value):
    path.write_text(json.dumps(value, indent=2), encoding='utf-8')


def parser_fixture():
    source=(ROOT/'actions_qa.go.txt').read_text()
    starts=list(re.finditer(r'(?m)^func\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(',source))
    blocks={match.group(1):source[match.start():starts[i+1].start() if i+1<len(starts) else len(source)]
            for i,match in enumerate(starts)}
    names=['actionsQAJSON','actionsQAClone','TestActionsQAParseExactShapes',
           'TestActionsQAParseFieldPresenceTypesAndKeys','TestActionsQAParseFramingUTF8AndSize']
    text='package agent\n\nimport ("encoding/json";"fmt";"strings";"testing")\n\n'+''.join(blocks[name] for name in names)
    assert 'FileTools' not in text
    path=ROOT/'actions_parser_qa.go.txt'
    path.write_text(text)
    parsed=subprocess.run(['C:/Program Files/Go/bin/gofmt.exe',str(path)],capture_output=True,timeout=20)
    assert parsed.returncode==0,parsed.stderr


def main():
    assert not (ROOT/'active-generation.json').exists()
    state=json.loads((ROOT/'product08/factory-state/state.json').read_text())
    assert state['accepted'] is True
    assert json.loads((ROOT/'product08/supervisor.json').read_text())['close_ack'] is True
    parser_fixture()
    gen=ROOT/'product10'
    control=gen/'control'
    control.mkdir(parents=True)
    seed=gen/'seed'
    subprocess.run(['git','clone','--no-hardlinks','--local',state['current_repo'],str(seed)],check=True)
    assert not subprocess.check_output(['git','-C',str(seed),'status','--porcelain'])
    base={p.relative_to(seed).as_posix():hashlib.sha256(p.read_bytes()).hexdigest()
          for p in seed.rglob('*') if p.is_file() and '.git' not in p.parts}
    steps=[('parser','internal/agent/actions.go'),('files','internal/agent/files.go'),
           ('run','internal/agent/run.go'),('cli','cmd/mote-worker/main.go')]
    all_files=[x[1] for x in steps]
    common=[('manifest_qa.go.txt','independent_manifest_test.go.txt'),
            ('independent_json_test.go.txt','independent_json_test.go.txt'),
            ('manifest_contract_extra.go.txt','independent_extra_test.go.txt'),
            ('provider_qa.go.txt','independent_provider_test.go.txt')]
    # Single immutable gate template; later combined trees may contain approved future files.
    original=(OLD/'product04/control/check_product.py').read_text()
    gate=original.replace("OWNED = json.loads((CONTROL / 'owned-files.json').read_text())",
        "OWNED = json.loads((CONTROL / 'owned-files.json').read_text())\nOPTIONAL = json.loads((CONTROL / 'optional-files.json').read_text())")
    old="assert paths == set(BASE) | set(OWNED), ('Unexpected/missing files', sorted(paths ^ (set(BASE) | set(OWNED))))"
    new="assert (set(BASE) | set(OWNED)) <= paths and paths <= (set(BASE) | set(OWNED) | set(OPTIONAL)), ('Unexpected/missing files', sorted(((set(BASE) | set(OWNED)) - paths) | (paths - (set(BASE) | set(OWNED) | set(OPTIONAL)))))"
    assert old in gate
    gate=gate.replace(old,new)
    operator=control/'operator'
    operator.mkdir()
    for name in ['factory_mote_worker.py','mote_runtime.py','broker.py','credential.py','workflow_worker.py','worker_budget.py']:
        shutil.copyfile(ROOT/name,operator/name)
    scopes, nodes={},[]
    fixture_pairs=list(common)
    for i,(name,owned) in enumerate(steps):
        node=control/'nodes'/name
        node.mkdir(parents=True)
        if name=='parser': fixture_pairs=list(common)+[('actions_parser_qa.go.txt','independent_actions_parser_test.go.txt')]
        if name=='files': fixture_pairs=list(common)+[('actions_qa.go.txt','independent_actions_test.go.txt')]
        if name=='run': fixture_pairs.append(('run_qa.go.txt','independent_run_test.go.txt'))
        for src,dest in fixture_pairs:
            shutil.copyfile(ROOT/src,node/dest)
        expected,selector=fixture_contract(sorted(node.glob('independent_*.go.txt')))
        assert expected and ('TestActionsQAParseExactShapes' in expected)
        if i>=2: assert 'TestIndependentRunLoopbackReadWriteComplete' in expected
        dump(node/'baseline.json',base)
        dump(node/'owned-files.json',all_files[:i+1])
        dump(node/'optional-files.json',all_files[i+1:])
        (node/'gate_support.py').write_text(gate)
        shutil.copyfile(ROOT/'check_slice.py',node/'check_slice.py')
        shutil.copyfile(ROOT/'fixture_tests.py',node/'fixture_tests.py')
        if name=='cli':
            app=gate
            app=app.replace("key = hashlib.sha256(json.dumps(before, sort_keys=True).encode()).hexdigest()",
                "verifier = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in [Path(__file__), CONTROL / 'gate_support.py']}\n    key = hashlib.sha256(json.dumps({'source': before, 'verifier': verifier}, sort_keys=True).encode()).hexdigest()")
            (node/'full_app.py').write_text(app)
            wrapper="import runpy\nfrom pathlib import Path\nc=Path(__file__).resolve().parent\nrunpy.run_path(str(c/'check_slice.py'),run_name='__main__')\nrunpy.run_path(str(c/'full_app.py'),run_name='__main__')\n"
        else:
            wrapper="import runpy\nfrom pathlib import Path\nrunpy.run_path(str(Path(__file__).resolve().with_name('check_slice.py')),run_name='__main__')\n"
        (node/'check_product.py').write_text(wrapper)
        marker='WORK_ITEM='+name+':'+uuid.uuid4().hex[:12]
        scopes[marker]=owned
        text=(ROOT/(name+'-spec.md')).read_text()
        assert '\n## Context\n' in text
        text=text.replace('\n## Context\n','\n## Context\n'+marker+'\n',1)
        (control/(name+'.md')).write_text(text)
        command='"'+PY+'" -B "'+str(node/'check_product.py').replace('\\','/')+'"'
        criteria=[line[6:] for line in text.splitlines() if line.startswith('- [ ] ')]
        checks={'schema_version':1,'policy_id':'mote-executable-'+name+'-v1','checks':[
            {'criterion_id':'criterion-'+str(j+1),'criterion_text':criterion,'evaluator_id':'cumulative-independent-'+name,'command':command}
            for j,criterion in enumerate(criteria)]}
        dump(control/(name+'.md.checks.json'),checks)
        nodes.append({'id':name,'depends_on':[] if i==0 else [steps[i-1][0]],'spec':name+'.md','test_command':command,'owns':[owned]})
    dump(control/'scopes.json',scopes)
    dump(control/'plan.json',{'schema_version':1,'repair':{'max_repairs':1},'nodes':nodes,'final_command':nodes[-1]['test_command']})
    argv=[str(CLI),'workflow','run','--plan',str(control/'plan.json'),'--repo',str(seed),
        '--state-dir',str(gen/'factory-state'),'--worker-program',PY,
        '--worker-arg='+str(operator/'workflow_worker.py'),'--worker-arg=--scopes','--worker-arg='+str(control/'scopes.json'),
        '--worker-arg=--evidence-root','--worker-arg='+str(gen/'worker-logs'),
        '--allow-trusted-local','--max-workers','1','--worker-timeout-secs','900','--timeout-secs','240']
    dump(control/'dispatch-command.json',argv)
    pins={str(p.relative_to(control)):hashlib.sha256(p.read_bytes()).hexdigest() for p in control.rglob('*') if p.is_file()}
    dump(control/'frozen-inputs.json',pins)
    print('Prepared actual four-node Factory workflow',gen,'with complete cumulative fixture selectors',flush=True)


if __name__=='__main__':
    main()
