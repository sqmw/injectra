// Validate the anonymized target and peer roles separately from the CLI action receipts.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const load = name => JSON.parse(readFileSync(new URL("../../docs/validation/t123/" + name, import.meta.url)));
const { runs, inputs } = load("proof.json");
const native = load("native.json");
const completed = runs.filter(r => r.passed);
const expand = sequence => sequence.samples.map(([, index]) => sequence.states[index]);
const checkpoints = run => [...expand(run), ...expand(run.guards)];
const maps = completed.filter(r => r.id === "P04-MAC");

function matchesMap(run, frame) {
  if (frame.total !== 3 || frame.views.length !== 3) return false;
  const drawing = frame.views.find(v => v.resource === "drawing");
  const shell = frame.views.find(v => v.resource === "shell");
  const generator = frame.views.find(v => v.resource === "generator");
  if (!drawing || !shell || !generator || drawing.id !== run.selected ||
      drawing.role !== "main" || shell.role !== "other" || generator.role !== "other" ||
      !frame.views.every(v => v.isolated && v.ready && !v.blocked && v.f.complete &&
        v.f.auth === false && v.f.modal === false)) return false;
  return [shell.id, generator.id].sort().every((id, i) => id === run.peerIds[i]) &&
    drawing.f.visible && drawing.f.canvas && drawing.f.mapTopic && drawing.f.oneTopic &&
    drawing.f.namedCount > 0 && drawing.f.focus && shell.f.visible && !shell.f.oneTopic &&
    shell.f.focus === false && generator.f.focus === false;
}

test("the canvas alone has focus, even when all three Xmind pages report visible", () => {
  assert.equal(maps.length, 2);
  assert.equal(new Set(maps.flatMap(r => [r.selected, ...r.peerIds])).size, 6);
  for (const r of maps) {
    const n = r.native;
    assert.ok(n.single && n.frame && n.drawing && n.content === 2 && n.pristine &&
      n.oneTopic && !n.dialog && !n.generator && r.run.startsWith(n.label));
    assert.ok(r.doc === inputs.xmind && r.sameFile && r.guards.samples.length === 12);
    assert.ok(checkpoints(r).every(frame => matchesMap(r, frame)));
    assert.ok(expand(r).some(frame => frame.views.every(v => v.f.visible)));
  }
});

test("reject a second drawing, a focus transfer, missing topic, or changed helper", () => {
  const [run] = maps;
  for (const change of [
    ({ drawing }) => drawing.f.oneTopic = false,
    ({ drawing }) => drawing.f.focus = false,
    ({ shell }) => shell.resource = "drawing",
    ({ generator }) => generator.f.focus = true,
    ({ generator }) => generator.id = "replacement",
    ({ generator }) => generator.f.auth = true,
  ]) {
    const frame = structuredClone(expand(run.guards).at(-1));
    frame.views.reverse();
    assert.ok(matchesMap(run, frame));
    change(Object.fromEntries(frame.views.map(view => [view.resource, view])));
    assert.ok(!matchesMap(run, frame));
  }
});

function blankShelf(frame) {
  if (frame.total !== 1 || frame.views.length !== 1) return false;
  const { f, resource } = frame.views[0];
  return resource === "empty-shelf" && f.complete && f.visible && f.library && f.empty &&
    f.guest && f.drop && !f.modal && !f.form && !f.reader;
}

test("the guest library has both native empty-state evidence and a single Web document", () => {
  assert.ok(native.cleanup.shelfEmpty && native.readest.matched && native.readest.engine === "webview2");
  const books = completed.filter(r => r.id === "W08-WIN");
  assert.equal(books.length, 2);
  for (const r of books) {
    const p = native.runs.find(n => n.run === r.native);
    assert.ok(p.originalEmpty && p.finalEmpty && r.plan && r.emptyAfter && r.localOwner);
    assert.ok(expand(p).every(f => f.owned && f.windows === 1 && f.documents === 1 && f.firstBook === 1 &&
      f.shelf === 1 && f.guestSync === 1 && f.dropBook === 1 && !f.reader && !f.gate && !f.overlays &&
      f.extra.filter(v => v.main && v.web === 1).length === 1 &&
      f.extra.filter(v => !v.main && v.web === 0 && v.size < 0.1).length === 2));
    assert.ok(checkpoints(r).every(blankShelf));
    for (const patch of [{ empty: false }, { guest: false }, { reader: true }, { form: true }]) {
      const frame = structuredClone(expand(r).at(-1));
      Object.assign(frame.views[0].f, patch);
      assert.equal(blankShelf(frame), false);
    }
  }
});

test("each Logseq restart preserves the database and active non-Demo graph", () => {
  const graphs = completed.filter(r => r.id === "P03-WIN");
  assert.equal(graphs.length, 2);
  for (const r of graphs) {
    const { before, after, tail, end } = r.graph;
    assert.ok(before === "db-01" && before === after && tail.length >= 5 && tail.at(-1).at - tail[0].at >= 4000);
    assert.ok([...tail, end].every(n => n.bound && n.activeGraph && n.linkCount === 1 &&
      n.demoCount === 0 && n.documents === 1 && n.main && n.clear));
    assert.ok(checkpoints(r).every(f => f.views[0].f.named === 1 && f.views[0].f.demo === 0));
  }
});

test("all checks retain the original selection and the requested role, including after removal", () => {
  for (const r of completed) {
    assert.ok(r.guards.samples.length >= 5);
    if (r.id.endsWith("WIN")) assert.ok(r.session === "1" && r.localOwner);
    if (r.id.startsWith("P02")) assert.equal(r.doc, inputs.draw);
    for (const frame of checkpoints(r)) {
      const view = frame.views.find(v => v.id === r.selected);
      assert.equal(frame.views.length, frame.total);
      assert.ok(view?.ready && view.isolated && !view.blocked && view.role === "main");
      if (r.id !== "P04-MAC") assert.equal(frame.total, 1);
      const f = view.f;
      if (r.id.startsWith("P02")) assert.ok(f.shown && f.draw && !f.login && !f.modal);
      if (r.id.startsWith("P05")) assert.ok(f.list && f.empty && f.visible && !f.modal && !f.auth);
    }
  }
});
