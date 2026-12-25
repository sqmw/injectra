// D-010 counts independent implementations. One implementation may have
// several entry points, configuration variants and host application names.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { root } from "./test-env.mjs";

export const strategyLimit = 32;
const prepare = "crates/preparation/helper/entry.mjs";
const preparerModel = "crates/preparation/src/model.rs";
export const strategies = [
  { id: "cdp", file: "crates/cdp/src/lib.rs", symbol: "CdpBackend" },
  { id: "gecko-bidi", file: "crates/gecko-bidi/src/lib.rs", symbol: "GeckoBidiBackend" },
  { id: "electron-gadget", file: "crates/electron-gadget/src/lib.rs", symbol: "ElectronGadgetBackend" },
  { id: "webkit", file: "crates/webkit/src/lib.rs", symbol: "WebkitBackend" },
  { id: "webview2", file: "crates/webview2/src/lib.rs", symbol: "Webview2Backend" },
  { id: "bootstrap", file: "crates/bootstrap/src/lib.rs", symbol: "BootstrapBackend" },
  { id: "windows-v8", file: "crates/frida/src/lib.rs", symbol: "attach_windows_v8" },
  { id: "cjs-insert", file: prepare },
  { id: "main-delegate", file: prepare },
  { id: "esm-delegate", file: prepare },
];

export const readSource = file => readFileSync(resolve(root, file), "utf8");
const kebab = name => name.replace(/([a-z0-9])([A-Z])/g, "$1-$2").toLowerCase();

// Only the simple unit-variant enums used by the CLI are supported. A syntax
// change must be reviewed, rather than silently skipping a declaration.
function cliIds(source, name) {
  const body = source.match(new RegExp(`^pub\\s+enum\\s+${name}\\s*\\{([^{}]+)\\}`, "m"))?.[1];
  assert.ok(body, "D-010: cannot read " + name);
  const variants = body.replace(/\/\/[^\n]*/g, "").split(",").map(s => s.trim()).filter(Boolean);
  assert.ok(variants.length && variants.every(v => /^[A-Z]\w*$/.test(v)), "D-010: check enum " + name);
  return variants.map(kebab);
}

function entryIds(source) {
  const ids = new Set();
  for (const hit of source.replace(/^\s*\/\/.*$/gm, "").matchAll(/\bstrategy\s*:\s*([^,}\n]+)/g)) {
    const id = hit[1].trim().match(/^(['"])([\w-]+)\1$/)?.[2];
    assert.ok(id, "D-010: cannot resolve a preparation strategy");
    ids.add(id);
  }
  assert.ok(ids.size, "D-010: no preparation entries found");
  return ids;
}

function preparerKindIds(source) {
  const variants = cliIds(source, "PreparerKind");
  // `electron-entry` dispatches to the entry.mjs implementations checked separately;
  // any additional PreparerKind family must be explicitly registered in D-010 strategies.
  return variants.filter(v => v !== "electron-entry");
}

export function formalStrategies(read = readSource) {
  const args = read("crates/cli/src/args.rs");
  const factory = read("crates/cli/src/backend.rs");
  const dispatched = new Set(Array.from(factory.matchAll(/^\s*Backend::(\w+)\s*=>/gm), m => kebab(m[1])));
  assert.deepEqual(dispatched, new Set(cliIds(args, "Backend")), "D-010: Backend and factory disagree");
  const ids = new Set([...dispatched, ...cliIds(args, "RecipeRouteArg"), ...cliIds(args, "SessionRouteArg")]);
  // Two formal mechanisms live outside the protocol backend selector.
  assert.match(read("crates/cli/src/dev.rs"), /^\s*let \w+ = BootstrapBackend::new\s*\(/m, "D-010: missing dev entry");
  ids.add("bootstrap");
  assert.match(read("crates/cli/src/main.rs"), /^\s*SessionCommand::AttachV8\b/m, "D-010: missing V8 entry");
  ids.add("windows-v8");
  return new Set([...ids, ...entryIds(read(prepare)), ...preparerKindIds(read(preparerModel))]);
}

export function checkStrategies(rows = strategies, read = readSource) {
  assert.ok(rows.length <= strategyLimit, "D-010: package registration required before strategy 33");
  const registered = new Set();
  const formal = formalStrategies(read);
  for (const { id, file, symbol } of rows) {
    assert.match(id, /^[a-z0-9]+(?:-[a-z0-9]+)*$/);
    assert.ok(!registered.has(id), "D-010: duplicate strategy " + id);
    registered.add(id);
    assert.ok(formal.has(id), "D-010: no formal entry for " + id);
    const source = read(file);
    if (file === prepare) {
      assert.ok(entryIds(source).has(id), "D-010: missing preparation entry " + id);
    } else if (id === "windows-v8") {
      assert.equal(symbol, "attach_windows_v8");
      assert.match(source, /^pub fn attach_windows_v8\s*\(/m, "D-010: missing implementation " + id);
    } else {
      assert.equal(kebab(symbol.replace(/Backend$/, "")), id);
      assert.match(symbol, /^[A-Z]\w*Backend$/);
      assert.match(source, new RegExp(`^impl\\s+WebBackend\\s+for\\s+${symbol}\\s*\\{`, "m"),
        "D-010: missing implementation " + id);
    }
  }
  for (const id of formal) assert.ok(registered.has(id), "D-010: unregistered strategy " + id);
  return registered.size;
}
