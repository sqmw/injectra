// Runs one test command in the logged-on desktop. No shell expansion or broad process cleanup.
import { readFile, writeFile } from "node:fs/promises";
import { openSync, closeSync } from "node:fs";
import { spawn, execFileSync } from "node:child_process";
import { join } from "node:path";
import assert from "node:assert/strict";
const request = JSON.parse(await readFile(process.argv[2], "utf8"));
assert.equal(process.platform, "win32");
assert.equal(request.schema, 1);
assert(Array.isArray(request.arguments));
// Query the native process table without requiring a second script interpreter.
const tasklist = join(process.env.SystemRoot, "System32", "tasklist.exe");
const processRow = execFileSync(tasklist, ["/FI", "PID eq " + process.pid, "/FO", "CSV", "/NH"],
  { encoding: "utf8", windowsHide: true }).trim();
const columns = [...processRow.matchAll(/"((?:[^"]|"")*)"/g)].map(match => match[1].replaceAll('""', '"'));
assert.equal(columns[1], String(process.pid), "Worker process identity missing from tasklist");
const sessionId = Number(columns[3]);
assert(Number.isInteger(sessionId), "Worker desktop session missing from tasklist");
if (!sessionId) throw new Error("Interactive desktop test must not run in Session 0");
const report = { schema: 1, nonce: request.nonce, state: "running", workerPid: process.pid,
  sessionId, source: request.source, started: new Date().toISOString() };
const resultFile = join(request.run, "worker-result.json");
await writeFile(resultFile, JSON.stringify(report, null, 2));
const out = openSync(join(request.run, "stdout.log"), "w");
const err = openSync(join(request.run, "stderr.log"), "w");
try {
  const child = spawn(request.executable, request.arguments, { cwd: request.source,
    env: { ...process.env, ...request.environment }, windowsHide: true,
    stdio: ["ignore", out, err] });
  report.commandPid = child.pid;
  await writeFile(resultFile, JSON.stringify(report, null, 2));
  const status = await new Promise((resolve, reject) => {
    child.once("error", reject);
    child.once("exit", (code, signal) => resolve({ code, signal }));
  });
  Object.assign(report, status, { state: "completed", finished: new Date().toISOString() });
} catch (error) {
  Object.assign(report, { state: "completed", code: 1, failure: String(error), finished: new Date().toISOString() });
} finally {
  closeSync(out); closeSync(err);
  await writeFile(resultFile, JSON.stringify(report, null, 2));
}
process.exitCode = report.code === 0 ? 0 : 1;
