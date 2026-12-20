import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { observationQuality } from "./observation-quality.mjs";

const read = name => JSON.parse(readFileSync(new URL("../../docs/validation/t130/" + name + ".json", import.meta.url)));
const distribution = read("distribution");
const cmux = read("cmux");
const digest = /^[a-f0-9]{64}$/;
const ids = ["N130", "N131", "N132", "N133"];

test("signed installation, two non-executed images and a source test build are different cases", () => {
  assert.deepEqual(distribution.items.map(x => x.id), ids);
  const [release, inav, beta, board] = distribution.items;
  for (const app of [release, inav, beta]) {
    assert.equal(app.existing, false);
    assert.match(app.sha256, digest);
    assert.equal(app.observed, app.sha256);
    assert.ok(app.package.detached);
  }
  assert.ok(release.package.present && release.package.originalAbsent && release.package.notarized && release.package.accepted);
  assert.ok(inav.package.electron && !inav.package.nwjs);
  assert.ok(beta.package.nwjs && !beta.package.electron && beta.package.rejected);
  for (const { package: pkg } of [inav, beta]) {
    assert.ok(!pkg.signature && !pkg.accepted && !pkg.installed && !pkg.launched && !pkg.submitted);
  }
  assert.equal(board.commit, board.built.commit);
  assert.ok(board.built.unmodified && board.built.linksWebkit && !board.prefs && !board.existing);
  for (const file of ["A.js", "B.js", "list.js", "remove.js"]) assert.match(distribution.sdk.artifacts[file], digest);
});

test("all cmux attempts preserve their original stage and individual sampling windows", () => {
  assert.equal(cmux.formalCli, false);
  assert.deepEqual(cmux.runs.map(q => q.stoppedAt), ["initial", "list", "list", "B", "list", null]);
  const prior = cmux.runs[3];
  assert.ok(prior.rows.some(r => r.stage === "error" && r.value.phase === "B"));
  assert.ok(!prior.rows.some(r => r.stage === "done"));
  for (const attempt of cmux.runs) {
    assert.match(attempt.sha, digest);
    assert.ok(attempt.tabClosed && attempt.closed);
    for (const group of attempt.groups) {
      assert.deepEqual(group.ms, attempt.rows.filter(r => r.stage === group.stage).map(r => r.ms));
      assert.deepEqual(group.quality, observationQuality(group.ms));
    }
  }
  const end = cmux.exit.facts;
  assert.ok(end.cmuxAbsent && end.qaRunnerAbsent && end.linkedWebKit);
});

function checkExternal(run) {
  const { rows, groups } = run;
  const selected = stage => rows.filter(p => p.stage === stage).map(p => p.value);
  const expected = ["initial", "A0", "A1", "B0", "restore"];
  assert.deepEqual(groups.map(p => p.stage), expected);
  for (const { stage, ms } of groups) {
    if (stage !== "restore") assert.ok(ms.length >= 5 && ms.at(-1) - ms[0] >= 4000);
    const present = ["A0", "A1", "B0"].includes(stage);
    for (const state of selected(stage)) {
      assert.ok(state.owned && state.webkit && state.wk && !state.chrome);
      assert.equal(state.scripts, 0);
      assert.equal(state.buttons, +present);
      assert.equal(state.styles, +present);
      assert.equal(state.visible, present);
      assert.equal(state.original, !present);
      assert.equal(state.label, present ? stage : "");
      if (present) assert.equal(state.color, "rgb(76, 85, 213)");
    }
  }
  const actions = [...selected("A"), ...selected("B"), ...selected("remove")];
  assert.deepEqual(actions.map(s => s.status), ["applied", "updated", "removed", "absent"]);
  assert.ok(actions.every(a => a.id === "t130-owned-panel"));
  const registry = selected("list").filter(Boolean).map(r => r.bundles);
  assert.deepEqual(registry.map(s => s.length), [0, 1, 1, 1, 0, 0]);
  assert.ok(registry.flat().every(s => s.id === actions[0].id && s.nodes === 2 && s.cleanups === 1));
  assert.deepEqual(selected("error").map(s => s.phase), ["list"]);
  assert.ok(selected("reconcile")[0].original);
  assert.deepEqual(selected("done"), [true]);
}

test("cmux requires an initially script-free owned page, a real state transition and recovery", () => {
  const good = cmux.runs.at(-1);
  checkExternal(good);
  for (const [stage, field, value] of [
    ["initial", "scripts", 1], ["A0", "owned", false], ["A1", "label", "A0"],
    ["B0", "buttons", 2], ["B", "id", "other"], ["restore", "original", false],
  ]) {
    const copy = structuredClone(good);
    copy.rows.find(r => r.stage === stage).value[field] = value;
    assert.throws(() => checkExternal(copy), assert.AssertionError);
  }
});
