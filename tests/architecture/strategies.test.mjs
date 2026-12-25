import assert from "node:assert/strict";
import test from "node:test";
import { checkStrategies, formalStrategies, readSource, strategies } from "../../scripts/adaptation-strategies.mjs";

const change = (file, edit) => path => path === file ? edit(readSource(path)) : readSource(path);

test("D-010 counts shared mechanisms once across CLI entry points", () => {
  const multipleApps = change("crates/cli/src/args.rs", s => s + '\n// two application names, same Backend::Cdp\n');
  assert.equal(checkStrategies(strategies, multipleApps), strategies.length);
  assert.equal(formalStrategies().size, strategies.length);
});

test("every formal route and preparation strategy is independently required", () => {
  for (const id of formalStrategies()) {
    assert.throws(() => checkStrategies(strategies.filter(s => s.id !== id)),
      new RegExp("unregistered strategy " + id + "$"));
  }
});

test("a new route or preparation choice fails even with no registry edit", () => {
  const route = change("crates/cli/src/args.rs", s => s.replace("enum RecipeRouteArg {", "enum RecipeRouteArg { NewRoute,"));
  assert.throws(() => checkStrategies(strategies, route), /unregistered strategy new-route/);
  const entry = change("crates/preparation/helper/entry.mjs", s => s + '\nreturn {strategy:"another-entry"};\n');
  assert.throws(() => checkStrategies(strategies, entry), /unregistered strategy another-entry/);
  const kind = change("crates/preparation/src/model.rs", s => s.replace("enum PreparerKind {", "enum PreparerKind { NwjsEntry,"));
  assert.throws(() => checkStrategies(strategies, kind), /unregistered strategy nwjs-entry/);
});

test("duplicates, missing files and unrelated source paths fail", () => {
  const [first, ...rest] = strategies;
  assert.throws(() => checkStrategies([...strategies, first]), /duplicate strategy/);
  assert.throws(() => checkStrategies([{...first, file:"crates/missing/D010.rs"}, ...rest]), /ENOENT/);
  assert.throws(() => checkStrategies([{...first, file:rest[0].file}, ...rest]), /missing implementation/);
});

test("entry extraction fails closed when the source shape changes", () => {
  const changed = change("crates/preparation/helper/entry.mjs", () => "return {strategy:choose()};");
  assert.throws(() => checkStrategies(strategies, changed), /cannot resolve/);
  const missing = change("crates/cli/src/backend.rs", () => "");
  assert.throws(() => checkStrategies(strategies, missing), /factory disagree/);
});

test("32 independent entries are allowed and 33 require the D-010 transition", () => {
  const rows = strategies.slice();
  const helper = "crates/preparation/helper/entry.mjs";
  const extra = change(helper, s => s + rows.slice(strategies.length).map(r => "return {strategy:'" + r.id + "'};").join("\n"));
  while (rows.length < 32) rows.push({id:"fixture-" + rows.length, file:helper});
  assert.equal(checkStrategies(rows, extra), 32);
  rows.push({id:"fixture-33",file:helper});
  assert.throws(() => checkStrategies(rows, extra), /before strategy 33/);
});
