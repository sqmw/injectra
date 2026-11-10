// Platform-specific test host ownership; shared Gecko contracts stay unchanged.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { mkdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { root, cache } from "./test-env.mjs";

export async function geckoHost(name) {
  assert(["darwin", "win32"].includes(process.platform), "Gecko test host platform unsupported");
  const windows = process.platform === "win32";
  if (windows) assert.equal(process.arch, "x64");
  const pinned = JSON.parse(await readFile(join(root, "tests/gecko", name + (windows ? "-win32" : "") + ".json"), "utf8"));
  const directory = join(cache, "gecko-tests", name, pinned.version);
  const receipt = JSON.parse(await readFile(join(directory, "verified.json"), "utf8"));
  assert.equal(receipt.sha512, pinned.sha512);
  assert.equal(receipt.version, pinned.version);
  const app = windows ? join(directory, "distribution/core") :
    name === "firefox" ? join(directory, "distribution/Firefox.app") : receipt.app;
  const executable = windows ? join(app, name + ".exe") : join(app, "Contents/MacOS", name);
  if (windows) {
    assert.equal(receipt.platform, "win32-x64");
    assert.equal(receipt.executable, executable);
    assert.equal(receipt.signature, "Valid");
    assert.equal(createHash("sha512").update(await readFile(executable)).digest("hex"), receipt.executableSha512);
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

export function verifyGeckoProcess(child, browserPid, executable) {
  assert(Number.isInteger(browserPid) && browserPid > 0);
  if (process.platform !== "win32") {
    assert.equal(browserPid, child.pid);
    return { pid: browserPid, rootPid: child.pid };
  }
  const python = process.env.INJECTRA_FRIDA_PYTHON;
  assert(python, "Owned process verification requires the configured test Python");
  return JSON.parse(execFileSync(python, ["-B", join(root, "tests/windows/process-identity.py"),
    String(child.pid), String(browserPid), executable], { encoding: "utf8", windowsHide: true }));
}

export function stopGeckoProcess(child) {
  if (process.platform === "win32") {
    // The retained ChildProcess is still alive; never kill by image name or a persisted PID.
    execFileSync(join(process.env.SystemRoot, "System32/taskkill.exe"),
      ["/PID", String(child.pid), "/T", "/F"], { windowsHide: true, stdio: "pipe" });
  } else child.kill("SIGTERM");
}

export function remainingGeckoProcesses(executable) {
  if (process.platform !== "win32") return [];
  return JSON.parse(execFileSync(process.env.INJECTRA_FRIDA_PYTHON,
    ["-B", join(root, "tests/windows/process-identity.py"), "--remaining", executable],
    { encoding: "utf8", windowsHide: true }));
}
