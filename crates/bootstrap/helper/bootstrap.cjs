'use strict';
// Installed in a package-owned directory, required by the unchanged CJS main module.
const fs = require('node:fs');
const path = require('node:path');
const http = require('node:http');
const crypto = require('node:crypto');
const { app, webContents } = require('electron');
const { guardedSource, installDocumentNonce } = require('./evaluation.cjs');
const config = JSON.parse(fs.readFileSync(path.join(__dirname, 'config.json'), 'utf8'));
const VERSION = 1;
const BACKOFF_MS = [50, 100, 150, 250, 500, 1000];
if (process.env.INJECTRA_PREFLIGHT_NONCE) {
  try {
    const payload = JSON.stringify({artifact:config.artifact,nonce:process.env.INJECTRA_PREFLIGHT_NONCE});
    if (process.env.INJECTRA_PREFLIGHT_FILE) {
      fs.writeFileSync(process.env.INJECTRA_PREFLIGHT_FILE, payload + '\n', 'utf8');
    }
    try { fs.writeSync(1,'INJECTRA_PREFLIGHT:'+payload+'\n'); } catch {}
    process.exit(0);
  }
  catch(error) { try { fs.writeSync(2,'INJECTRA_PREFLIGHT_ERROR:'+String(error)+'\n'); } catch {} process.exit(1); }
  throw Error('Preflight must not continue into original entry');
}
const documentKey = 'injectra.document.' + config.artifact;
const executionSources = new Map();
const instance = crypto.randomBytes(32).toString('hex');
const pages = new Map();
let session = null, closing = false, polling = false, reporting = false, flushQueued = false;
let activePollReq = null, backoffIndex = 0, pollTimer = null;
const receipts = [], logs = [];
const nonce = () => crypto.randomBytes(32).toString('hex');
function mac(role, client, server) {
  return crypto.createHmac('sha256', Buffer.from(config.key, 'hex'))
    .update(JSON.stringify(['injectra-bootstrap-v1', role, config.artifact, instance, process.pid, client, server])).digest('hex');
}
function request(route, data, bearer = session, onReq = null) {
  return new Promise((resolve, reject) => {
    const base = new URL(config.controller_origin);
    if (base.protocol !== 'http:' || !['127.0.0.1', '[::1]'].includes(base.hostname)) return reject(Error('Controller must be loopback HTTP'));
    const body = data === undefined ? null : JSON.stringify(data);
    const req = http.request(new URL(route, base), {
      method: body === null ? 'GET' : 'POST',
      agent: false,
      headers: {
        ...(bearer ? { Authorization: 'Bearer ' + bearer } : {}),
        ...(body ? { 'Content-Type': 'application/json', 'Content-Length': Buffer.byteLength(body) } : {}),
      },
    }, response => {
      let text = '', length = 0;
      response.on('data', chunk => { length += chunk.length; if (length > 5 * 1024 * 1024) response.destroy(Error('Bridge response too large')); else text += chunk; });
      response.on('error', reject);
      response.on('end', () => {
        try {
          if (response.statusCode !== 200) {
            const err = Error('Bridge HTTP ' + response.statusCode);
            err.statusCode = response.statusCode;
            throw err;
          }
          resolve(JSON.parse(text));
        } catch (e) { reject(e); }
      });
    });
    if (typeof onReq === 'function') onReq(req);
    req.setTimeout(20000, () => req.destroy(Error('Bridge deadline')));
    req.on('socket', socket => socket.unref());
    req.on('error', reject); req.end(body);
  });
}
function dropSession() {
  session = null;
  if (activePollReq) {
    const req = activePollReq;
    activePollReq = null;
    try { req.destroy(Error('Bridge session reset')); } catch {}
  }
}
function schedulePoll(delayMs) {
  if (closing) return;
  if (pollTimer) { clearTimeout(pollTimer); pollTimer = null; }
  pollTimer = setTimeout(() => { pollTimer = null; poll(); }, delayMs);
  pollTimer.unref();
}
function frame(wc) { try { return { routing: wc.mainFrame.routingId, process: wc.mainFrame.processId }; } catch { return null; } }
function sameFrame(page) { const f = frame(page.wc); return f && page.routing === f.routing && page.process === f.process; }
function sameSubframe(sub) {
  try {
    return sub && sub.frame && !sub.frame.isDestroyed?.() && sub.frame.processId === sub.process && sub.frame.routingId === sub.routing;
  } catch { return false; }
}
function walkSubframes(rootFrame, rootId) {
  const out = [];
  function visit(parentFrame, parentId, depth) {
    let children = [];
    try { children = Array.isArray(parentFrame?.frames) ? parentFrame.frames : []; } catch { children = []; }
    for (const child of children) {
      try {
        const proc = child.processId, rout = child.routingId;
        if (proc === undefined || rout === undefined) continue;
        const key = proc + '_' + rout;
        const pageId = rootId + '_frame_' + key;
        const url = String(child.url || '');
        const name = child.name ? String(child.name) : '';
        out.push({ key, pageId, frame: child, process: proc, routing: rout, depth, parentId, url, name });
        visit(child, pageId, depth + 1);
      } catch {}
    }
  }
  if (rootFrame) visit(rootFrame, String(rootId), 1);
  return out;
}
function invalidate(page) {
  page.generation = nonce();
  page.ready = false;
  page.initializing = false;
  page.routing = null;
  page.process = null;
  if (page.subframes) page.subframes.clear();
}
async function syncSubframes(page) {
  if (page.wc.isDestroyed() || !page.ready || !sameFrame(page)) return;
  const discovered = walkSubframes(page.wc.mainFrame, page.wc.id);
  const activeKeys = new Set();
  for (const item of discovered) {
    if (!item.url || item.url === 'about:blank') continue;
    activeKeys.add(item.key);
    let sub = page.subframes.get(item.key);
    if (!sub || sub.url !== item.url || !sameSubframe(sub)) {
      sub = {
        id: item.pageId,
        key: item.key,
        frame: item.frame,
        process: item.process,
        routing: item.routing,
        depth: item.depth,
        parentPage: item.parentId,
        name: item.name,
        url: item.url,
        generation: nonce(),
        ready: false,
        initializing: false,
      };
      page.subframes.set(item.key, sub);
    }
    if (!sub.ready && !sub.initializing) {
      sub.initializing = true;
      const gen = sub.generation;
      try {
        await item.frame.executeJavaScript(installDocumentNonce(documentKey, gen));
        if (!page.wc.isDestroyed() && page.subframes.get(item.key) === sub && sub.generation === gen && sameSubframe(sub)) {
          sub.ready = true;
        }
      } catch {}
      finally { sub.initializing = false; }
    }
  }
  for (const key of [...page.subframes.keys()]) {
    if (!activeKeys.has(key)) page.subframes.delete(key);
  }
}
function visiblePages() {
  const out = [];
  for (const p of pages.values()) {
    if (p.wc.isDestroyed() || !p.ready || !sameFrame(p)) continue;
    const isGuest = p.wc.getType() === 'webview';
    let hostParent = undefined;
    if (isGuest) {
      try { if (p.wc.hostWebContents && !p.wc.hostWebContents.isDestroyed()) hostParent = String(p.wc.hostWebContents.id); } catch {}
    }
    out.push({
      id: String(p.wc.id),
      generation: p.generation,
      title: p.wc.getTitle().slice(0, 4096),
      url: p.wc.getURL().slice(0, 16384),
      context_kind: isGuest ? 'guest-view' : 'main-frame',
      ...(hostParent ? { parent_page: hostParent } : {}),
      ...(isGuest ? { guest_type: 'webview' } : {}),
    });
    if (p.subframes) {
      for (const sub of p.subframes.values()) {
        if (!sub.ready || !sameSubframe(sub)) continue;
        const subUrl = String(sub.frame.url || sub.url || '');
        if (!subUrl || subUrl === 'about:blank') continue;
        out.push({
          id: sub.id,
          generation: sub.generation,
          title: (sub.name || subUrl).slice(0, 4096),
          url: subUrl.slice(0, 16384),
          context_kind: 'sub-frame',
          parent_page: sub.parentPage,
          frame_id: sub.key,
          depth: sub.depth,
          ...(sub.name ? { name: sub.name.slice(0, 1024) } : {}),
        });
      }
    }
  }
  return out;
}
function track(wc) {
  if (pages.has(wc.id) || !['window','browserView','webview','offscreen'].includes(wc.getType())) return;
  const p = { wc, generation: nonce(), ready: false, initializing: false, subframes: new Map(), ensureReady: null }; pages.set(wc.id, p);
  async function ready() {
    if (wc.isDestroyed()) return;
    const f = frame(wc); if (!f || !wc.getURL() || wc.getURL() === 'about:blank') return;
    p.generation = nonce(); p.ready = false; p.initializing = true; p.routing = f.routing; p.process = f.process;
    if (p.subframes) p.subframes.clear();
    const generation = p.generation;
    try { await wc.executeJavaScript(installDocumentNonce(documentKey,generation)); }
    catch { return; }
    finally { if (p.generation === generation) p.initializing = false; }
    if (wc.isDestroyed() || p.generation !== generation || !sameFrame(p)) return;
    p.ready = true;
    flush().catch(() => {});
    await syncSubframes(p);
    if (p.subframes && p.subframes.size > 0) flush().catch(() => {});
  }
  p.ensureReady = ready;
  // Invalidate only on committed non-same-document main-frame navigation so
  // cancelled `will-navigate` (`event.preventDefault()`) never bricks a live page.
  wc.on('did-navigate', () => {
    invalidate(p);
    flush().catch(() => {});
  });
  wc.on('did-frame-navigate', (_event, _url, _code, _status, isMainFrame, frameProcessId, frameRoutingId) => {
    if (!isMainFrame && p.subframes && frameProcessId !== undefined && frameRoutingId !== undefined) {
      p.subframes.delete(frameProcessId + '_' + frameRoutingId);
    }
  });
  wc.on('did-frame-finish-load', (_event, isMainFrame) => {
    if (!isMainFrame) syncSubframes(p).then(() => flush().catch(() => {})).catch(() => {});
  });
  wc.on('render-process-gone', () => invalidate(p));
  wc.on('dom-ready', ready);
  wc.on('did-finish-load', () => { if (!p.ready && !p.initializing) ready(); });
  wc.once('destroyed', () => { pages.delete(wc.id); flush().catch(() => {}); });
  wc.on('console-message', (_event, level, message, line, source) => {
    if (level && typeof level === 'object') { const d = level; level = d.level; message = d.message; line = d.lineNumber; source = d.sourceId; }
    const context = executionSources.get(source);
    if (!context || (context.page !== String(wc.id) && !context.page.startsWith(String(wc.id) + '_frame_'))) return;
    if (logs.length < 100) logs.push({...context,level:String(level),message:String(message).slice(0,8192),source,line:Number(line)||0});
  });
  if (app.isReady() && !wc.isLoadingMainFrame()) ready();
}
function syncWebContents() {
  if (closing || !app.isReady()) return;
  let all = [];
  try { all = webContents.getAllWebContents(); } catch { return; }
  for (const wc of all) {
    track(wc);
    const p = pages.get(wc.id);
    if (p && !p.ready && !p.initializing && !wc.isDestroyed() && !wc.isLoadingMainFrame()) {
      p.ensureReady();
    }
  }
}
async function flush() {
  if (!session || closing) return;
  if (reporting) { flushQueued = true; return; }
  reporting = true;
  const current = session;
  try {
    do {
      flushQueued = false;
      syncWebContents();
      for (const p of pages.values()) { await syncSubframes(p).catch(() => {}); }
      if (session !== current || closing) return;
      const sentReceipts = receipts.splice(0, 64), sentLogs = logs.splice(0, 100);
      try {
        await request('/bridge/report', { pages: visiblePages(), receipts: sentReceipts, logs: sentLogs }, current);
      } catch (e) {
        // Receipt retry is allowed; command execution is never replayed.
        if (session === current) { receipts.unshift(...sentReceipts); logs.unshift(...sentLogs); }
        throw e;
      }
    } while (flushQueued && session === current && !closing);
  } finally {
    reporting = false;
  }
}
async function execute(command) {
  const current = session;
  const subMatch = /^(\d+)_frame_(-?\d+)_(-?\d+)$/.exec(command.page);
  let receipt = { request_id:command.request_id, page:command.page, generation:command.generation, revision:command.revision, ok:false, value:null, certainty:'NotExecuted' };
  if (subMatch) {
    const p = pages.get(Number(subMatch[1]));
    const subKey = subMatch[2] + '_' + subMatch[3];
    const sub = p && p.subframes ? p.subframes.get(subKey) : null;
    if (!p || p.wc.isDestroyed() || !p.ready || !sub || !sub.ready || sub.generation !== command.generation || !sameSubframe(sub)) {
      receipt.error = 'Subframe generation changed before execution';
    } else if (command.operation === 'evaluate') {
      try {
        const evaluation = guardedSource(command, documentKey);
        executionSources.set(evaluation.url,evaluation.context);
        while(executionSources.size>256)executionSources.delete(executionSources.keys().next().value);
        const result = await sub.frame.executeJavaScript(evaluation.source);
        receipt.certainty = result.certainty;
        if(result.ok){
          if(typeof result.encoded!=='string'||Buffer.byteLength(result.encoded)>512*1024)throw Error('Result encoding exceeds bridge limits');
          receipt.value=JSON.parse(result.encoded);receipt.ok=true;
        }else receipt.error=result.error+(result.stack?'\n'+result.stack:'');
      } catch(e) { receipt.certainty = (!p.wc.isDestroyed() && sub.generation === command.generation && sameSubframe(sub)) ? 'Executed' : 'Unknown'; receipt.error = String(e); }
    } else receipt.error = 'Unsupported operation';
    if (session === current) { receipts.push(receipt); await flush(); }
    return;
  }
  const p = pages.get(Number(command.page));
  if (!p || p.wc.isDestroyed() || !p.ready || p.generation !== command.generation || !sameFrame(p)) {
    receipt.error = 'Page generation changed before execution';
  } else if (command.operation === 'evaluate') {
    try {
      const evaluation = guardedSource(command, documentKey);
      executionSources.set(evaluation.url,evaluation.context);
      while(executionSources.size>256)executionSources.delete(executionSources.keys().next().value);
      const result = await p.wc.executeJavaScript(evaluation.source);
      receipt.certainty = result.certainty;
      if(result.ok){
        if(typeof result.encoded!=='string'||Buffer.byteLength(result.encoded)>512*1024)throw Error('Result encoding exceeds bridge limits');
        receipt.value=JSON.parse(result.encoded);receipt.ok=true;
      }else receipt.error=result.error+(result.stack?'\n'+result.stack:'');
    } catch(e) { receipt.certainty = p.wc.isDestroyed() || p.generation !== command.generation || !sameFrame(p) ? 'Unknown' : 'Executed'; receipt.error = String(e); }
  } else receipt.error = 'Unsupported operation';
  if (session === current) { receipts.push(receipt); await flush(); }
}
async function connect() {
  const client = nonce();
  const challenge = await request('/bridge/challenge', { artifact:config.artifact, instance, pid:process.pid, client_nonce:client }, null);
  const expected = Buffer.from(mac('server', client, challenge.server_nonce),'hex');
  const actual = Buffer.from(String(challenge.server_proof),'hex');
  if (actual.length !== expected.length || !crypto.timingSafeEqual(expected,actual)) throw Error('Controller identity proof failed');
  const registered = await request('/bridge/register', {challenge_id:challenge.challenge_id,client_proof:mac('client',client,challenge.server_nonce)},null);
  if (registered.instance !== instance) throw Error('Bridge instance mismatch');
  session = registered.session; receipts.length=0;logs.length=0; await flush();
}
async function poll() {
  if (polling || closing) return;
  polling = true;
  let nextDelay = 10;
  try {
    if (!session) await connect();
    const result = await request('/bridge/poll', undefined, session, req => {
      activePollReq = req;
      const clear = () => { if (activePollReq === req) activePollReq = null; };
      req.once('close', clear);
      req.once('error', clear);
    });
    backoffIndex = 0;
    if (result.command) await execute(result.command);
  } catch (error) {
    // Reconnect creates a fresh session; never replay commands.
    dropSession();
    if (error && (error.statusCode === 401 || error.statusCode === 503)) {
      backoffIndex = 0;
      nextDelay = BACKOFF_MS[0];
    } else {
      nextDelay = BACKOFF_MS[Math.min(backoffIndex, BACKOFF_MS.length - 1)];
      backoffIndex = Math.min(backoffIndex + 1, BACKOFF_MS.length - 1);
    }
  } finally {
    polling = false;
    schedulePoll(nextDelay);
  }
}
app.on('web-contents-created', (_event,wc) => track(wc));
app.whenReady().then(syncWebContents);
app.on('will-quit', () => {closing=true;const current=session;dropSession();if(current)request('/bridge/disconnect',{},current).catch(()=>{});});
if (config.version !== VERSION) throw Error('Unsupported Injectra bootstrap version');
setImmediate(poll);
const heartbeat = setInterval(() => {
  syncWebContents();
  if (!session) {
    if (!polling && !closing) schedulePoll(BACKOFF_MS[0]);
    return;
  }
  flush().catch(() => { dropSession(); schedulePoll(BACKOFF_MS[0]); });
}, 1000);
heartbeat.unref();
module.exports = Object.freeze({ version:VERSION, artifact:config.artifact });
