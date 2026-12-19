// Only previously recorded observations. Never opens an editor or a live session.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { reviewReadiness } from "./readiness.mjs";

const read = path => readFileSync(new URL("../../docs/validation/" + path, import.meta.url), "utf8");
const rows = path => read(path).trim().split(/\r?\n/).slice(1).map(s => s.slice(1, -1).split('","'));
const { runs, history, variant, cli, content } = JSON.parse(read("t124/welcome.json"));
const native = JSON.parse(read("t124/native.json")).runs;
const facts = rows("t124/facts.csv");
const expand = r => r.samples.map(([at, i]) => ({ at, ...r.states[i] }));
const [, , first, repeat, dom, restart] = runs;

test("the native workbench and scope checks precede all six launches", () => {
  const welcome = native.find(r => r.run === first.native);
  assert.equal(expand(welcome).length, 18);
  assert.ok(expand(welcome).every(({ surfaces, views: [v] }) =>
    surfaces === 1 && v.owned && v.editor.welcomeSelected && v.editor.welcomeTabs === 1 &&
    v.editor.explorerSelected && v.editor.explicitNoFolder && v.tree.some(d =>
      d.welcome.length === 1 && d.tabCount[0] === 1 && d.emptyRecent && d.explicitBlank)));
  assert.equal(native.find(r => r.run === first.layout).restore.status, "already original");
  assert.equal(history.find(r => r.file === "win/origin2.json").unmatched, 1);
  const digest = rows("t121/runs.csv").find(row => row[2] === history[0].seed).at(-1);
  assert.equal(history[0].firstDigest, digest);
  assert.equal(runs.length, 6);
  let last = 0;
  for (const r of runs) {
    const origin = history.find(h => h.file === "win/" + r.origin + ".json");
    assert.ok(origin.deltaMs === 442 && origin.logDirectories > 0 && origin.unmatched === 0);
    assert.ok(!origin.active && !origin.addons && !origin.backupOccupied && !origin.workspaceRefs &&
      !origin.linked && !origin.keybindings && !origin.preferences && !origin.alternate);
    assert.ok(Date.parse(origin.at) > last && Date.parse(r.started) > Date.parse(origin.at));
    last = Date.parse(r.finished);
    assert.ok(r.session === 1 && r.profile === "existing" && r.actual === "1.149.1" && r.cli === cli);
    assert.ok(r.proof.localOwner && r.closed && !r.remaining && !r.unknown && !r.remains);
  }
});

function validFrame(frame, target, resource) {
  if (frame.total !== 1 || frame.views.length !== 1) return false;
  const [v] = frame.views;
  const f = v.f, b = f.banner;
  return v.id === target && v.resource === resource && v.role === "main" && v.isolated &&
    v.ready && !v.blocked && f.focus && f.visible && f.complete && f.workbench && f.belongs &&
    f.groups === 1 && f.tabs === 1 && f.welcome === 1 && f.selected && f.start && f.emptyRecent &&
    f.files === 0 && f.forms === 0 && f.modal === 0 && f.visibleFrames === 0 &&
    b.actions > 0 && b.textBoxes > 0 && b.tabCenter && b.editorCenter &&
    !b.coversTab && !b.coversAction && !b.coversText && !b.coversWelcomeCenter &&
    (f.dialogs === 0 || (f.dialogs === 1 && b.insideWorkbench && !b.inEditor && !b.isModal &&
      !b.alert && !b.focus && !b.permission && !b.authHint && !b.consent && !b.hasFrame &&
      b.inputs === 0 && b.buttons === 2 && b.area > 0 && b.area < 3.1));
}

test("a late dialog stops the first checks; all four later measurements keep one empty editor", () => {
  assert.equal(runs.reduce((n, r) => n + r.calls, 0), 366);
  for (const r of runs.slice(0, 2)) {
    assert.deepEqual(r.actions, []);
    const frames = expand(r.preparation);
    assert.ok(frames[0].views[0].f.dialogs === 0 && frames.at(-1).views[0].blocked);
  }
  const measured = runs.slice(2);
  assert.equal(new Set(measured.map(r => r.target)).size, 4);
  for (const r of measured) {
    const frames = expand(r.selection);
    assert.deepEqual(reviewReadiness(frames), r.decision);
    assert.ok(r.decision.qualified && r.setupMs <= 60000 && r.selectionMs <= 15000 && r.maxMs <= 30000);
    const [v] = frames[0].views;
    for (const f of [...frames, ...expand(r.checks)]) {
      assert.ok(validFrame(f, r.target, v.resource));
      assert.deepEqual(f.views[0].f.banner.geometry, v.f.banner.geometry);
    }
  }
});

test("a changed target, obstruction or user content invalidates an otherwise matching observation", () => {
  for (const mutate of [
    v => v.id = "different", v => v.f.files++, v => v.f.tabs++, v => v.f.emptyRecent = false,
    v => v.f.banner.coversAction = true, v => v.f.banner.coversText = true,
    v => v.f.banner.permission = true, v => v.f.banner.focus = true, v => v.f.modal++,
  ]) {
    const frame = structuredClone(expand(dom.checks).at(-1));
    const [view] = frame.views;
    mutate(view);
    assert.ok(!validFrame(frame, dom.target, view.resource));
  }
});

test("only the manifest differs from the locked inputs", () => {
  assert.ok(read("m8-v1/lock.md").includes(content) && read("m8-v1/lock.md").includes(cli));
  assert.equal(variant.length, 8);
  for (const [revision, file, digest] of rows("m8-v1/content.csv")) {
    const actual = variant.find(v => v.file === revision + "/" + file).sha;
    if (file === "manifest.json") {
      assert.notEqual(actual, digest);
      assert.ok(actual === dom.variant && actual === restart.variant && read("t124/plan.md").includes(actual));
    } else assert.equal(actual, digest);
  }
});

test("the two policy failures retain their own evidence; both DOM runs include full cleanup", () => {
  assert.equal(facts.length, 17);
  const empty = ["true", "0", "0", "", "", "0", ""];
  const active = (count, color) => ["true", "2", "1", count, color, "1", "owned.t112"];
  const expected = {
    before: empty, negative: empty, afterRejection: empty, removed: empty,
    A: active("0", "rgb(17, 24, 39)"), click: active("1", "rgb(17, 24, 39)"),
    B: active("0", "rgb(76, 85, 213)"),
  };
  for (const run of [first, repeat, dom, restart]) {
    const positive = [dom, restart].includes(run);
    const points = facts.filter(row => row[1] === run.run);
    const stages = ["before", "negative"];
    if (run === repeat) stages.push("afterRejection");
    if (positive) stages.push("A", "click", "B", "removed");
    assert.deepEqual(points.map(p => p[3]), stages);
    for (const row of points) {
      assert.equal(row[2], positive ? "dom" : "inner-html");
      assert.deepEqual(row.slice(4), expected[row[3]]);
    }
    const [negative, ...actions] = run.actions;
    assert.deepEqual([negative.error, negative.certainty, negative.code], ["TargetNotFound", "NotExecuted", 3]);
    assert.equal(run.passed, positive);
    if (positive) {
      assert.deepEqual(actions.map(c => c.status), ["applied", "updated", "removed"]);
      assert.ok(run.original && run.host && run.checks.samples.length === 12);
    } else {
      assert.equal(actions.length, 1);
      assert.deepEqual([actions[0].error, actions[0].certainty, actions[0].code], ["PolicyBlocked", "Executed", 4]);
    }
  }
  assert.equal(restart.restartOf, dom.run);
});
