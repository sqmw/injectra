// A validation-only worker. The request cannot supply a command, arguments or arbitrary environment.
import assert from "node:assert/strict";
import { spawn, execFileSync } from "node:child_process";
import { openSync, closeSync } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { root } from "./test-env.mjs";

const suites = new Map([["gecko", "windows-gecko.mjs"], ["recipe", "recipe-smoke.mjs"]]);

export function validateDesktopRequest(request, run, identity) {
  assert.equal(request.schema, 1);
  assert.deepEqual(Object.keys(request).sort(), ["cache", "nonce", "schema", "sessionId", "sid", "suite", "target"]);
  assert.match(request.nonce, /^[a-f0-9]{32}$/);
  assert.ok(suites.has(request.suite), "Unknown validation suite");
  assert.equal(resolve(run), resolve(request.cache, "desktop-runs", request.suite + "-" + request.nonce));
  assert.ok(Number.isInteger(identity.sessionId) && identity.sessionId > 0);
  assert.equal(request.sessionId, identity.sessionId, "Unexpected desktop session");
  assert.ok(identity.sid && request.sid === identity.sid, "Unexpected desktop user");
  assert.equal(identity.elevated, false, "Expected limited desktop permissions");
  return join(root, "scripts", suites.get(request.suite));
}

export function desktopIdentity(processRow, userRow, groups, pid) {
  const columns = [...processRow.matchAll(/"((?:[^"]|"")*)"/g)].map(match => match[1].replaceAll('""', '"'));
  assert.equal(columns[1], String(pid), "Worker process identity missing from tasklist");
  const sid = userRow.match(/"(S-1-[0-9-]+)"/)?.[1];
  assert.ok(sid && /"S-1-16-\d+"/.test(groups), "Missing account or integrity level");
  return { sid, sessionId: Number(columns[3]), elevated: !/"S-1-16-8192"/.test(groups) };
}

async function runSuite(file) {
  assert.equal(process.platform, "win32");
  const request = JSON.parse(await readFile(file, "utf8"));
  const run = dirname(file);
  const query = (tool, ...args) => execFileSync(join(process.env.SystemRoot, "System32", tool),
    [...args, "/FO", "CSV", "/NH"], { encoding: "utf8", windowsHide: true, timeout: 10000 });
  const identity = desktopIdentity(query("tasklist.exe", "/FI", "PID eq " + process.pid),
    query("whoami.exe", "/USER"), query("whoami.exe", "/GROUPS"), process.pid);
  const script = validateDesktopRequest(request, run, identity);
  const result = { ...identity, schema: 1, nonce: request.nonce, suite: request.suite,
    state: "running", workerPid: process.pid, started: new Date().toISOString() };
  const save = () => writeFile(join(run, "worker-result.json"), JSON.stringify(result, null, 2));
  await save();
  const out = openSync(join(run, "stdout.log"), "wx");
  const err = openSync(join(run, "stderr.log"), "wx");
  try {
    const child = spawn(process.execPath, [script], { cwd: root, windowsHide: true,
      env: { ...process.env, INJECTRA_CACHE_DIR: request.cache, CARGO_TARGET_DIR: request.target },
      stdio: ["ignore", out, err] });
    result.commandPid = child.pid;
    const status = new Promise((success, failure) => {
      child.once("error", failure);
      child.once("exit", (code, signal) => success({ code, signal }));
    });
    Object.assign(result, await status);
  } catch (error) {
    Object.assign(result, { code: 1, failure: String(error) });
  } finally {
    closeSync(out); closeSync(err);
    Object.assign(result, { state: "completed", finished: new Date().toISOString() });
    await save();
  }
  process.exitCode = result.code === 0 ? 0 : 1;
}

if (import.meta.main) await runSuite(process.argv[2]);
