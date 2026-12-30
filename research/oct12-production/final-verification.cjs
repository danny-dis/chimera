const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const { spawn } = require('node:child_process');
const root = path.resolve(__dirname, '../..');
const out = path.join(root,'research/oct12-production/final');
fs.mkdirSync(out,{recursive:true});
const cli = path.join(root,'packages/chimera-cli/dist/index.js');
const turbo = path.join(root,'node_modules/turbo/bin/turbo');
const node = process.execPath;
const env = { ...process.env, PATH: path.dirname(node)+path.delimiter+(process.env.PATH??process.env.Path??'') };
env.Path = env.PATH;
const git = args => require('node:child_process').execFileSync('git',args,{cwd:root,encoding:'utf8'}).trim();
const sources = git(['diff','--name-only']).split(/\r?\n/).filter(x=>x && !['AGENTS.md','CLAUDE.md'].includes(x));
for (const p of git(['ls-files','--others','--exclude-standard','packages']).split(/\r?\n/)) if(p && /\.(ts|cjs)$/.test(p) && !p.includes('.hermes-tmp') && !p.includes('/evidence/') && !['windows-job-host.cjs','windows-job-native.cjs'].some(name=>p.endsWith(name))) sources.push(p);
const digest = () => crypto.createHash('sha256').update([...new Set(sources)].sort().map(p=>p+'\0'+fs.readFileSync(path.join(root,p))).join('\0')).digest('hex');
const steps = [
 ['workspace-build-static',[turbo,'run','build','typecheck','lint','--force','--concurrency=1','--continue']],
 ['workspace-tests',[turbo,'run','test','--force','--concurrency=1','--continue','--','--pool=forks','--maxWorkers=1','--minWorkers=1']],
 ['clean-consumer',[path.join(root,'scripts/package-smoke.mjs')]],
 ['offline-json',[path.join(root,'research/oct12/json-offline-acceptance.cjs')]],
 ...['code','debug','parallel','goal','workflow'].map(mode=>['live-'+mode,[path.join(root,'research/oct12-production/live-boundaries.cjs'),mode]]),
];
(async()=>{
 const revision=git(['rev-parse','HEAD']),before=digest();
 const receipts={started:new Date().toISOString(),runtime:process.version,revision,sourceDigest:before,results:[]};
 for(const [name,args] of steps){
   const log=path.join(out,name+'.log'),stream=fs.createWriteStream(log);
   const started=Date.now();
   const result=await new Promise(resolve=>{
     const child=spawn(node,args,{cwd:root,env,stdio:['ignore','pipe','pipe'],windowsHide:true});
     child.stdout.pipe(stream,{end:false});child.stderr.pipe(stream,{end:false});
     let error;child.once('error',e=>{error=e.code??e.name});
     child.once('close',(code,signal)=>stream.end(()=>resolve({code,signal,error})));
   });
   receipts.results.push({name,command:[node,...args],...result,elapsedMs:Date.now()-started,log});
   fs.writeFileSync(path.join(out,'receipts.json'),JSON.stringify(receipts,null,2));
   console.log(JSON.stringify({name,...result,elapsedMs:Date.now()-started}));
   if(result.code!==0 && ['workspace-build-static','workspace-tests'].includes(name)) break;
 }
 receipts.completed=new Date().toISOString();receipts.finalSourceDigest=digest();receipts.unchanged=receipts.sourceDigest===receipts.finalSourceDigest;
 receipts.complete=receipts.results.length===steps.length;
 receipts.passed=receipts.complete&&receipts.unchanged&&receipts.results.every(r=>r.code===0&&!r.error&&!r.signal);
 fs.writeFileSync(path.join(out,'receipts.json'),JSON.stringify(receipts,null,2));
 process.exitCode=receipts.passed?0:1;
})().catch(error=>{console.error(error.code??error.name);process.exitCode=1});
