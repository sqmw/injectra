// CI and local Windows/macOS parity. All installed tools and build outputs
// live in a new directory per run. No user application or real host is used.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { resolve } from "node:path";
import { root } from "./test-env.mjs";

const scratch = mkdtempSync(resolve(tmpdir(), "injectra-contracts-"));
const env = {
  ...process.env,
  INJECTRA_CACHE_DIR: scratch,
  INJECTRA_WIN_TEST_TOOLS: resolve(scratch, "windows-test-tools"),
  CARGO_TARGET_DIR: resolve(scratch, "cargo-target"),
  CARGO_BUILD_JOBS: process.env.CARGO_BUILD_JOBS || "2",
  ELECTRON_SKIP_BINARY_DOWNLOAD: "1",
};
delete env.NODE_PATH;
const node = process.execPath;

function run(command, args, capture = false) {
  if (!capture) console.log("+", command, ...args);
  const result = spawnSync(command, args, {
    cwd: root, env, encoding: "utf8", stdio: capture ? "pipe" : "inherit",
  });
  if (result.error) throw result.error;
  if (result.status !== 0) throw Error([command, ...args, result.stderr || result.signal || result.status].join(" "));
  return result.stdout?.trim();
}

function expectMissing(test, name, overrides) {
  const result = spawnSync(node, ["--test", test], {
    cwd: root, env: { ...env, ...overrides }, encoding: "utf8",
  });
  if (result.error) throw result.error;
  const output = result.stdout + result.stderr;
  assert.ok(result.status > 0 && output.includes("Cannot find module '" + name + "'"),
    "Expected a missing " + name + " error in " + test + "\n" + output);
  console.log("Negative control OK:", test, "requires", name);
}

console.log("Clean workspace:", scratch);
const versions = Object.fromEntries(run("python", ["-B", "scripts/ci-versions.py"], true)
  .split(/\r?\n/).map(row => row.split("=")));
assert.equal(process.versions.node, versions.node, "Node version differs from mise.toml");
for (const cmd of ["rustc", "cargo"]) {
  const actual = run(cmd, ["--version"], true);
  console.log(actual);
  assert.equal(actual.split(" ")[1], versions.rust, cmd + " version differs from mise.toml");
}
console.log("Node", process.versions.node);
run("python", ["--version"]);
for (const file of ["Cargo.lock", "tests/package-lock.json", "crates/preparation/tools/package-lock.json"]) {
  console.log(file, "sha256", createHash("sha256").update(readFileSync(resolve(root, file))).digest("hex"));
}

const suite = [
  "tests/runtime.test.mjs",
  "tests/webkit/host-contract.test.mjs",
  "tests/gecko/parsed-html.test.mjs",
  "crates/bootstrap/tests/evaluation.test.cjs",
];
const windows = readdirSync(resolve(root, "tests/windows"))
  .filter(name => name.endsWith(".test.mjs")).sort();
for (const name of ["append-asar", "cef-init", "copy-tree", "pe-integrity"]) {
  assert.ok(windows.includes(name + ".test.mjs"), "Missing Windows test: " + name);
}
suite.push(...windows.map(name => "tests/windows/" + name));
for (const file of suite) assert.ok(statSync(resolve(root, file)).isFile(), file);
console.log("Node test files:", suite.length, suite);

run(node, ["scripts/setup-tests.mjs", "--with-windows"]);
// Only mask one package source at a time. Never remove a working install.
const empty = resolve(scratch, "empty");
mkdirSync(empty);
for (const file of ["tests/runtime.test.mjs", "tests/gecko/parsed-html.test.mjs"]) {
  expectMissing(file, "jsdom", { INJECTRA_CACHE_DIR: empty });
}
expectMissing("tests/windows/pe-integrity.test.mjs", "resedit", { INJECTRA_WIN_TEST_TOOLS: empty });
run(node, ["--test", ...suite]);
run("python", ["-B", "-m", "unittest", "discover", "-s", "tests/windows", "-p", "test_validation.py"]);
run("python", ["-B", "-m", "unittest", "tests.frida.test_webview2_route", "tests.frida.test_request_runner", "tests.frida.test_v8_attach"]);
run("cargo", ["fmt", "--all", "--", "--check"]);
run("cargo", ["build", "--workspace", "--locked"]);
run("cargo", ["clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"]);
run("cargo", ["test", "--workspace", "--locked"]);
run(node, ["scripts/check-architecture.mjs"]);
run(node, ["--test", "tests/architecture/strategies.test.mjs"]);
run(node, ["scripts/check-docs.mjs"]);
console.log("Workspace contracts passed:", process.platform, process.arch);
