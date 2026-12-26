const test=require('node:test'),assert=require('node:assert/strict'),vm=require('node:vm');
const {guardedSource,installDocumentNonce}=require('../helper/evaluation.cjs');
const command={request_id:'request',revision:'r1',page:'1',generation:'old-document',source:'(globalThis.userEffect = true)'};
test('navigation between controller check and actual execution never runs user code in the new document',async()=>{
 const prepared=guardedSource(command,'key');const nextDocument=vm.createContext({document:{},addEventListener(){}});
 vm.runInContext("document[Symbol.for('key')]='new-document'",nextDocument);
 const result=await vm.runInContext(prepared.source,nextDocument);
 assert.equal(result.certainty,'NotExecuted');assert.equal(nextDocument.userEffect,undefined);
});
test('matching document executes and injected wrapper does not shift user source lines',async()=>{
 const page=vm.createContext({document:{},addEventListener(){}});vm.runInContext("document[Symbol.for('key')]='old-document'",page);
 const ok=await vm.runInContext(guardedSource(command,'key').source,page);assert.equal(ok.ok,true);assert.equal(page.userEffect,true);
 const source="(()=>{\nconst x=1;\nthrow new Error('user-failure');\n})()\n//# sourceURL=injectra://workspace/r1/page.js\n";
 const result=await vm.runInContext(guardedSource({...command,source},'key').source,page);
 assert.equal(result.certainty,'Executed');assert.match(result.stack,/:3:\d+/);
});

test('pagehide revokes an old document nonce before a back-forward restoration',async()=>{
 let onHide;const page=vm.createContext({document:{},addEventListener(name,callback){if(name==='pagehide')onHide=callback;}});
 vm.runInContext(installDocumentNonce('key','old-document'),page);onHide();
 const result=await vm.runInContext(guardedSource(command,'key').source,page);
 assert.equal(result.certainty,'NotExecuted');assert.equal(page.userEffect,undefined);
});

test('bootstrap recovers WebContents created after host calls app.removeAllListeners()',async()=>{
 const crypto=require('node:crypto'),fs=require('node:fs'),http=require('node:http'),os=require('node:os'),path=require('node:path'),Module=require('node:module'),{EventEmitter}=require('node:events');
 const tmpDir=fs.mkdtempSync(path.join(os.tmpdir(),'injectra-bootstrap-sync-'));
 const keyHex=crypto.randomBytes(32).toString('hex');
 const artifactId='test-artifact-sync';
 const serverNonce='b'.repeat(64);
 const sessionTok='s'.repeat(64);
 let lastInstance='',reportedPages=[];
 const mac=(role,inst,pid,client,server)=>crypto.createHmac('sha256',Buffer.from(keyHex,'hex'))
  .update(JSON.stringify(['injectra-bootstrap-v1',role,artifactId,inst,pid,client,server])).digest('hex');
 const server=http.createServer((req,res)=>{
  let body='';req.on('data',c=>{body+=c;});
  req.on('end',()=>{
   const data=body?JSON.parse(body):{};
   let out={ok:true};
   if(req.url==='/bridge/challenge'){
    lastInstance=data.instance;
    out={challenge_id:'c1',server_nonce:serverNonce,server_proof:mac('server',data.instance,data.pid,data.client_nonce,serverNonce)};
   }else if(req.url==='/bridge/register'){
    out={session:sessionTok,instance:lastInstance};
   }else if(req.url==='/bridge/report'){
    if(Array.isArray(data.pages)&&data.pages.length>0)reportedPages=data.pages;
   }else if(req.url==='/bridge/poll'){
    setTimeout(()=>{
     if(!res.writableEnded){res.writeHead(200,{'Content-Type':'application/json'});res.end(JSON.stringify({command:null}));}
    },150);
    return;
   }
   res.writeHead(200,{'Content-Type':'application/json'});
   res.end(JSON.stringify(out));
  });
 });
 await new Promise(r=>server.listen(0,'127.0.0.1',r));
 const port=server.address().port;
 fs.copyFileSync(path.resolve(__dirname,'../helper/bootstrap.cjs'),path.join(tmpDir,'bootstrap.cjs'));
 fs.copyFileSync(path.resolve(__dirname,'../helper/evaluation.cjs'),path.join(tmpDir,'evaluation.cjs'));
 fs.writeFileSync(path.join(tmpDir,'config.json'),JSON.stringify({version:1,artifact:artifactId,key:keyHex,controller_origin:`http://127.0.0.1:${port}/`}));

 const fakeApp=Object.assign(new EventEmitter(),{isReady:()=>true,whenReady:()=>Promise.resolve()});
 const liveContents=[];
 const fakeElectron={app:fakeApp,webContents:{getAllWebContents:()=>liveContents}};
 const origLoad=Module._load;
 Module._load=function(request,parent,isMain){
  if(request==='electron')return fakeElectron;
  return origLoad.apply(this,arguments);
 };
 try{
  require(path.join(tmpDir,'bootstrap.cjs'));
  // Simulate a host launcher wiping all app-level listeners (including web-contents-created).
  fakeApp.removeAllListeners();
  assert.equal(fakeApp.listenerCount('web-contents-created'),0);
  // Create a new WebContents WITHOUT emitting web-contents-created (already finished loading).
  const pageCtx=vm.createContext({document:{},addEventListener(){}});
  const fakeWc=Object.assign(new EventEmitter(),{
   id:7,
   mainFrame:{routingId:10,processId:20,frames:[]},
   getType:()=>'window',
   isDestroyed:()=>false,
   isLoadingMainFrame:()=>false,
   getURL:()=>'file:///owned/late-window.html',
   getTitle:()=>'Late Window After Listener Wipe',
   executeJavaScript:async code=>vm.runInContext(code,pageCtx),
  });
  liveContents.push(fakeWc);
  const deadline=Date.now()+4000;
  while(reportedPages.length===0&&Date.now()<deadline){
   await new Promise(r=>setTimeout(r,50));
  }
  assert.equal(reportedPages.length,1,'heartbeat/flush syncWebContents must discover late WebContents');
  assert.equal(reportedPages[0].id,'7');
  assert.equal(reportedPages[0].title,'Late Window After Listener Wipe');
  assert.equal(reportedPages[0].url,'file:///owned/late-window.html');
 }finally{
  Module._load=origLoad;
  fakeApp.emit('will-quit');
  delete require.cache[require.resolve(path.join(tmpDir,'bootstrap.cjs'))];
  server.closeAllConnections?.();
  await new Promise(r=>server.close(r));
  fs.rmSync(tmpDir,{recursive:true,force:true});
 }
});
