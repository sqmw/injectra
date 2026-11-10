// Official Playwright WebKit test port; separate from the macOS WKWebView backend.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";
import { copyFile, mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { root, cache, npmInvocation } from "./test-env.mjs";
assert.equal(process.platform, "win32");
assert.equal(process.arch, "x64");
const directory = join(cache, "webkit-port-tools");
const browsers = join(cache, "webkit-port-browsers");
await mkdir(directory, { recursive: true });
for (const name of ["package.json", "package-lock.json"])
  await copyFile(join(root, "tests/webkit-port", name), join(directory, name));
const env = { ...process.env, PLAYWRIGHT_BROWSERS_PATH: browsers, PLAYWRIGHT_SKIP_BROWSER_GC: "1" };
const run = (command, args) => {
  const result = spawnSync(command, args, { env, stdio: "inherit", windowsHide: true });
  if (result.error) throw result.error;
  assert.equal(result.status, 0, "WebKit test tool preparation failed");
};
run(npmInvocation.command, [...npmInvocation.args, "ci", "--prefix", directory, "--ignore-scripts", "--no-audit", "--no-fund"]);
run(process.execPath, [join(directory, "node_modules/playwright/cli.js"), "install", "webkit"]);
process.env.PLAYWRIGHT_BROWSERS_PATH = browsers;
const require = createRequire(join(directory, "package.json"));
const playwright = require("playwright");
const version = require("playwright/package.json").version;
const descriptors = JSON.parse(await readFile(join(directory, "node_modules/playwright-core/browsers.json"), "utf8"));
await writeFile(join(directory, "verified.json"), JSON.stringify({
  version, platform: process.platform, arch: process.arch,
  webkit: descriptors.browsers.find(item => item.name === "webkit"),
  executable: playwright.webkit.executablePath(), browsers,
}, null, 2));
console.log("Prepared official Playwright WebKit " + version);
