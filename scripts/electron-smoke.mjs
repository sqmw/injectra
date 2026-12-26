import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { access, copyFile, mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { createServer } from "node:net";
import { resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { binary, cache, root, requireTool } from "./test-env.mjs";
import { createCliRunner } from "./lib/cli-smoke.mjs";

if (process.platform !== "darwin") throw Error("This smoke test certifies macOS only");
await mkdir(resolve(cache, "runs"), { recursive: true });
const run = await mkdtemp(resolve(cache, "runs", "electron-"));
const reservation = createServer();
reservation.listen(0, "127.0.0.1");
await once(reservation, "listening");
const port = reservation.address().port;
await new Promise(resolve => reservation.close(resolve));
const env = { ...process.env, INJECTRA_FIXTURE_PORT: String(port), INJECTRA_FIXTURE_PROFILE: resolve(run, "profile") };
delete env.ELECTRON_RUN_AS_NODE;
const electron = requireTool("electron");
const child = spawn(electron, [resolve(root, "tests/electron/main.cjs")], { env, stdio: ["ignore", "pipe", "pipe"] });
let log = "";
child.stdout.on("data", data => { log += data; });
child.stderr.on("data", data => { log += data; });
const exited = once(child, "exit");
let socket;

const { cli, cliMachine } = createCliRunner({ binary, timeout: 12000 });

let commandId = 0;
async function evaluate(expression) {
  const id = ++commandId;
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => { socket.removeEventListener("message", receive); reject(Error("fixture evaluation timed out")); }, 5000);
    function receive(event) {
      const reply = JSON.parse(event.data);
      if (reply.id !== id) return;
      clearTimeout(timer);
      socket.removeEventListener("message", receive);
      if (reply.error || reply.result?.exceptionDetails) reject(Error(JSON.stringify(reply)));
      else resolve(reply.result.result.value);
    }
    socket.addEventListener("message", receive);
    socket.send(JSON.stringify({ id, method: "Runtime.evaluate", params: { expression, returnByValue: true, awaitPromise: true } }));
  });
}

try {
  let page;
  let ttPage;
  let framesPage;
  let wvHostPage;
  for (let attempt = 0; attempt < 100; attempt++) {
    if (child.exitCode !== null) throw Error(`Electron exited: ${log}`);
    try {
      const response = await fetch(`http://127.0.0.1:${port}/json/list`, { signal: AbortSignal.timeout(300) });
      const list = await response.json();
      page = list.find(p => p.type === "page" && p.title === "Injectra · Electron fixture");
      ttPage = list.find(p => p.type === "page" && p.title === "Injectra · Trusted Types fixture");
      framesPage = list.find(p => p.type === "page" && p.title === "Injectra · Nested frames fixture");
      wvHostPage = list.find(p => p.type === "page" && p.title === "Injectra · WebView host fixture");
      if (page && ttPage && framesPage && wvHostPage) break;
    } catch {}
    await delay(100);
  }
  assert.ok(page && ttPage && framesPage && wvHostPage, `fixtures not ready: ${log}`);
  const discovered = cli(["targets", "--port", String(port)]);
  assert.ok(discovered.some(target => target.id === page.id));
  assert.equal(discovered.some(target => target.url.includes("/webview-guest")), false, "default targets must exclude <webview> GuestView");
  for (const target of discovered) assert.deepEqual(Object.keys(target).sort(), ["id", "title", "url"]);
  assert.match(cli(["targets", "--port", "0"], 1), /^injectra: /);
  assert.match(cli(["apply"], 2), /--port/);

  const machineTargets = cliMachine(["targets", "--port", String(port)], 0);
  assert.equal(machineTargets.ok, true);
  assert.ok(Array.isArray(machineTargets.data));
  const machineCliErr = cliMachine(["apply"], 2);
  assert.equal(machineCliErr.ok, false);
  assert.equal(machineCliErr.error.kind, "InvalidInput");
  assert.equal(machineCliErr.error.phase, "Prepare");
  assert.equal(machineCliErr.error.certainty, "NotExecuted");

  socket = new WebSocket(page.webSocketDebuggerUrl);
  await once(socket, "open");
  const flags = ["--port", String(port), "--target", page.id];
  assert.deepEqual(cli(["list", ...flags]), { bundles: [] });
  // Minimal, test-owned input; no dependency on the separate plugin library.
  const manifest = resolve(run, "fixture.json");
  await writeFile(manifest, JSON.stringify({version:1,id:"injectra.test.fixture",css:"fixture.css",html:"fixture.html",js:"fixture.js"}));
  await writeFile(resolve(run,"fixture.css"),'[data-injectra] button { background:rgb(91,75,219); }');
  await writeFile(resolve(run,"fixture.html"),'<button type="button">Fixture</button>');
  await writeFile(resolve(run,"fixture.js"),'const button=context.root.querySelector("button");const click=()=>document.documentElement.dataset.injectraSmoke="1";button.addEventListener("click",click);context.onCleanup(()=>{button.removeEventListener("click",click);delete document.documentElement.dataset.injectraSmoke;});');
  assert.equal(cli(["apply", ...flags, "--bundle", manifest]).status, "applied");
  assert.deepEqual(cli(["list", ...flags]), {
    bundles: [{ id: "injectra.test.fixture", nodes: 2, cleanups: 1 }],
  });
  assert.equal(await evaluate('document.querySelectorAll("[data-injectra]").length'), 2);
  assert.equal(await evaluate('getComputedStyle(document.querySelector("[data-injectra] button")).backgroundColor'), "rgb(91, 75, 219)");
  assert.equal(await evaluate('document.querySelector("[data-injectra] button").click(); document.documentElement.dataset.injectraSmoke'), "1");
  assert.equal(cli(["apply", ...flags, "--bundle", manifest]).status, "updated");
  assert.equal(await evaluate('document.querySelectorAll("[data-injectra]").length'), 2);
  assert.equal(await evaluate('document.documentElement.dataset.injectraSmoke ?? null'), null);
  assert.equal(cli(["remove", ...flags, "--id", "injectra.test.fixture"]).status, "removed");
  assert.deepEqual(cli(["list", ...flags]), { bundles: [] });
  assert.equal(await evaluate('document.querySelectorAll("[data-injectra]").length'), 0);
  assert.equal(cli(["remove", ...flags, "--id", "injectra.test.fixture"]).status, "absent");
  assert.match(cli(["apply", "--port", String(port), "--target", "missing-target", "--bundle", manifest], 1), /exactly one/);

  const machineMissing = cliMachine(["apply", "--port", String(port), "--target", "missing-target", "--bundle", manifest], 3);
  assert.equal(machineMissing.ok, false);
  assert.equal(machineMissing.error.kind, "TargetNotFound");
  assert.equal(machineMissing.error.certainty, "NotExecuted");

  assert.equal(cli(["eval", ...flags, "--expression", "document.title"]), "Injectra · Electron fixture");
  assert.equal(cli(["eval", ...flags, "--expression", "Promise.resolve(42)"]), 42);
  assert.equal(cli(["eval", ...flags, "--expression", "void 0"]), null);
  const probeFile = resolve(run, "probe.js");
  await writeFile(probeFile, '({ title: document.title, count: document.querySelectorAll("[data-injectra]").length }) // comment\n');
  assert.deepEqual(cli(["eval", ...flags, "--file", probeFile]), { title: "Injectra · Electron fixture", count: 0 });
  const machineEvalBlank = cliMachine(["eval", ...flags, "--expression", "   "], 3);
  assert.equal(machineEvalBlank.error.kind, "InvalidInput");
  assert.equal(machineEvalBlank.error.certainty, "NotExecuted");
  const machineEvalErr = cliMachine(["eval", ...flags, "--expression", "(() => { throw new Error('eval-boom'); })()"], 4);
  assert.equal(machineEvalErr.error.kind, "Execution");
  assert.equal(machineEvalErr.error.certainty, "Executed");

  await writeFile(resolve(run, "bad.js"), 'context.onCleanup(() => { document.body.removeAttribute("data-test"); }); document.body.dataset.test = "partial"; throw new Error("intentional-script-failure");');
  await writeFile(resolve(run, "bad.css"), "body { color: red; }");
  await writeFile(resolve(run, "bad.json"), JSON.stringify({ version: 1, id: "bad", js: "bad.js", css: "bad.css" }));
  assert.match(cli(["apply", ...flags, "--bundle", resolve(run, "bad.json")], 1), /intentional-script-failure/);
  const machineBad = cliMachine(["apply", ...flags, "--bundle", resolve(run, "bad.json")], 4);
  assert.equal(machineBad.ok, false);
  assert.equal(machineBad.error.kind, "Execution");
  assert.equal(machineBad.error.phase, "Execute");
  assert.equal(machineBad.error.certainty, "Executed");
  assert.deepEqual(cli(["list", ...flags]), { bundles: [] });
  assert.equal(await evaluate('document.querySelectorAll("[data-injectra]").length'), 0);
  assert.equal(await evaluate('document.body.hasAttribute("data-test")'), false);

  // Real Chromium Trusted Types ("require-trusted-types-for 'script'; trusted-types 'none'") verification:
  const ttFlags = ["--port", String(port), "--target", ttPage.id];
  const ttInnerBlocked = cliMachine(["apply", ...ttFlags, "--bundle", manifest], 4);
  assert.equal(ttInnerBlocked.ok, false);
  assert.equal(ttInnerBlocked.error.kind, "PolicyBlocked");
  assert.equal(ttInnerBlocked.error.phase, "Execute");
  assert.equal(ttInnerBlocked.error.certainty, "Executed");
  assert.deepEqual(cli(["list", ...ttFlags]), { bundles: [] });

  const ttDomManifest = resolve(run, "tt-dom.json");
  await writeFile(resolve(run, "tt-dom.css"), '[data-injectra="injectra.test.tt.dom"] button { color: rgb(11, 22, 33); }');
  await writeFile(ttDomManifest, JSON.stringify({
    version: 1,
    id: "injectra.test.tt.dom",
    html_mode: "dom",
    css: "tt-dom.css",
    html: "tt-dom.html",
    js: "tt-dom.js",
  }));
  await writeFile(resolve(run, "tt-dom.html"), '<button type="button" data-safe="yes">&lt;Safe&gt;</button><svg viewBox="0 0 10 10"><circle r="4"/></svg>');
  await writeFile(resolve(run, "tt-dom.js"), 'const b=context.root.querySelector("button");const click=()=>document.documentElement.dataset.ttClicked="1";b.addEventListener("click",click);context.onCleanup(()=>{b.removeEventListener("click",click);delete document.documentElement.dataset.ttClicked;});');
  assert.equal(cli(["apply", ...ttFlags, "--bundle", ttDomManifest]).status, "applied");
  assert.equal(cli(["eval", ...ttFlags, "--expression", 'document.querySelector("[data-injectra] button").textContent']), "<Safe>");
  assert.equal(cli(["eval", ...ttFlags, "--expression", 'getComputedStyle(document.querySelector("[data-injectra] button")).color']), "rgb(11, 22, 33)");
  assert.equal(cli(["eval", ...ttFlags, "--expression", 'document.querySelector("[data-injectra] circle").namespaceURI']), "http://www.w3.org/2000/svg");
  assert.equal(cli(["eval", ...ttFlags, "--expression", '(() => { document.querySelector("[data-injectra] button").click(); return document.documentElement.dataset.ttClicked; })()']), "1");
  assert.equal(cli(["apply", ...ttFlags, "--bundle", ttDomManifest]).status, "updated");
  assert.equal(cli(["eval", ...ttFlags, "--expression", 'document.querySelectorAll("[data-injectra]").length']), 2);
  assert.equal(cli(["remove", ...ttFlags, "--id", "injectra.test.tt.dom"]).status, "removed");
  assert.deepEqual(cli(["list", ...ttFlags]), { bundles: [] });
  assert.equal(cli(["eval", ...ttFlags, "--expression", 'document.querySelectorAll("[data-injectra]").length']), 0);

  // Nested frame tree & <webview> GuestView verification (same-origin iframe + cross-origin OOPIF + Electron <webview>):
  let withFrames = [];
  for (let attempt = 0; attempt < 60; attempt++) {
    withFrames = cli(["targets", "--port", String(port), "--include-frames"]);
    const hasSameOrigin = withFrames.some(t => t.context?.kind === "sub-frame" && t.url.includes("subframe.html"));
    const hasCrossOrigin = withFrames.some(t => t.context?.kind === "sub-frame" && t.url.includes("/oopif"));
    const hasWebview = withFrames.some(t => t.context?.kind === "guest-view" && t.url.includes("/webview-guest"));
    if (hasSameOrigin && hasCrossOrigin && hasWebview) break;
    await delay(100);
  }
  const sameOriginSub = withFrames.find(t => t.context?.kind === "sub-frame" && t.url.includes("subframe.html"));
  const crossOriginSub = withFrames.find(t => t.context?.kind === "sub-frame" && t.url.includes("/oopif"));
  const wvGuest = withFrames.find(t => t.context?.kind === "guest-view" && t.url.includes("/webview-guest"));
  assert.ok(sameOriginSub && crossOriginSub && wvGuest, `expected subframes & webview guest: ${JSON.stringify(withFrames)}`);
  assert.equal(sameOriginSub.context.depth, 1);
  assert.equal(sameOriginSub.context.parent_id, framesPage.id);
  assert.equal(crossOriginSub.context.depth, 1);
  assert.equal(crossOriginSub.context.parent_id, framesPage.id);
  assert.equal(wvGuest.context.guest_type, "webview");
  assert.equal(
    withFrames.some(t => t.context?.kind === "sub-frame" && t.url === "about:blank"),
    false,
    "placeholder about:blank shadow iframe must not appear as sub-frame",
  );
  const filteredGuest = cli(["targets", "--port", String(port), "--context", "guest-view"]);
  assert.equal(filteredGuest.length, 1, `expected single guest-view target: ${JSON.stringify(filteredGuest)}`);
  assert.equal(filteredGuest[0].id, wvGuest.id);

  // Isolated <webview> GuestView apply/list/eval/update/remove with 0 host leaks:
  const wvFlags = ["--port", String(port), "--target", wvGuest.id];
  assert.equal(cli(["apply", ...wvFlags, "--bundle", manifest]).status, "applied");
  assert.deepEqual(cli(["list", ...wvFlags]), {
    bundles: [{ id: "injectra.test.fixture", nodes: 2, cleanups: 1 }],
  });
  assert.equal(cli(["eval", ...wvFlags, "--expression", 'document.querySelector("#wv-guest-marker")?.textContent']), "webview-guest-ready");
  assert.equal(cli(["apply", ...wvFlags, "--bundle", manifest]).status, "updated");
  assert.equal(cli(["eval", "--port", String(port), "--target", wvHostPage.id, "--expression", 'document.querySelectorAll("[data-injectra]").length']), 0, "webview host must stay clean");
  assert.equal(cli(["remove", ...wvFlags, "--id", "injectra.test.fixture"]).status, "removed");
  assert.deepEqual(cli(["list", ...wvFlags]), { bundles: [] });

  for (const [label, subTarget, markerExpr] of [
    ["same-origin", sameOriginSub, 'document.querySelector("#sub-heading")?.textContent'],
    ["cross-origin-oopif", crossOriginSub, 'document.querySelector("#oopif-marker")?.textContent'],
  ]) {
    const subFlags = ["--port", String(port), "--target", subTarget.id];
    assert.equal(cli(["apply", ...subFlags, "--bundle", manifest]).status, "applied", label);
    assert.deepEqual(cli(["list", ...subFlags]), {
      bundles: [{ id: "injectra.test.fixture", nodes: 2, cleanups: 1 }],
    }, label);
    assert.equal(cli(["eval", ...subFlags, "--expression", markerExpr]), label === "same-origin" ? "Same-origin subframe" : "oopif-ready");
    assert.equal(cli(["eval", "--port", String(port), "--target", framesPage.id, "--expression", 'document.querySelectorAll("[data-injectra]").length']), 0, "main frame must stay clean");
    assert.equal(cli(["remove", ...subFlags, "--id", "injectra.test.fixture"]).status, "removed", label);
    assert.deepEqual(cli(["list", ...subFlags]), { bundles: [] }, label);
  }
  const missingSub = cliMachine(["apply", "--port", String(port), "--target", `${framesPage.id}#frame:NO_SUCH_FRAME`, "--bundle", manifest], 3);
  assert.equal(missingSub.error.kind, "TargetNotFound");
  assert.equal(missingSub.error.certainty, "NotExecuted");

  // Opt-in mount_mode="shadow" + css_mode="adopted-stylesheet" verification on real Chromium:
  const shadowManifest = resolve(run, "shadow.json");
  await writeFile(resolve(run, "shadow.css"), "button { color: rgb(16, 185, 129); }");
  await writeFile(resolve(run, "shadow.html"), '<button id="s-btn" type="button">Scoped</button>');
  await writeFile(resolve(run, "shadow.js"), 'if (!context.shadowRoot || !context.root) throw new Error("missing shadowRoot");');
  await writeFile(shadowManifest, JSON.stringify({
    version: 1,
    id: "injectra.test.shadow",
    html_mode: "dom",
    css_mode: "adopted-stylesheet",
    mount_mode: "shadow",
    css: "shadow.css",
    html: "shadow.html",
    js: "shadow.js",
  }));
  assert.equal(cli(["apply", ...flags, "--bundle", shadowManifest]).status, "applied");
  assert.equal(await evaluate('document.querySelectorAll("[data-injectra=\\"injectra.test.shadow\\"]").length'), 1);
  assert.equal(
    await evaluate('getComputedStyle(document.querySelector("[data-injectra=\\"injectra.test.shadow\\"]").shadowRoot.querySelector("#s-btn")).color'),
    "rgb(16, 185, 129)",
  );
  assert.equal(cli(["remove", ...flags, "--id", "injectra.test.shadow"]).status, "removed");
  assert.equal(await evaluate('document.querySelectorAll("[data-injectra=\\"injectra.test.shadow\\"]").length'), 0);

  // Real Chromium strict CSP (style-src 'self') verification:
  // 1) Default <style> silently blocked -> detected as PolicyBlocked (exit 4), 0 leftover nodes.
  // 2) Opt-in css_mode="adopted-stylesheet" succeeds and cleans up cleanly.
  const strictStyleUrl = new URL("/strict-style-csp", crossOriginSub.url).toString();
  cli(["eval", ...ttFlags, "--expression", `location.href = ${JSON.stringify(strictStyleUrl)}`]);
  for (let attempt = 0; attempt < 50; attempt++) {
    const current = cli(["targets", "--port", String(port)]);
    if (current.some(t => t.id === ttPage.id && t.title === "Injectra · Strict Style CSP")) break;
    await delay(100);
  }
  const styleBlockedManifest = resolve(run, "style-blocked.json");
  await writeFile(resolve(run, "style-csp.css"), "#csp-text { color: rgb(14, 165, 233); }");
  await writeFile(styleBlockedManifest, JSON.stringify({
    version: 1,
    id: "injectra.test.style.csp",
    css: "style-csp.css",
  }));
  const styleBlocked = cliMachine(["apply", ...ttFlags, "--bundle", styleBlockedManifest], 4);
  assert.equal(styleBlocked.ok, false);
  assert.equal(styleBlocked.error.kind, "PolicyBlocked");
  assert.equal(styleBlocked.error.certainty, "Executed");
  assert.equal(cli(["eval", ...ttFlags, "--expression", 'document.querySelectorAll("[data-injectra]").length']), 0);

  const adoptedManifest = resolve(run, "style-adopted.json");
  await writeFile(adoptedManifest, JSON.stringify({
    version: 1,
    id: "injectra.test.style.csp",
    css_mode: "adopted-stylesheet",
    css: "style-csp.css",
  }));
  assert.equal(cli(["apply", ...ttFlags, "--bundle", adoptedManifest]).status, "applied");
  assert.equal(
    cli(["eval", ...ttFlags, "--expression", 'getComputedStyle(document.querySelector("#csp-text")).color']),
    "rgb(14, 165, 233)",
  );
  assert.equal(cli(["remove", ...ttFlags, "--id", "injectra.test.style.csp"]).status, "removed");
  assert.equal(cli(["eval", ...ttFlags, "--expression", "document.adoptedStyleSheets.length"]), 0);

  // Real Chromium CDP `preload` across navigation, SIGINT/SIGTERM graceful unregister, and sub-frame rejection:
  const preload1Url = new URL("/preload-1", crossOriginSub.url).toString();
  const preload2Url = new URL("/preload-2", crossOriginSub.url).toString();
  cli(["eval", ...ttFlags, "--expression", `location.href = ${JSON.stringify(preload1Url)}`]);
  for (let attempt = 0; attempt < 50; attempt++) {
    const current = cli(["targets", "--port", String(port)]);
    if (current.some(t => t.id === ttPage.id && t.title === "Injectra · Preload 1")) break;
    await delay(100);
  }
  const preloadManifest = resolve(run, "cdp-preload.json");
  await writeFile(resolve(run, "cdp-preload.css"), '[data-injectra="injectra.test.cdp.preload"] { color: rgb(2, 132, 199); }');
  await writeFile(resolve(run, "cdp-preload.html"), '<span id="cdp-preload-badge">preloaded</span>');
  await writeFile(
    resolve(run, "cdp-preload.js"),
    'document.documentElement.dataset.cdpPreloadStage = document.querySelector("#preload-stage")?.textContent || "missing"; context.onCleanup(() => { delete document.documentElement.dataset.cdpPreloadStage; });',
  );
  await writeFile(preloadManifest, JSON.stringify({
    version: 1,
    id: "injectra.test.cdp.preload",
    css: "cdp-preload.css",
    html: "cdp-preload.html",
    js: "cdp-preload.js",
  }));

  const preloadSubErr = cliMachine(["preload", "--port", String(port), "--target", sameOriginSub.id, "--bundle", preloadManifest], 3);
  assert.equal(preloadSubErr.ok, false);
  assert.equal(preloadSubErr.error.kind, "Unsupported");
  assert.equal(preloadSubErr.error.certainty, "NotExecuted");

  const runPreloadWatch = async (signal, readyName, extraArgs = []) => {
    const readyFile = resolve(run, readyName);
    let out = "", err = "";
    const proc = spawn(binary, ["--machine", "preload", "--port", String(port), "--target", ttPage.id, "--bundle", preloadManifest, "--ready-file", readyFile, ...extraArgs], {
      stdio: ["ignore", "pipe", "pipe"],
    });
    proc.stdout.on("data", d => { out += d; });
    proc.stderr.on("data", d => { err += d; });
    const waitReady = async () => {
      for (let i = 0; i < 100; i++) {
        if (proc.exitCode !== null) throw Error(`preload exited early (${proc.exitCode}): ${out} ${err}`);
        try { await access(readyFile); return; } catch {}
        await delay(50);
      }
      throw Error(`preload ready_file timeout: ${out} ${err}`);
    };
    const stopAndCollect = async () => {
      proc.kill(signal);
      for (let i = 0; i < 60 && proc.exitCode === null; i++) await delay(100);
      assert.equal(proc.exitCode, 0, `preload ${signal} exit (${proc.exitCode}): ${out} ${err}`);
      return JSON.parse(out.trim());
    };
    return { proc, waitReady, stopAndCollect };
  };

  const p1 = await runPreloadWatch("SIGINT", "cdp-preload-1.ready", ["--remove-on-exit"]);
  try {
    await p1.waitReady();
    assert.equal(cli(["eval", ...ttFlags, "--expression", "document.documentElement.dataset.cdpPreloadStage"]), "stage-1");
    cli(["eval", ...ttFlags, "--expression", `location.href = ${JSON.stringify(preload2Url)}`]);
    let stage2 = null;
    for (let i = 0; i < 60; i++) {
      try {
        const res = cli(["eval", ...ttFlags, "--expression", '({ title: document.title, stage: document.documentElement.dataset.cdpPreloadStage ?? null, badge: document.querySelector("#cdp-preload-badge")?.textContent ?? null })']);
        if (res.title === "Injectra · Preload 2" && res.stage === "stage-2" && res.badge === "preloaded") {
          stage2 = res;
          break;
        }
      } catch {}
      await delay(100);
    }
    assert.ok(stage2, "CDP preload failed to auto-inject after navigation to /preload-2");
    const receipt1 = await p1.stopAndCollect();
    assert.equal(receipt1.ok, true);
    assert.ok(receipt1.data.navigations >= 1, `expected navigations >= 1: ${JSON.stringify(receipt1)}`);
    assert.equal(receipt1.data.removed_preload, true);
    assert.equal(receipt1.data.removed_current?.status, "removed");
  } finally {
    if (p1.proc.exitCode === null) p1.proc.kill("SIGKILL");
  }
  assert.deepEqual(cli(["list", ...ttFlags]), { bundles: [] });
  // Navigate back to /preload-1 and confirm removePreloadScript unregistered cleanly (no auto-reapply).
  cli(["eval", ...ttFlags, "--expression", `location.href = ${JSON.stringify(preload1Url)}`]);
  for (let i = 0; i < 50; i++) {
    const cur = cli(["targets", "--port", String(port)]);
    if (cur.some(t => t.id === ttPage.id && t.title === "Injectra · Preload 1")) break;
    await delay(100);
  }
  await delay(250);
  assert.equal(cli(["eval", ...ttFlags, "--expression", 'document.querySelectorAll("[data-injectra]").length']), 0, "unregistered preload must not re-inject on subsequent navigation");

  // Confirm SIGTERM graceful stop also unregisters preload cleanly on Unix.
  const p2 = await runPreloadWatch("SIGTERM", "cdp-preload-2.ready", ["--remove-on-exit"]);
  try {
    await p2.waitReady();
    const receipt2 = await p2.stopAndCollect();
    assert.equal(receipt2.ok, true);
    assert.equal(receipt2.data.removed_preload, true);
  } finally {
    if (p2.proc.exitCode === null) p2.proc.kill("SIGKILL");
  }

  // Zero-mutation runtime CDP dev: live save, css_mode/mount_mode toggle, reload rebind, clean SIGINT.
  const devDir = resolve(run, "runtime-dev-bundle");
  await mkdir(devDir, { recursive: true });
  const devManifest = resolve(devDir, "manifest.json");
  await writeFile(resolve(devDir, "dev.css"), "[data-rdev] { color: rgb(11, 22, 33); }");
  await writeFile(resolve(devDir, "dev.html"), "<span data-rdev>rdev-v1</span>");
  await writeFile(resolve(devDir, "dev.js"), 'window.__rdev_runs = (window.__rdev_runs || 0) + 1;');
  await writeFile(devManifest, JSON.stringify({ version: 1, id: "injectra.test.runtime.dev", css: "dev.css", html: "dev.html", js: "dev.js" }));
  const devEvents = [];
  let devStderr = "", devBuf = "";
  const devProc = spawn(binary, ["dev", "--port", String(port), "--target", page.id, "--bundle", devManifest, "--reapply-on-reload"], {
    env: { ...process.env, INJECTRA_CACHE_DIR: resolve(run, "dev-cache") },
    stdio: ["ignore", "pipe", "pipe"],
  });
  devProc.stdout.on("data", b => {
    devBuf += b;
    let idx;
    while ((idx = devBuf.indexOf("\n")) >= 0) {
      try { devEvents.push(JSON.parse(devBuf.slice(0, idx))); } catch {}
      devBuf = devBuf.slice(idx + 1);
    }
  });
  devProc.stderr.on("data", b => { devStderr += b; });
  const waitDev = async (pred, label) => {
    for (let i = 0; i < 150; i++) {
      const hit = devEvents.find(pred);
      if (hit) return hit;
      if (devProc.exitCode !== null) throw Error(`runtime dev (${label}) exited ${devProc.exitCode}: ${devStderr}`);
      await delay(100);
    }
    throw Error(`runtime dev timeout (${label}): ${JSON.stringify(devEvents)} ${devStderr}`);
  };
  try {
    const ready = await waitDev(e => e.event === "dev-ready", "ready");
    assert.equal(ready.mode, "runtime");
    assert.equal(ready.backend, "cdp");
    assert.ok(String(ready.state_dir).includes("runtime-dev"));
    const ex1 = await waitDev(e => e.event === "execution", "initial");
    assert.equal(ex1.certainty, "Executed");
    assert.equal(ex1.error, null);
    assert.equal(await evaluate('document.querySelector("[data-rdev]")?.textContent'), "rdev-v1");
    // Toggle css_mode + mount_mode (without changing JS/CSS/HTML filenames) to prove Stage 0 hash fix live.
    await writeFile(devManifest, JSON.stringify({ version: 1, id: "injectra.test.runtime.dev", css: "dev.css", html: "dev.html", js: "dev.js", css_mode: "adopted-stylesheet", mount_mode: "shadow" }));
    const ex2 = await waitDev(e => e.event === "execution" && e.version !== ex1.version, "mode-toggle");
    assert.equal(ex2.certainty, "Executed");
    assert.equal(ex2.error, null);
    assert.equal(await evaluate('document.querySelector("[data-injectra]")?.shadowRoot?.querySelector("[data-rdev]")?.textContent'), "rdev-v1");
    // Trigger page reload and prove opt-in --reapply-on-reload detects bundle wipe and re-applies cleanly.
    await evaluate("setTimeout(() => location.reload(), 50)");
    await waitDev(e => e.event === "target-rebound", "rebound");
    const ex3 = await waitDev(e => e.event === "execution" && e.request_id !== ex1.request_id && e.request_id !== ex2.request_id, "reapply-after-reload");
    assert.equal(ex3.certainty, "Executed");
    assert.equal(ex3.error, null);
    assert.equal(await evaluate('document.querySelector("[data-injectra]")?.shadowRoot?.querySelector("[data-rdev]")?.textContent'), "rdev-v1");
  } finally {
    if (devProc.exitCode === null) {
      devProc.kill("SIGINT");
      for (let i = 0; i < 50 && devProc.exitCode === null; i++) await delay(100);
    }
    assert.equal(devProc.exitCode, 0, `runtime dev SIGINT exit: ${devStderr}`);
  }
  assert.equal(cli(["remove", ...flags, "--id", "injectra.test.runtime.dev"]).status, "removed");

  const appPath = resolve(electron, "../../..");
  const plan = cli(["launch-plan", "--app", appPath, "--port", String(port)]);
  assert.equal(plan.executable, electron);
  assert.deepEqual(Object.keys(plan).sort(), ["arguments", "executable", "note"]);
  assert.deepEqual(plan.arguments, [`--remote-debugging-port=${port}`, "--remote-debugging-address=127.0.0.1"]);

  const inspected = cli(["inspect-app", "--app", appPath, "--port", String(port)]);
  assert.equal(inspected.host_family, "electron");
  assert.equal(inspected.engine, "chromium");
  assert.equal(inspected.routes.find(r => r.route === "cdp")?.supported, true);
  assert.equal(inspected.routes.find(r => r.route === "electron-gadget")?.supported, false);
  assert.equal(inspected.launch_plan?.executable, electron);

  const dummyApp = resolve(run, "DummyNative.app");
  await mkdir(resolve(dummyApp, "Contents/MacOS"), { recursive: true });
  await copyFile("/usr/bin/true", resolve(dummyApp, "Contents/MacOS/DummyNative"));
  await writeFile(
    resolve(dummyApp, "Contents/Info.plist"),
    '<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd"><plist version="1.0"><dict><key>CFBundleExecutable</key><string>DummyNative</string><key>CFBundleIdentifier</key><string>io.injectra.dummy.native</string></dict></plist>',
  );
  const unsupported = cliMachine(["inspect-app", "--app", dummyApp], 3);
  assert.equal(unsupported.ok, false);
  assert.equal(unsupported.error.kind, "Unsupported");
  assert.equal(unsupported.error.certainty, "NotExecuted");

  const version = await fetch(`http://127.0.0.1:${port}/json/version`).then(r => r.json());
  const evidence = { passed: true, platform: process.platform, arch: process.arch, electron: requireTool("electron/package.json").version,
    browser: version.Browser, webviewParentId: wvGuest.context.parent_id ?? null, checks: ["discovery", "CSS computed style", "HTML mount", "JS interaction", "replace without duplicates", "cleanup", "absent removal", "missing target rejection", "script failure cleanup", "macOS launch plan", "bundle list", "page eval", "machine contract", "inspect-app", "Trusted Types PolicyBlocked separation", "Trusted Types declarative DOM mount", "nested same-origin iframe", "nested cross-origin OOPIF", "Electron <webview> GuestView isolation", "opt-in shadow + adopted-stylesheet", "strict style-src PolicyBlocked detection & adopted-stylesheet bypass", "CDP preload across navigation + SIGINT/SIGTERM unregister + sub-frame Unsupported", "zero-mutation runtime CDP dev"] };
  await writeFile(resolve(run, "result.json"), JSON.stringify(evidence, null, 2));
  console.log(JSON.stringify({ ...evidence, evidenceDirectory: run }, null, 2));
} finally {
  socket?.close();
  if (child.exitCode === null) child.kill("SIGTERM");
  await Promise.race([exited, delay(5000)]);
  if (child.exitCode === null && child.signalCode === null) {
    child.kill("SIGKILL"); // Only the fixture process spawned by this script.
    await exited;
  }
  await writeFile(resolve(run, "electron.log"), log);
}
