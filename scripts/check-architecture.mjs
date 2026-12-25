// Validate the dependency boundaries that keep execution domains replaceable.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { checkStrategies, strategyLimit } from "./adaptation-strategies.mjs";
import { root } from "./test-env.mjs";

const command = spawnSync("cargo", ["metadata", "--no-deps", "--format-version", "1", "--locked", "--offline"], { cwd: root, encoding: "utf8" });
assert.equal(command.error, undefined, command.error?.message);
assert.equal(command.status, 0, command.stderr);
const packages = new Map(JSON.parse(command.stdout).packages.map(p => [p.name, p]));
const allowed = {
  "injectra-core": [],
  "injectra-platform-common": ["injectra-core"],
  "injectra-asar": ["injectra-core", "injectra-platform-common"],
  "injectra-ws-rpc": ["injectra-core"],
  "injectra-web": ["injectra-core"],
  "injectra-bootstrap": ["injectra-core", "injectra-web"],
  "injectra-native": ["injectra-core"],
  "injectra-application": ["injectra-core", "injectra-web"],
  "injectra-cdp": ["injectra-core", "injectra-web", "injectra-ws-rpc"],
  "injectra-gecko-bidi": ["injectra-core", "injectra-web", "injectra-ws-rpc"],
  "injectra-platform-macos": ["injectra-core", "injectra-platform-common"],
  "injectra-platform-windows": ["injectra-core", "injectra-platform-common"],
  "injectra-hosts": ["injectra-core", "injectra-platform-common", "injectra-asar", "injectra-platform-macos", "injectra-platform-windows"],
  "injectra-frida": ["injectra-core"],
  "injectra-electron-gadget": ["injectra-core", "injectra-web", "injectra-frida"],
  "injectra-webkit": ["injectra-core", "injectra-web", "injectra-frida"],
  "injectra-webview2": ["injectra-core", "injectra-web", "injectra-frida"],
  "injectra-preparation": ["injectra-core", "injectra-bootstrap", "injectra-platform-common", "injectra-asar", "injectra-platform-macos", "injectra-platform-windows"],
  "injectra-cli": ["injectra-preparation", "injectra-bootstrap", "injectra-webkit", "injectra-webview2", "injectra-electron-gadget", "injectra-frida", "injectra-core", "injectra-web", "injectra-application", "injectra-cdp", "injectra-gecko-bidi", "injectra-hosts"],
};
for (const name of packages.keys()) assert.ok(Object.hasOwn(allowed, name), `unregistered architectural role: ${name}`);
for (const [name, dependencies] of Object.entries(allowed)) {
  const pkg = packages.get(name);
  assert.ok(pkg, `missing architectural role: ${name}`);
  for (const dep of pkg.dependencies.filter(d => d.kind !== "dev")) {
    if (dep.path) assert.ok(dependencies.includes(dep.name), `${name} must not depend on ${dep.name}`);
    if (name === "injectra-core") assert.fail(`core must remain dependency-free: ${dep.name}`);
    if (name === "injectra-native") assert.equal(dep.name, "injectra-core", `native contracts must build without external runtimes: ${dep.name}`);
  }
}
console.log(`Architecture OK: ${Object.keys(allowed).length} crate roles; core/native remain independent of Web and concrete backends.`);

console.log(`D-010 strategies OK: ${checkStrategies()}/${strategyLimit} registered.`);

// Injector ownership boundary: no distributable plugin manifests in source trees.
const { readdirSync, readFileSync, existsSync } = await import('node:fs');
const { resolve } = await import('node:path');
function checkNoPlugins(directory) {
  if (!existsSync(directory)) return;
  for (const entry of readdirSync(directory,{withFileTypes:true})) {
    if (['node_modules','.git','target','dist'].includes(entry.name) || entry.isSymbolicLink()) continue;
    const file=resolve(directory,entry.name);
    if (entry.isDirectory()) checkNoPlugins(file);
    else if (entry.name.endsWith('.json') && entry.name!=='package-lock.json') {
      let value; try { value=JSON.parse(readFileSync(file,'utf8')); } catch { continue; }
      assert.ok(!(value?.version===1 && typeof value.id==='string' && ['js','html','css'].some(k=>typeof value[k]==='string')),
        `Plugin bundle belongs in the external plugin library: ${file}`);
    }
  }
}
for(const name of ['plugins','examples','crates','tests','web','references'])checkNoPlugins(resolve(root,name));
console.log('Plugin ownership OK: no distributable plugin bundles in Injectra source trees.');

// Preparation tool dependency budget: keep third-party JS footprint <= 3 resolved packages (D-031).
const prepToolsDir = resolve(root, 'crates/preparation/tools');
const prepToolsPkg = JSON.parse(readFileSync(resolve(prepToolsDir, 'package.json'), 'utf8'));
const prepToolsLock = JSON.parse(readFileSync(resolve(prepToolsDir, 'package-lock.json'), 'utf8'));
const directPrepDeps = Object.keys(prepToolsPkg.dependencies ?? {});
const resolvedPrepDeps = Object.keys(prepToolsLock.packages ?? {}).filter(k => k !== '');
assert.ok(directPrepDeps.length <= 3, `Preparation tools direct dependencies exceed 3: ${directPrepDeps.join(', ')}`);
assert.ok(resolvedPrepDeps.length <= 3, `Preparation tools lockfile packages exceed 3: ${resolvedPrepDeps.join(', ')}`);
console.log(`Preparation tools OK: ${resolvedPrepDeps.length}/3 resolved npm packages (${resolvedPrepDeps.map(k => k.replace(/^node_modules\//, '')).join(', ')}).`);
