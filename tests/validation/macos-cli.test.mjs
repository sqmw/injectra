import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { observationQuality } from "./observation-quality.mjs";

const load = name => JSON.parse(readFileSync(new URL("../../docs/validation/" + name + ".json", import.meta.url)));
const swift = load("t131/webkit"), board = load("t131/tauri");
const cli = load("t128/proof").cli;
const digest = /^[0-9a-f]{64}$/;

function assertLifecycle(record, times) {
  assert.equal(record.cliSha256, cli);
  assert.ok(record.passed && record.verified && record.ownedListener && record.processGone);
  const actions = record.actions.filter(action => action.op !== "click");
  assert.deepEqual(actions.map(action => action.op), ["apply", "apply", "remove", "remove"]);
  assert.deepEqual(actions.map(action => action.status), ["applied", "updated", "removed", "absent"]);
  assert.ok(actions.every(action => action.idMatches));
  const q = observationQuality(times);
  assert.ok(["regular", "sparse"].includes(q.status));
  assert.ok(times.length >= 5 && times.at(-1) - times[0] >= 4000);
  assert.equal(record.quality.spanMs, times.at(-1) - times[0]);
  assert.deepEqual(record.quality.gapsMs, times.slice(1).map((t, i) => t - times[i]));
  assert.equal(record.quality.maxGapMs, q.maxGapMs);
  assert.equal(record.quality.over1500, q.overLimit);
  return q;
}

function assertEmpty(point) {
  assert.deepEqual([point.managed, point.style, point.buttons], [0, 0, 0]);
  assert.ok(point.ready && point.role && point.sameMarkup && point.original && !point.visible);
}

function checkDoubleView(r) {
  const o = r.observations;
  assert.ok(r.exactExecutable && r.distinctPages && r.sameTargetsAtEnd && r.listenerGone);
  assert.equal(Object.keys(o).length, 16);
  for (let i = 0; i < 5; i++) assertEmpty(o["sample" + i + "-main"]);
  assert.equal(o["sample0-main"].registered, 0);
  for (const [version, color] of [["1", "rgb(12, 67, 91)"], ["2", "rgb(77, 23, 119)"]]) {
    for (const [op, clicks] of [["apply", "0"], ["click", "1"]]) {
      const v = o[op + version + "-main"];
      assert.ok(v.ready && v.role && v.visible && v.original);
      assert.deepEqual([v.managed, v.style, v.registered, v.buttons], [2, 1, 1, 1]);
      assert.deepEqual([v.version, v.color, v.clicks], [version, color, clicks]);
    }
  }
  for (const phase of ["before-other", "click1-other", "click2-other", "removed-main",
    "removed-other", "absent-main", "absent-other"]) {
    assertEmpty(o[phase]);
    assert.equal(o[phase].registered, 0);
  }
}

test("the two-view fixture retains the aborted first run and verifies both versions and the control page", () => {
  const [a, b] = swift.runs;
  assert.equal(swift.windowShown, false);
  assert.equal(a.record.cliSha256, cli);
  assert.equal(a.record.fixtureSha256, b.record.fixtureSha256);
  assert.equal(a.record.sourceSha256, b.record.sourceSha256);
  assert.ok(!a.record.passed && a.record.processGone && a.record.listenerGone);
  assert.equal(a.record.actions.length, 0);
  assert.deepEqual(a.record.observations, {});
  assert.deepEqual(a.sequenceQuality, observationQuality([]));
  assert.deepEqual(b.sequenceQuality, assertLifecycle(b.record, b.record.samplesMs));
  checkDoubleView(b.record);
  for (const change of [
    r => r.observations["click1-other"].managed = 2,
    r => r.observations["apply2-main"].version = "1",
    r => r.observations["click2-main"].clicks = "0",
    r => r.observations["removed-main"].registered = 1,
    r => r.sameTargetsAtEnd = false,
  ]) {
    const copy = structuredClone(b.record);
    change(copy);
    assert.throws(() => checkDoubleView(copy), assert.AssertionError);
  }
});

function checkHome(r) {
  assert.ok(!r.existing && r.exact && r.unique && r.pages === 1 && r.localHome);
  assert.ok(r.sameTargetAtEnd && r.normalQuitAccepted && r.listenersGone && r.noInstance);
  assert.equal(r.extraListeners, 1);
  assert.equal(r.actions.filter(a => a.op === "click" && a.ownButton).length, 1);
  assert.deepEqual(r.observations.map(p => p.phase),
    [...Array(5).fill("initial"), "A0", "A1", "B0", "removed", "absent"]);
  for (const p of r.observations) {
    assert.ok(p.home && p.title && p.ready && p.webkit && p.nativeButtons && p.sameDocument && p.sameHomeText);
    const set = ["A0", "A1", "B0"].includes(p.phase);
    assert.deepEqual([p.buttons, p.roots, p.styles], Array(3).fill(+set));
    assert.equal(p.visible, set);
    assert.equal(p.text, set ? p.phase : null);
    assert.equal(p.background, set ? "rgb(76, 85, 213)" : null);
  }
  assert.deepEqual(r.observations.filter(p => p.registered !== undefined).map(p => p.registered), [0, 1, 1, 0, 0]);
}

test("the Tauri application has a distinct CLI run on the same upstream source, with no WebDriver client", () => {
  const prior = load("t130/distribution").items.find(v => v.id === "N133");
  assert.ok(!board.usesWebDriver && !board.release && board.build.unchanged && board.build.linksWebKit);
  assert.equal(board.build.commit, prior.commit);
  assert.ok(board.record.standaloneSignature && board.build.bundledExecutableEqualsBuild);
  assert.equal(board.build.programSigned, false);
  assert.match(board.sha, digest);
  assert.equal(board.record.executableSha256, board.build.binary);
  assert.equal(board.record.bundle, board.build.bundle);
  assert.deepEqual(board.record.classification, ["system-webview", "wkwebview"]);
  assert.deepEqual(board.quality, assertLifecycle(board.record, board.relativePoints));
  checkHome(board.record);
  for (const change of [
    r => r.observations[6].text = "A0", r => r.observations[7].roots = 2,
    r => r.observations[8].sameHomeText = false, r => r.listenersGone = false,
  ]) {
    const copy = structuredClone(board.record);
    change(copy);
    assert.throws(() => checkHome(copy), assert.AssertionError);
  }
});
