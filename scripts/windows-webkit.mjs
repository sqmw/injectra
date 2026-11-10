// Test-only Windows WebKit port, never the product's macOS WKWebView backend.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { createServer } from "node:http";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { root, cache } from "./test-env.mjs";
import { verifyRuntime } from "../tests/gecko/runtime-checks.mjs";
assert.equal(process.platform, "win32");
const tools = join(cache, "webkit-port-tools");
const receipt = JSON.parse(await readFile(join(tools, "verified.json"), "utf8"));
const pin = JSON.parse(await readFile(join(root, "tests/webkit-port/package.json"), "utf8"));
assert.equal(receipt.version, pin.dependencies.playwright);
process.env.PLAYWRIGHT_BROWSERS_PATH = join(cache, "webkit-port-browsers");
const require = createRequire(join(tools, "package.json"));
const { webkit } = require("playwright");
assert.equal(require("playwright/package.json").version, receipt.version);
assert.equal(webkit.executablePath(), receipt.executable);
await mkdir(join(cache, "runs"), { recursive: true });
const run = await mkdtemp(join(cache, "runs/windows-webkit-"));
const result = { passed: false, host: "Playwright WebKit Windows port", productBackend: false,
  platform: process.platform, arch: process.arch, run, tool: receipt, checks: [] };
const runtime = await readFile(join(root, "web/runtime.js"), "utf8");
const http = createServer((request, response) => {
  response.writeHead(200, { "Content-Type": "text/html; charset=utf-8", "Cache-Control": "no-store" });
  response.end("<!doctype html><title>Injectra WebKit port</title><h1>Owned WebKit fixture</h1>");
});
http.listen(0, "127.0.0.1"); await once(http, "listening");
const origin = "http://127.0.0.1:" + http.address().port;
let ownedServer, browser, ownedProcess;
const check = async (name, action) => {
  await action(); result.checks.push(name); console.log("PASS " + name);
};
try {
  ownedServer = await webkit.launchServer({ headless: false, timeout: 45000, host: "127.0.0.1" });
  ownedProcess = ownedServer.process();
  result.pid = ownedProcess.pid;
  await writeFile(join(run, "owner.json"), JSON.stringify({ pid: ownedProcess.pid, executable: webkit.executablePath() }));
  browser = await webkit.connect(ownedServer.wsEndpoint());
  result.browserVersion = browser.version();
  const context = await browser.newContext({ viewport: { width: 1100, height: 760 } });
  const main = await context.newPage(), other = await context.newPage();
  await main.goto(origin + "/main"); await other.goto(origin + "/other");
  await check("WebKit identity and two independent page targets", async () => {
    result.userAgent = await main.evaluate("navigator.userAgent");
    assert(result.userAgent.includes("AppleWebKit/") && !/Chrome|Chromium|Firefox/.test(result.userAgent));
    assert.equal(context.pages().length, 2);
    assert.equal(main.url(), origin + "/main"); assert.equal(other.url(), origin + "/other");
  });
  await verifyRuntime({
    evaluate: source => main.evaluate(source), other: source => other.evaluate(source), runtime,
    id: "injectra.windows.webkit", check,
    screenshot: async () => {
      const png = await main.screenshot();
      assert.equal(png.subarray(0, 8).toString("hex"), "89504e470d0a1a0a");
      await writeFile(join(run, "applied.png"), png);
    },
  });
  await check("navigation invalidates old page handles", async () => {
    const old = await main.evaluateHandle("document.documentElement");
    await main.goto(origin + "/navigated");
    await assert.rejects(old.evaluate(node => node.tagName));
    await old.dispose();
    assert.equal(await main.evaluate("document.querySelectorAll('[data-injectra]').length"), 0);
  });
  await check("closed page rejects execution", async () => {
    await other.close();
    await assert.rejects(other.evaluate("(globalThis.wrongTarget=true)"));
    assert.equal(await main.evaluate("globalThis.wrongTarget??null"), null);
  });
  await context.close();
  result.passed = true;
} catch (error) {
  result.failure = { message: error.message, stack: error.stack };
} finally {
  try {
    await browser?.close();
    await ownedServer?.close();
    result.ownedProcessExited = !ownedProcess || ownedProcess.exitCode !== null || ownedProcess.signalCode !== null;
    if (!result.ownedProcessExited) throw new Error("Owned WebKit process exit unconfirmed");
  } catch (error) { result.passed = false; result.cleanupFailure = error.message; }
  await new Promise(resolve => http.close(resolve));
  await writeFile(join(run, "result.json"), JSON.stringify(result, null, 2));
}
console.log(JSON.stringify(result));
if (!result.passed) process.exitCode = 1;
