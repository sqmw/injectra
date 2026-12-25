// Platform-specific test host ownership; shared Gecko contracts stay unchanged.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { mkdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { closeOwnedWindow, remainingGeckoProcesses, verifySpawnedGecko } from "./windows-process.mjs";
import { root, cache } from "./test-env.mjs";

export async function geckoHost(name) {
  assert(["darwin", "win32"].includes(process.platform), "Gecko test host platform unsupported");
  const windows = process.platform === "win32";
  if (windows) assert.equal(process.arch, "x64");
  const pinned = JSON.parse(await readFile(join(root, "tests/gecko", name + (windows ? "-win32" : "") + ".json"), "utf8"));
  const directory = join(cache, "gecko-tests", name, pinned.version, windows ? pinned.platform : "");
  const receipt = JSON.parse(await readFile(join(directory, "verified.json"), "utf8"));
  assert.equal(receipt.sha512, pinned.sha512);
  assert.equal(receipt.version, pinned.version);
  const app = windows ? join(directory, "distribution/core") :
    name === "firefox" ? join(directory, "distribution/Firefox.app") : receipt.app;
  const executable = windows ? join(app, name + ".exe") : join(app, "Contents/MacOS", name);
  if (windows) {
    assert.equal(receipt.source, pinned.url);
    assert.equal(receipt.platform, "win32-x64");
    assert.equal(receipt.executable, executable);
    assert.equal(receipt.signature, "Valid");
    assert.equal(createHash("sha512").update(await readFile(executable)).digest("hex"), receipt.executableSha512);
    assert.deepEqual(remainingGeckoProcesses(executable), [], "Test distribution already active or identity unavailable");
  } else {
    assert.equal(receipt.app, app);
    execFileSync("/usr/bin/codesign", ["--verify", "--deep", "--strict", app]);
  }
  return { pinned, receipt, app, executable };
}

export async function geckoEnvironment(home) {
  if (process.platform === "win32") {
    const roaming = join(home, "AppData/Roaming"), local = join(home, "AppData/Local");
    await mkdir(roaming, { recursive: true }); await mkdir(local, { recursive: true });
    return { ...process.env, HOME: home, USERPROFILE: home, APPDATA: roaming, LOCALAPPDATA: local };
  }
  await mkdir(join(home, "Library/Application Support"), { recursive: true });
  return { ...process.env, HOME: home, CFFIXED_USER_HOME: home };
}

export function verifyGeckoProcess(child, pid, executable) {
  if (process.platform === "win32") return verifySpawnedGecko(child, pid, executable);
  assert.equal(pid, child.pid);
  return { pid, rootPid: child.pid };
}

export function stopGeckoProcess(child, identity, executable) {
  if (process.platform === "win32") return closeOwnedWindow(identity, executable);
  return child.kill("SIGTERM");
}

export { remainingGeckoProcesses };
