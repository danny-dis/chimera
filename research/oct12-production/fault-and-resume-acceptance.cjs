const fs=require('node:fs/promises'),os=require('node:os'),path=require('node:path'),http=require('node:http'),{spawn}=require('node:child_process');
const root=path.resolve(__dirname,'../..'),cli=path.join(root,'packages/chimera-cli/dist/index.js');
(async()=>{
 let requests=0;
 const server=http.createServer((_q,r)=>{requests++;r.writeHead(503,{'content-type':'application/json','retry-after':'0'});r.end(JSON.stringify({error:{message:'CONTROLLED_BACKEND_UNAVAILABLE'}}))});
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 const workspace=await fs.mkdtemp(path.join(os.tmpdir(),'chimera-negative-'));
 const env={...process.env,CHIMERA_FAULT_KEY:'controlled-test-key',CHIMERA_EXECUTE_TIMEOUT_MS:'20000'};
 env.PATH=path.dirname(process.execPath)+path.delimiter+(env.PATH??env.Path??'');env.Path=env.PATH;
 const results=[];
 const run=async args=>new Promise(resolve=>{
  const c=spawn(process.execPath,[cli,...args],{cwd:workspace,env,stdio:['ignore','pipe','pipe'],windowsHide:true});let stdout='',stderr='',timedOut=false;
  c.stdout.on('data',b=>stdout+=b);c.stderr.on('data',b=>stderr+=b);
  const timer=setTimeout(()=>{timedOut=true;c.kill('SIGKILL')},60000);
  c.once('close',code=>{clearTimeout(timer);resolve({code,stdout,stderr,timedOut})});c.once('error',e=>{clearTimeout(timer);resolve({code:null,error:e.code,timedOut})});
 });
 try{
  await fs.mkdir(path.join(workspace,'.chimera/sessions'),{recursive:true});
  const port=server.address().port;
  const providers=['writer','reviewer','challenger'].map(role=>`  - name: fault-${role}\n    role: ${role}\n    provider: openai-compatible\n    model: controlled-model\n    base_url: http://127.0.0.1:${port}\n    api_key: \${CHIMERA_FAULT_KEY}\n    timeout_ms: 2000`).join('\n');
  await fs.writeFile(path.join(workspace,'.chimera/config.yaml'),'providers:\n'+providers+'\ndefaults:\n  preset: solo\n');
  const failed=await run(['--no-learn','--yolo','code','Create impossible.js exporting add(a,b).','--json','--verify','node verify.cjs']);
  let parsed;try{parsed=JSON.parse(failed.stdout)}catch{}
  results.push({name:'controlled-backend-503',exitCode:failed.code,timedOut:failed.timedOut,requests,status:parsed?.status,cleanJson:!!parsed,passed:failed.code!==0&&!failed.timedOut&&requests>0&&!!parsed&&parsed.status!=='done'});
  const before=requests;
  const base={schemaVersion:1,sessionId:'budget-fixture',createdAt:new Date().toISOString(),task:'Answer this question',mode:'ask',messages:[],events:[],toolCallHistory:[],costSpend:{writer:10},taskBudget:{task:'Answer this question',mode:'ask',costCap:10,spendBaseline:0,providerSpend:10,deadlineMs:Date.now()+60000},metadata:{status:'active',turnCount:1,totalCost:10}};
  await fs.writeFile(path.join(workspace,'.chimera/sessions/budget-fixture.json'),JSON.stringify(base));
  const active=await run(['--no-learn','resume','budget-fixture']);
  results.push({name:'active-budget-resume',exitCode:active.code,timedOut:active.timedOut,additionalRequests:requests-before,passed:active.code!==0&&!active.timedOut&&requests===before&&/Budget exceeded|Budget exhausted/i.test(active.stdout+active.stderr)});
  base.sessionId='completed-fixture';base.metadata.status='completed';
  await fs.writeFile(path.join(workspace,'.chimera/sessions/completed-fixture.json'),JSON.stringify(base));
  const complete=await run(['--no-learn','resume','completed-fixture']);
  results.push({name:'completed-no-replay',exitCode:complete.code,timedOut:complete.timedOut,additionalRequests:requests-before,passed:complete.code===0&&!complete.timedOut&&requests===before&&/no actions replayed/.test(complete.stdout)});
  console.log(JSON.stringify({driver:'built-public-cli-controlled-faults',runtime:process.version,results,passed:results.every(r=>r.passed)}));
  if(results.some(r=>!r.passed)){
   console.error('CONTROL_FAILURE_DETAIL',JSON.stringify({fault:failed.stderr.slice(-1200),active:active.stdout.slice(-1200)+active.stderr.slice(-1200),complete:complete.stdout.slice(-1200)+complete.stderr.slice(-1200)}));process.exitCode=1;
  }
 }finally{server.close();await fs.rm(workspace,{recursive:true,force:true,maxRetries:5});}
})().catch(e=>{console.error(e.code??e.name);process.exitCode=1});
