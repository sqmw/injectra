import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { root, cache } from "./test-env.mjs";
assert.equal(process.platform, "win32");
await mkdir(join(cache, "runs"), { recursive: true });
const run = await mkdtemp(join(cache, "runs/windows-gecko-suite-"));
const results = [];
for (const [name, args] of [
  ["firefox", ["scripts/gecko-smoke.mjs"]],
  ["thunderbird-parsed-html-v2", ["scripts/thunderbird-smoke.mjs", "--parsed-html"]],
]) {
  const child = spawn(process.execPath, args, { cwd: root, stdio: "inherit", windowsHide: true });
  const status = await new Promise(resolve => {
    child.once("error", error => resolve({ code: 1, failure: String(error) }));
    child.once("exit", (code, signal) => resolve({ code, signal }));
  });
  results.push({ name, ...status });
}
const report = { platform: process.platform, run, results, passed: results.every(item => item.code === 0) };
await writeFile(join(run, "result.json"), JSON.stringify(report, null, 2));
console.log(JSON.stringify(report));
if (!report.passed) process.exitCode = 1;
