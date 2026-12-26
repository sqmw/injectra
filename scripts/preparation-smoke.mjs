// Owned Electron directory/ASAR/ESM acceptance; all payloads and output stay in external cache.
import assert from 'node:assert/strict';
import {execFileSync,spawn,spawnSync} from 'node:child_process';
import {mkdir,readFile,writeFile,unlink,access} from 'node:fs/promises';
import {resolve} from 'node:path';
import {createHash} from 'node:crypto';
import {binary,root} from './test-env.mjs';
const fixtures=JSON.parse(process.env.INJECTRA_FIXTURES_FILE?await readFile(process.env.INJECTRA_FIXTURES_FILE,'utf8'):execFileSync(process.execPath,[resolve(root,'scripts/preparation-fixtures.mjs')],{encoding:'utf8'}));
const sha=async p=>createHash('sha256').update(await readFile(p)).digest('hex');
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
for(const layout of ['directory','asar','nested_asar','esm','esm_asar']) {
 const isEsm=layout==='esm'||layout==='esm_asar';
 const original=fixtures[layout];
 const originalEntry=(layout==='asar'||layout==='esm_asar')
  ?resolve(original,'Contents/Resources/app.asar')
  :resolve(original,layout==='nested_asar'?'Contents/Resources/app/nested.asar':isEsm?'Contents/Resources/app/main.mjs':'Contents/Resources/app/main.cjs');
 const before=await sha(originalEntry);
 const artifact=JSON.parse(execFileSync(binary,['prepare','--app',original,'--output',resolve(fixtures.run,'cli-artifacts'),'--data-mode','isolated'],{encoding:'utf8'}));
 assert.equal(await sha(originalEntry),before);
 if(isEsm)assert.equal(artifact.entry_strategy,'esm-delegate');
 const prepared=resolve(artifact.app,(layout==='asar'||layout==='esm_asar')?'Contents/Resources/app.asar':layout==='nested_asar'?'Contents/Resources/app/nested.asar':isEsm?'Contents/Resources/app/main.mjs':'Contents/Resources/app/main.cjs');
 const preparedHash=await sha(prepared);
 if(layout==='nested_asar'||layout==='esm')assert.equal(preparedHash,before,'delegated original entry must remain byte-for-byte unchanged');
 await assert.rejects(access(resolve(artifact.artifact_file,'../preflight-home/profile/entry.json')));
 const source=resolve(fixtures.run,'increments-'+layout);await mkdir(source,{recursive:true});
 const manifest=resolve(source,'manifest.json');
 await writeFile(manifest,JSON.stringify({version:1,id:'injectra.test.dev',js:'page.js',css:'page.css',html:'page.html'}));
 await writeFile(resolve(source,'page.css'),'[data-proof] { color: rgb(1, 2, 3); }');
 await writeFile(resolve(source,'page.html'),'<span data-proof>first</span>');
 const expectedSuffix=isEsm?'/main.mjs':'/main.cjs';
 const expectedRel=isEsm?'relative-esm-module':'relative-module';
 const js=stage=>`if (!globalThis.fixture?.is_main || !globalThis.fixture?.process_main || !globalThis.fixture?.filename?.endsWith(${JSON.stringify(expectedSuffix)}) || globalThis.fixture?.relative !== ${JSON.stringify(expectedRel)} || !globalThis.fixture?.strict) throw Error('entry semantics');\nif(context.root.textContent!==${JSON.stringify(stage)})throw Error('HTML update');\nif(getComputedStyle(context.root.firstElementChild).color!=='rgb(1, 2, 3)')throw Error('CSS update');\nconsole.log('INJECTRA_PROOF_${stage}');`;
 await writeFile(resolve(source,'page.js'),js('first'));
 let events=[],stderr='',partial='';
 const child=spawn(binary,['dev','--artifact',artifact.artifact_file,'--bundle',manifest,'--target','1'],{stdio:['ignore','pipe','pipe']});
 child.stdout.on('data',b=>{partial+=b;let at;while((at=partial.indexOf('\n'))>=0){const line=partial.slice(0,at);partial=partial.slice(at+1);try{events.push(JSON.parse(line));}catch{}}});child.stderr.on('data',b=>stderr+=b);
 const wait=async predicate=>{for(let i=0;i<200;i++){const event=events.find(predicate);if(event)return event;if(child.exitCode!==null)throw Error(stderr);await sleep(100);}throw Error('Timeout: '+JSON.stringify(events)+' '+stderr);};
 let pid;
 try {
  pid=(await wait(e=>e.event==='dev-ready')).pid;
  const first=await wait(e=>e.event==='execution');assert.equal(first.certainty,'Executed');assert.equal(first.error,null);
  await wait(e=>e.event==='log'&&e.data.message==='INJECTRA_PROOF_first');
  await writeFile(resolve(source,'page.html'),'<span data-proof>second</span>');await writeFile(resolve(source,'page.js'),js('second'));
  await wait(e=>e.event==='log'&&e.data.message==='INJECTRA_PROOF_second');
  assert.equal(await sha(prepared),preparedHash);assert.equal(await sha(originalEntry),before);
  await sleep(500);assert.equal(JSON.parse(await readFile(resolve(artifact.artifact_file,'../home/profile/peer.json'),'utf8')).count,0);
  const executions=events.filter(e=>e.event==='execution');assert.equal(executions.length,2);assert.notEqual(executions[0].version,executions[1].version);
  await writeFile(resolve(source,'page.js'),"throw new Error('source-location-proof');");
  const error=await wait(e=>e.event==='execution'&&e.error?.includes('source-location-proof'));assert.equal(error.certainty,'Executed');assert.equal(error.location?.line,1);
  await writeFile(resolve(source,'page.js'),js('second'));
  await wait(e=>e.event==='execution'&&e.request_id!==executions[1].request_id&&e.version===executions[1].version);
  // Navigation invalidates the old target; no automatic reinjection follows.
  await writeFile(resolve(source,'page.js'),'setTimeout(()=>location.reload(),300);');
  for(let i=0;i<100&&child.exitCode===null;i++)await sleep(100);
  assert.equal(child.exitCode,1,stderr);assert.match(stderr,/page closed or changed/);
  assert.equal(await sha(prepared),preparedHash);
  if(layout==='directory'){
   const runMachine=args=>{const r=spawnSync(binary,['--machine',...args],{encoding:'utf8'});return {status:r.status,json:r.stdout.trim()?JSON.parse(r.stdout.trim()):null,stderr:r.stderr};};
   await writeFile(resolve(source,'page.js'),'if(context.root.textContent!=="second")throw Error("HTML update");console.log("INJECTRA_BOOTSTRAP_CLI_OK");');
   const t1=runMachine(['targets','--backend','bootstrap','--artifact',artifact.artifact_file]);
   const t2=runMachine(['targets','--backend','bootstrap','--artifact',artifact.artifact_file]);
   assert.equal(t1.status,0,JSON.stringify(t1));assert.equal(t2.status,0,JSON.stringify(t2));
   assert.deepEqual(t1.json.data.map(x=>x.id).sort(),t2.json.data.map(x=>x.id).sort(),'deterministic bootstrap public_id across separate CLI calls');
   assert.equal(t1.json.data.some(x=>x.url.includes('/webview-guest')),false,'default bootstrap targets must exclude <webview> GuestView');
   const targetId=t1.json.data.find(x=>x.id.includes(':1:')).id;
   assert.match(targetId,/^[0-9a-f]{24}:1:/);
   // Real Electron <webview> GuestView over bootstrap backend (parent_id + isolation + zero-handle recipe run):
   let bFrames=[];
   for(let attempt=0;attempt<60;attempt++){
    const tf=runMachine(['targets','--backend','bootstrap','--artifact',artifact.artifact_file,'--include-frames']);
    if(tf.status===0&&Array.isArray(tf.json?.data)){
     bFrames=tf.json.data;
     if(bFrames.some(x=>x.context?.kind==='guest-view'&&x.url.includes('/webview-guest'))&&bFrames.some(x=>x.title==='Bootstrap WebView Host'))break;
    }
    await sleep(100);
   }
   const bWvHost=bFrames.find(x=>x.title==='Bootstrap WebView Host');
   const bWvGuest=bFrames.find(x=>x.context?.kind==='guest-view'&&x.url.includes('/webview-guest'));
   assert.ok(bWvHost&&bWvGuest,'expected bootstrap webview host & guest-view: '+JSON.stringify(bFrames));
   assert.equal(bWvGuest.context.guest_type,'webview');
   assert.equal(bWvGuest.context.parent_id,bWvHost.id);
   const bGuestOnly=runMachine(['targets','--backend','bootstrap','--artifact',artifact.artifact_file,'--context','guest-view']);
   assert.equal(bGuestOnly.status,0,JSON.stringify(bGuestOnly));
   assert.equal(bGuestOnly.json.data.length,1);assert.equal(bGuestOnly.json.data[0].id,bWvGuest.id);
   assert.equal(runMachine(['apply','--backend','bootstrap','--artifact',artifact.artifact_file,'--target',bWvGuest.id,'--bundle',manifest]).status,0);
   const bWvList=runMachine(['list','--backend','bootstrap','--artifact',artifact.artifact_file,'--target',bWvGuest.id]);
   assert.equal(bWvList.status,0);assert.ok(bWvList.json.data.bundles.some(b=>b.id==='injectra.test.dev'));
   const bWvEval=runMachine(['eval','--backend','bootstrap','--artifact',artifact.artifact_file,'--target',bWvGuest.id,'--expression','document.querySelector("#prep-wv-guest")?.textContent']);
   assert.equal(bWvEval.status,0);assert.equal(bWvEval.json.data,'prep-webview-ready');
   const bHostCount=runMachine(['eval','--backend','bootstrap','--artifact',artifact.artifact_file,'--target',bWvHost.id,'--expression','document.querySelectorAll("[data-injectra]").length']);
   assert.equal(bHostCount.status,0);assert.equal(bHostCount.json.data,0,'webview host window must stay clean');
   assert.equal(runMachine(['remove','--backend','bootstrap','--artifact',artifact.artifact_file,'--target',bWvGuest.id,'--id','injectra.test.dev']).status,0);
   const wvB1=resolve(source,'wv-b1.json'),wvB2=resolve(source,'wv-b2.json'),wvB3=resolve(source,'wv-b3.json');
   await writeFile(wvB1,JSON.stringify({schema_version:1,binding_id:'wv-apply',bundle_manifest:manifest,selector:{context:'guest-view',guest_type:'webview',parent_url_glob:'*webview-host.html*',cardinality:'exact-one'},bind_as:'wv',deliver:{mode:'apply'}}));
   await writeFile(wvB2,JSON.stringify({schema_version:1,binding_id:'wv-eval',target_alias:'wv',deliver:{mode:'eval',expression:'document.querySelector("[data-proof]")?.textContent'}}));
   await writeFile(wvB3,JSON.stringify({schema_version:1,binding_id:'wv-remove',target_alias:'wv',deliver:{mode:'remove',bundle_id:'injectra.test.dev'}}));
   const wvRec=runMachine(['recipe','run','--artifact',artifact.artifact_file,'--binding',wvB1,'--binding',wvB2,'--binding',wvB3]);
   assert.equal(wvRec.status,0,JSON.stringify(wvRec));assert.equal(wvRec.json.data.bindings[1].executions[0].result,'second');
   const ap=runMachine(['apply','--backend','bootstrap','--artifact',artifact.artifact_file,'--target',targetId,'--bundle',manifest]);
   assert.equal(ap.status,0,JSON.stringify(ap));
   const listed=runMachine(['list','--backend','bootstrap','--artifact',artifact.artifact_file,'--target',targetId]);
   assert.equal(listed.status,0,JSON.stringify(listed));assert.ok(listed.json.data.bundles.some(b=>b.id==='injectra.test.dev'));
   const ev=runMachine(['eval','--backend','bootstrap','--artifact',artifact.artifact_file,'--target',targetId,'--expression','(document.title="Bootstrap Primary",document.querySelector("[data-proof]")?.textContent)']);
   assert.equal(ev.status,0,JSON.stringify(ev));assert.equal(ev.json.data,'second');
   const rmRes=runMachine(['remove','--backend','bootstrap','--artifact',artifact.artifact_file,'--target',targetId,'--id','injectra.test.dev']);
   assert.equal(rmRes.status,0,JSON.stringify(rmRes));
   const pre=runMachine(['preload','--backend','bootstrap','--artifact',artifact.artifact_file,'--target',targetId,'--bundle',manifest]);
   assert.equal(pre.status,3);assert.equal(pre.json.error.kind,'Unsupported');
   // Unresolved pending.json allows read-only targets, blocks writes, and unblocks via --acknowledge-unknown.
   const fakeReq='req-smoke-unknown';
   await writeFile(resolve(artifact.artifact_file,'../pending.json'),JSON.stringify({request_id:fakeReq,version:'v0',target:targetId,files:[]}));
   assert.equal(runMachine(['targets','--backend','bootstrap','--artifact',artifact.artifact_file]).status,0);
   const blocked=runMachine(['apply','--backend','bootstrap','--artifact',artifact.artifact_file,'--target',targetId,'--bundle',manifest]);
   assert.notEqual(blocked.status,0);assert.match(blocked.json.error.message,new RegExp(fakeReq));
   assert.equal(runMachine(['apply','--backend','bootstrap','--artifact',artifact.artifact_file,'--target',targetId,'--bundle',manifest,'--acknowledge-unknown',fakeReq]).status,0);
   // recipe run --artifact multi-binding replay
   const b1=resolve(source,'b1.json'),b2=resolve(source,'b2.json'),b3=resolve(source,'b3.json');
   await writeFile(b1,JSON.stringify({schema_version:1,binding_id:'b-apply',bundle_manifest:manifest,selector:{title_exact:'Bootstrap Primary',cardinality:'exact-one'},bind_as:'main',deliver:{mode:'apply'}}));
   await writeFile(b2,JSON.stringify({schema_version:1,binding_id:'b-eval',target_alias:'main',deliver:{mode:'eval',expression:'document.querySelector("[data-proof]")?.textContent'}}));
   await writeFile(b3,JSON.stringify({schema_version:1,binding_id:'b-remove',target_alias:'main',deliver:{mode:'remove',bundle_id:'injectra.test.dev'}}));
   const rec=runMachine(['recipe','run','--artifact',artifact.artifact_file,'--binding',b1,'--binding',b2,'--binding',b3]);
   assert.equal(rec.status,0,JSON.stringify(rec));assert.equal(rec.json.data.bindings[1].executions[0].result,'second');
   // Opt-in dev --reapply-on-reload rebinds on same (instance, pid, page, url) reload.
   let rEvents=[],rStderr='',rPartial='';
   const rChild=spawn(binary,['dev','--artifact',artifact.artifact_file,'--bundle',manifest,'--target','1','--reapply-on-reload'],{stdio:['ignore','pipe','pipe']});
   rChild.stdout.on('data',b=>{rPartial+=b;let at;while((at=rPartial.indexOf('\n'))>=0){try{rEvents.push(JSON.parse(rPartial.slice(0,at)));}catch{}rPartial=rPartial.slice(at+1);}});
   rChild.stderr.on('data',b=>rStderr+=b);
   const rWait=async pred=>{for(let i=0;i<200;i++){const e=rEvents.find(pred);if(e)return e;if(rChild.exitCode!==null)throw Error(rStderr);await sleep(100);}throw Error('reapply timeout: '+JSON.stringify(rEvents)+' '+rStderr);};
   try{
    await rWait(e=>e.event==='execution');
    await writeFile(resolve(source,'page.js'),'if(!sessionStorage.getItem("r_done")){sessionStorage.setItem("r_done","1");setTimeout(()=>location.reload(),200);}else{console.log("INJECTRA_REBOUND_OK");}');
    await rWait(e=>e.event==='target-rebound');
    await rWait(e=>e.event==='log'&&e.data?.message==='INJECTRA_REBOUND_OK');
   }finally{
    if(rChild.exitCode===null){rChild.kill('SIGINT');for(let i=0;i<50&&rChild.exitCode===null;i++)await sleep(100);}
    assert.equal(rChild.exitCode,0,rStderr);
   }
  }
 } finally {
  if(child.exitCode===null){child.kill('SIGINT');for(let i=0;i<30&&child.exitCode===null;i++)await sleep(100);}
  if(pid){const command=execFileSync('/bin/ps',['-p',String(pid),'-o','comm='],{encoding:'utf8'}).trim();assert.equal(command,artifact.executable);process.kill(pid,'SIGTERM');}
  await writeFile(resolve(source,'acceptance.json'),JSON.stringify({layout,artifact:artifact.artifact_file,events,stderr,preparedHash},null,2));
 }
 console.log(JSON.stringify({layout,status:'passed',artifact:artifact.artifact_file}));
}

// Explicitly unsupported bytecode (.jsc) is rejected before creating an output artifact.
const packageFile=resolve(fixtures.directory,'Contents/Resources/app/package.json');
const originalPackage=await readFile(packageFile);const jsc=resolve(fixtures.directory,'Contents/Resources/app/main.jsc');
const rejected=resolve(fixtures.run,'rejected-output');
try {
 await writeFile(packageFile,JSON.stringify({name:'unsupported-fixture',main:'main.jsc'}));await writeFile(jsc,Buffer.from([0xde,0xad,0xbe,0xef]));
 let error;try{execFileSync(binary,['prepare','--app',fixtures.directory,'--output',rejected,'--data-mode','isolated'],{encoding:'utf8',stdio:'pipe'});}catch(e){error=e;}
 assert.ok(error);assert.match(String(error.stderr),/Unsupported.*(bytecode|non-JavaScript)/);await assert.rejects(access(rejected));
}finally{await writeFile(packageFile,originalPackage);await unlink(jsc);}
console.log(JSON.stringify({unsupported:'jsc-bytecode',status:'rejected-before-mutation'}));
