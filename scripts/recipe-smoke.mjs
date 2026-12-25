import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { closeSync, openSync, readFileSync } from "node:fs";
import { cp, mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { checkFingerprint } from "../tests/electron/recipe-fingerprint.mjs";
import { checkFailures, control } from "../tests/electron/recipe-lifecycle.mjs";
import { binary, cache, requireTool, root } from "./test-env.mjs";
import { createCliRunner } from "./lib/cli-smoke.mjs";

if (!["darwin","win32"].includes(process.platform)) throw Error("Recipe smoke requires macOS or Windows");
await mkdir(resolve(cache, "runs"), { recursive: true });
const run = await mkdtemp(resolve(cache, "runs", "recipe-"));

const electron = requireTool("electron");
const mac = process.platform === "darwin";
const copy = resolve(run, mac ? "Electron.app" : "electron-dist");
await cp(mac ? resolve(electron, "../../..") : dirname(electron), copy,
  {recursive:true,verbatimSymlinks:true});
const appPath = mac ? copy : resolve(copy, "electron.exe");
const fixtureMain = resolve(root, "tests/electron/main.cjs");
const baseEnv = { ...process.env, INJECTRA_FIXTURE_PROFILE: resolve(run, "profile") };
delete baseEnv.ELECTRON_RUN_AS_NODE;
delete baseEnv.INJECTRA_FIXTURE_PORT;

// A long-lived Windows child can keep the caller's pipe open past CLI
// exit. Keep the exact stdout/stderr and wait for the CLI process itself.
let invocation = 0;
function invoke(args, env) {
  const options = { encoding: "utf8", timeout: 30000, env };
  if (mac || !args.includes("run")) return spawnSync(binary, args, options);
  const prefix = resolve(run, "command-" + (++invocation));
  const out = openSync(prefix + ".out", "wx");
  const err = openSync(prefix + ".err", "wx");
  try {
    const result = spawnSync(binary, args, { ...options, stdio: ["ignore", out, err] });
    result.stdout = readFileSync(prefix + ".out", "utf8");
    result.stderr = readFileSync(prefix + ".err", "utf8");
    return result;
  } finally {
    closeSync(out);
    closeSync(err);
  }
}

const { cli, cliMachine } = createCliRunner({ binary, defaultEnv: baseEnv, invoke });

const owned = control(run,"multi",baseEnv);

try {
  // 1. inspect-app exposes host_fingerprint.summary_hash and exe_digest.sha256.
  const inspected = cli(["inspect-app", "--app", appPath]);
  assert.equal(inspected.host_family, "electron");
  assert.equal(inspected.engine, "chromium");
  assert.match(inspected.host_fingerprint?.summary_hash ?? "", /^[0-9a-f]{64}$/);
  assert.match(inspected.exe_digest?.sha256 ?? "", /^[0-9a-f]{64}$/);

  // 2. recipe compile creates stateless HostRecipe v1 without pid/port/target_id.
  const sandboxRecipePath = resolve(run, "sandbox.host-recipe.json");
  cli([
    "recipe",
    "compile",
    "--app",
    appPath,
    "--route",
    "cdp",
    "--data-mode",
    "isolated-sandbox",
    "--user-data-dir",
    resolve(run, "sandbox-user-data"),
    "--arg",
    fixtureMain,
    "--output",
    sandboxRecipePath,
  ]);
  const rawRecipeText = await readFile(sandboxRecipePath, "utf8");
  const rawRecipe = JSON.parse(rawRecipeText);
  assert.equal(rawRecipe.schema_version, 1);
  assert.equal("pid" in rawRecipe || "port" in rawRecipe || "target_id" in rawRecipe, false);
  assert.equal("port" in rawRecipe.acquire || "pid" in rawRecipe.acquire, false);

  // 3. recipe verify hits L1 fast-hit without re-scanning inspect-app.
  const verifyL1 = cli(["recipe", "verify", "--host", sandboxRecipePath]);
  assert.equal(verifyL1.status, "fast-hit");
  assert.equal(verifyL1.scanned_full_host, false);

  // 4. Simulate minor update (exe_digest changes while host structure matches):
  // verify --write-renewed succeeds via L2 renewed and restores subsequent L1 fast-hit.
  const outdatedMinor = structuredClone(rawRecipe);
  outdatedMinor.exe_digest.sha256 = "0".repeat(64);
  await writeFile(sandboxRecipePath, JSON.stringify(outdatedMinor, null, 2));
  const verifyL2 = cli(["recipe", "verify", "--host", sandboxRecipePath, "--write-renewed"]);
  assert.equal(verifyL2.status, "renewed");
  assert.equal(verifyL2.scanned_full_host, true);
  assert.equal(verifyL2.wrote_renewed, true);
  const verifyBackToL1 = cli(["recipe", "verify", "--host", sandboxRecipePath]);
  assert.equal(verifyBackToL1.status, "fast-hit");
  assert.equal(verifyBackToL1.scanned_full_host, false);

  // 5. Simulate breaking architecture change -> fail closed with RecipeStale / NotExecuted (exit 3) without spawning.
  const stalePath = resolve(run, "stale.host-recipe.json");
  const staleRecipe = structuredClone(rawRecipe);
  staleRecipe.host_fingerprint.engine = "webview2";
  await writeFile(stalePath, JSON.stringify(staleRecipe, null, 2));
  const staleVerify = cliMachine(["recipe", "verify", "--host", stalePath], 3);
  assert.equal(staleVerify.ok, false);
  assert.equal(staleVerify.error.kind, "RecipeStale");
  assert.equal(staleVerify.error.certainty, "NotExecuted");

  // Prepare 3 independent bundles + declarative PayloadBindings for 1 single launch.
  await writeFile(resolve(run, "main.css"), '[data-injectra="recipe.main"] p { color: rgb(22, 163, 74); }');
  await writeFile(resolve(run, "main.html"), '<p id="recipe-main-p">Main Mounted</p>');
  await writeFile(resolve(run, "main.js"), 'window.__recipeMainApplied = true; context.onCleanup(() => { delete window.__recipeMainApplied; });');
  const mainManifest = resolve(run, "main-bundle.json");
  await writeFile(mainManifest, JSON.stringify({
    version: 1,
    id: "recipe.main",
    css: "main.css",
    html: "main.html",
    js: "main.js",
  }));

  await writeFile(resolve(run, "tt.css"), '[data-injectra="recipe.tt"] button { color: rgb(11, 22, 33); }');
  await writeFile(resolve(run, "tt.html"), '<button type="button">TT Safe</button>');
  await writeFile(resolve(run, "tt.js"), 'document.documentElement.dataset.recipeTt = "ok";');
  const ttManifest = resolve(run, "tt-bundle.json");
  await writeFile(ttManifest, JSON.stringify({
    version: 1,
    id: "recipe.tt",
    html_mode: "dom",
    css: "tt.css",
    html: "tt.html",
    js: "tt.js",
  }));

  await writeFile(resolve(run, "sub.css"), '[data-injectra="recipe.sub"] span { color: rgb(29, 78, 216); }');
  await writeFile(resolve(run, "sub.html"), '<span id="recipe-sub-span">SubFrame Mounted</span>');
  await writeFile(resolve(run, "sub.js"), 'document.documentElement.dataset.recipeSub = "ok";');
  const subManifest = resolve(run, "sub-bundle.json");
  await writeFile(subManifest, JSON.stringify({
    version: 1,
    id: "recipe.sub",
    css: "sub.css",
    html: "sub.html",
    js: "sub.js",
  }));

  const bindingMain = resolve(run, "binding-main.json");
  await writeFile(bindingMain, JSON.stringify({
    schema_version: 1,
    binding_id: "main-panel",
    bundle_manifest: "main-bundle.json",
    selector: {
      title_exact: "Injectra · Electron fixture",
      context: "main-frame",
      cardinality: "exact-one",
    },
    wait_ms: 15000,
    deliver: { mode: "apply" },
  }));

  const bindingTt = resolve(run, "binding-tt.json");
  await writeFile(bindingTt, JSON.stringify({
    schema_version: 1,
    binding_id: "tt-dom-panel",
    bundle_manifest: "tt-bundle.json",
    selector: {
      title_exact: "Injectra · Trusted Types fixture",
      context: "main-frame",
      cardinality: "exact-one",
    },
    wait_ms: 15000,
    deliver: { mode: "apply" },
  }));

  const bindingSub = resolve(run, "binding-sub.json");
  await writeFile(bindingSub, JSON.stringify({
    schema_version: 1,
    binding_id: "same-origin-subframe",
    bundle_manifest: "sub-bundle.json",
    selector: {
      url_glob: "*subframe.html*",
      context: "sub-frame",
      cardinality: "exact-one",
    },
    wait_ms: 15000,
    deliver: { mode: "apply" },
  }));

  const staleRun = cliMachine(["recipe", "run", "--host", stalePath, "--binding", bindingMain], 3);
  assert.equal(staleRun.ok, false);
  assert.equal(staleRun.error.kind, "RecipeStale");
  assert.equal(staleRun.error.certainty, "NotExecuted");

  const failures = await checkFailures({run,baseEnv,recipe:rawRecipe,bindingMain,cliMachine});

  // 6. Single `recipe run` launches Electron 45.2.1 ONCE and mounts all 3 declarative bindings.
  const multiRun = cli([
    "recipe",
    "run",
    "--host",
    sandboxRecipePath,
    "--binding",
    bindingMain,
    "--binding",
    bindingTt,
    "--binding",
    bindingSub,
  ], 0, owned.env);
  assert.equal(multiRun.fingerprint.status, "fast-hit");
  assert.equal(multiRun.fingerprint.scanned_full_host, false);
  assert.equal(multiRun.session.spawned_new_process, true);
  assert.ok(Number.isInteger(multiRun.session.pid) && multiRun.session.pid > 0);
  assert.ok(Number.isInteger(multiRun.session.port) && multiRun.session.port > 0);
  assert.equal(multiRun.session.pid, await owned.pid());
  const activePort = multiRun.session.port;

  assert.equal(multiRun.bindings.length, 3);
  assert.equal(multiRun.bindings[0].executions[0].result.status, "applied");
  assert.equal(multiRun.bindings[1].executions[0].result.status, "applied");
  assert.equal(multiRun.bindings[2].executions[0].result.status, "applied");

  // Cross-verify mounted DOM/list/eval through standard stateless CLI using the resolved targets.
  const mainTargetId = multiRun.bindings[0].executions[0].target;
  const ttTargetId = multiRun.bindings[1].executions[0].target;
  const subTargetId = multiRun.bindings[2].executions[0].target;
  assert.deepEqual(cli(["list", "--port", String(activePort), "--target", mainTargetId]), {
    bundles: [{ id: "recipe.main", nodes: 2, cleanups: 1 }],
  });
  assert.equal(
    cli(["eval", "--port", String(activePort), "--target", ttTargetId, "--expression", "document.documentElement.dataset.recipeTt"]),
    "ok",
  );
  assert.equal(
    cli(["eval", "--port", String(activePort), "--target", subTargetId, "--expression", 'document.querySelector("#recipe-sub-span")?.textContent']),
    "SubFrame Mounted",
  );

  // Also check backward-compatible optional filter flags on `targets`.
  const filteredMain = cli([
    "targets",
    "--port",
    String(activePort),
    "--title-contains",
    "Trusted Types",
  ]);
  assert.equal(filteredMain.length, 1);
  assert.equal(filteredMain[0].id, ttTargetId);

  // 7. Compile a UserProfile recipe (allow_attach_running=true) against the ALREADY-RUNNING Electron instance:
  const userProfileRecipe = resolve(run, "user-profile.host-recipe.json");
  cli([
    "recipe",
    "compile",
    "--app",
    appPath,
    "--route",
    "cdp",
    "--data-mode",
    "user-profile",
    "--allow-attach-running",
    "true",
    "--output",
    userProfileRecipe,
  ]);

  // 7a. Ambiguous selector matching 3 MainFrame windows under ExactOne -> fail closed AmbiguousTarget (exit 3).
  const ambiguousBinding = resolve(run, "binding-ambiguous.json");
  await writeFile(ambiguousBinding, JSON.stringify({
    schema_version: 1,
    binding_id: "ambiguous-main",
    bundle_manifest: "main-bundle.json",
    selector: {
      title_contains: "Injectra ·",
      context: "main-frame",
      cardinality: "exact-one",
    },
    wait_ms: 2000,
    deliver: { mode: "apply" },
  }));
  const ambResult = cliMachine(["recipe", "run", "--host", userProfileRecipe, "--binding", ambiguousBinding], 3);
  assert.equal(ambResult.ok, false);
  assert.equal(ambResult.error.kind, "AmbiguousTarget");
  assert.equal(ambResult.error.certainty, "NotExecuted");
  assert.match(ambResult.error.message, /process=retained/);

  // 7b. Unambiguous selector reuses the existing Electron process (spawned_new_process === false) and updates the bundle.
  const reuseRun = cli(["recipe", "run", "--host", userProfileRecipe, "--binding", bindingMain]);
  assert.equal(reuseRun.session.spawned_new_process, false);
  assert.equal(reuseRun.session.port, activePort);
  assert.equal(reuseRun.bindings[0].executions[0].result.status, "updated");

  // 8. Zero-handle full lifecycle inside one `recipe run` via bind_as -> target_alias:
  //    state -> eval -> list -> update apply -> remove -> idempotent second remove (absent) -> list empty.
  const bState = resolve(run, "z-state.json");
  await writeFile(bState, JSON.stringify({
    schema_version: 1,
    binding_id: "zh-state",
    selector: {
      title_exact: "injectra · electron fixture",
      ignore_case: true,
      url_exclude_globs: ["devtools://*"],
      context: "main-frame",
      cardinality: "exact-one",
    },
    bind_as: "main-page",
    wait_ms: 5000,
    deliver: { mode: "state" },
  }));
  const bEval = resolve(run, "z-eval.json");
  await writeFile(bEval, JSON.stringify({
    schema_version: 1,
    binding_id: "zh-eval",
    target_alias: "main-page",
    deliver: { mode: "eval", expression: 'document.querySelector("#recipe-main-p")?.textContent' },
  }));
  const bList1 = resolve(run, "z-list-1.json");
  await writeFile(bList1, JSON.stringify({
    schema_version: 1,
    binding_id: "zh-list-before",
    target_alias: "main-page",
    deliver: { mode: "list" },
  }));
  const bUpdate = resolve(run, "z-update.json");
  await writeFile(bUpdate, JSON.stringify({
    schema_version: 1,
    binding_id: "zh-update",
    bundle_manifest: "main-bundle.json",
    target_alias: "main-page",
    deliver: { mode: "apply" },
  }));
  const bRemove1 = resolve(run, "z-remove-1.json");
  await writeFile(bRemove1, JSON.stringify({
    schema_version: 1,
    binding_id: "zh-remove-first",
    target_alias: "main-page",
    deliver: { mode: "remove", bundle_id: "recipe.main" },
  }));
  const bRemove2 = resolve(run, "z-remove-2.json");
  await writeFile(bRemove2, JSON.stringify({
    schema_version: 1,
    binding_id: "zh-remove-second",
    target_alias: "main-page",
    deliver: { mode: "remove", bundle_id: "recipe.main" },
  }));
  const bList2 = resolve(run, "z-list-2.json");
  await writeFile(bList2, JSON.stringify({
    schema_version: 1,
    binding_id: "zh-list-after",
    target_alias: "main-page",
    deliver: { mode: "list" },
  }));

  const zeroHandleRun = cli([
    "recipe",
    "run",
    "--host",
    userProfileRecipe,
    "--binding",
    bState,
    "--binding",
    bEval,
    "--binding",
    bList1,
    "--binding",
    bUpdate,
    "--binding",
    bRemove1,
    "--binding",
    bRemove2,
    "--binding",
    bList2,
  ]);
  assert.equal(zeroHandleRun.session.spawned_new_process, false);
  assert.equal(zeroHandleRun.bindings.length, 7);
  assert.equal(zeroHandleRun.bindings[0].mode, "state");
  assert.equal(zeroHandleRun.bindings[0].bound_alias, "main-page");
  assert.equal(zeroHandleRun.bindings[0].executions[0].result.title, "Injectra · Electron fixture");
  assert.equal(zeroHandleRun.bindings[1].executions[0].result, "Main Mounted");
  assert.equal(zeroHandleRun.bindings[2].executions[0].result.bundles[0].id, "recipe.main");
  assert.equal(zeroHandleRun.bindings[3].executions[0].result.status, "updated");
  assert.equal(zeroHandleRun.bindings[4].executions[0].result.status, "removed");
  assert.equal(zeroHandleRun.bindings[5].executions[0].result.status, "absent");
  assert.deepEqual(zeroHandleRun.bindings[6].executions[0].result, { bundles: [] });

  // 8b. Verify enriched selector diagnostics on zero-match + new `targets` filter flags.
  const bMiss = resolve(run, "z-miss.json");
  await writeFile(bMiss, JSON.stringify({
    schema_version: 1,
    binding_id: "zh-miss",
    selector: { title_exact: "No Such Page Title", context: "main-frame" },
    wait_ms: 0,
    deliver: { mode: "list" },
  }));
  const missResult = cliMachine(["recipe", "run", "--host", userProfileRecipe, "--binding", bMiss], 3);
  assert.equal(missResult.ok, false);
  assert.equal(missResult.error.kind, "TargetNotFound");
  assert.match(missResult.error.message, /observed=\d+/);
  assert.match(missResult.error.message, /rejected_by=\{/);

  const filteredByNewFlags = cli([
    "targets",
    "--port",
    String(activePort),
    "--title-exact",
    "injectra · trusted types fixture",
    "--ignore-case",
    "--url-exclude-glob",
    "devtools://*",
  ]);
  assert.equal(filteredByNewFlags.length, 1);
  assert.equal(filteredByNewFlags[0].id, ttTargetId);

  await owned.finish();
  const fingerprints = await checkFingerprint({run,copy,recipe:rawRecipe,host:sandboxRecipePath,cli,cliMachine});
  const report = {
    passed: true,
    platform: process.platform,
    arch: process.arch,
    electron: requireTool("electron/package.json").version,
    checks: [
      "inspect-app fingerprint & exe_digest",
      "recipe compile stateless schema (no pid/port/target_id)",
      "L1 fast-hit skips inspect_app",
      "L2 minor update renewed & write-renewed",
      "RecipeStale fail-closed exit 3",
      "single launch with 3 sequential PayloadBindings (main, Trusted Types dom, same-origin iframe)",
      "targets --title-contains and --title-exact/--ignore-case/--url-exclude-glob filters",
      "UserProfile reuse existing CDP instance without respawn",
      "AmbiguousTarget fail-closed exit 3",
      "zero-handle multi-op recipe lifecycle (bind_as -> state/eval/list/apply/remove/absent/list)",
      "TargetNotFound selector diagnostics (observed + rejected_by + samples)",
    ],
    failures,
    fingerprints,
    evidenceDirectory: run,
  };
  await writeFile(resolve(run, "result.json"), JSON.stringify(report, null, 2));
  console.log(JSON.stringify(report, null, 2));
} finally {
  await owned.finish();
}
