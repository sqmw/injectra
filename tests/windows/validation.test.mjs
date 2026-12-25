import test from "node:test";
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { verifyChain } from "../../scripts/windows-process.mjs";
import { desktopIdentity, validateDesktopRequest } from "../../scripts/windows-worker.mjs";

const exe = "C:/QA/browser.exe";
const owner = { pid: 10, sessionId: 3, startedMs: 100, exe };
const root = { pid: 10, exe, session: 3, started: 100 };
const helper = { pid: 11, parent: 10, session: 3, started: 110 };
const target = { pid: 12, parent: 11, session: 3, started: 120, exe: "c:/qa/browser.EXE" };

test("protocol owner can be the launcher or its verified multi-level descendant", () => {
  assert.deepEqual(verifyChain(owner, 10, [root]).chain, [10]);
  assert.deepEqual(verifyChain(owner, 12, [target, helper, root]).chain, [12, 11, 10]);
});

test("same image alone, stale PID, missing ancestor, loop or different session cannot prove ownership", () => {
  for (const rows of [[target, root], [target, helper], [{...target, parent: 8}, helper, root],
    [{...target, exe: "C:/other/browser.exe"}, helper, root],
    [target, {...helper, session: 1}, root], [target, {...helper, parent: 12}, root],
    [target, {...helper, started: 125}, root], [target, helper, {...root, started: 99}]]) {
    assert.throws(() => verifyChain(owner, 12, rows));
  }
  assert.throws(() => verifyChain({...owner, sessionId: 0}, 10, [{...root, session: 0}]));
});

const request = { schema: 1, nonce: '1'.repeat(32), suite: 'gecko', sessionId: 3,
  sid: "S-1-5-21-1", cache: resolve("qa"), target: resolve("build") };
const run = resolve(request.cache, "desktop-runs", "gecko-" + request.nonce);
const identity = desktopIdentity('"node.exe","25","Console","3","1,500 K"',
  '"qa","S-1-5-21-1"', '"Medium","Label","S-1-16-8192",""', 25);

test("desktop worker requires the right run, SID, limited integrity and interactive session", () => {
  assert.equal(validateDesktopRequest(request, run, identity), resolve("scripts/windows-gecko.mjs"));
  for (const patch of [{sid: "other"}, {sessionId: 0}, {sessionId: 4}, {elevated: true}]) {
    assert.throws(() => validateDesktopRequest(request, run, {...identity, ...patch}));
  }
  for (const patch of [{nonce: 'a'.repeat(32)}, {suite: 'other'}, {executable: 'other'}, {arguments: []}]) {
    assert.throws(() => validateDesktopRequest({...request, ...patch}, run, identity));
  }
  assert.throws(() => desktopIdentity('"node.exe","24","Console","3"', "", "", 25));
  assert.throws(() => desktopIdentity('"node.exe","25","Console","3"', '"qa","S-1-5-21-1"', "", 25));
});

test("Windows PowerShell parses the validation entry points without executing them",
  { skip: process.platform !== "win32" }, async () => {
    const { execFileSync } = await import("node:child_process");
    execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command",
      "foreach($f in @('windows-env.ps1','windows-desktop.ps1','setup-gecko-windows.ps1')){" +
      "$errors=$null;$tokens=$null;" +
      "[void][System.Management.Automation.Language.Parser]::ParseFile((Resolve-Path ('scripts/'+$f)).Path,[ref]$tokens,[ref]$errors);" +
      "if($errors.Count){throw ($errors | Out-String)}}"]);
  });
