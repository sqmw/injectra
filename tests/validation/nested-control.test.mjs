// Only the project's Electron fixture has CLI receipts. Never count it as W04-WIN.
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const runs = JSON.parse(readFileSync(
  new URL("../../docs/validation/t122/vscode/nested-control.json", import.meta.url), "utf8",
));
const empty = [true, 0, 0, null, null, 0];
const applied = count => [true, 2, 1, count, "rgb(17, 24, 39)", 1];
const expected = {
  initial: empty, refused: empty, A: applied("0"), click: applied("1"),
  B: [true, 2, 1, "0", "rgb(76, 85, 213)", 1], remove: empty,
};

function verify(run, selected) {
  assert.equal(run.selected, selected);
  assert.deepEqual(run.roles, ["workbenchControl", "neighbor", "restricted", "embedded", "crossOrigin"]);
  assert.equal(run.keys.length, run.roles.length);
  assert.ok(run.own && run.verified === 15 && run.readyMs <= 60000);
  const t = run.track;
  assert.ok(t.length >= 5 && t[0] >= 0 && t.at(-1) <= 15000 && t.at(-1) - t[0] >= 4000);
  assert.ok(t.slice(1).every((at, i) => at > t[i] && at - t[i] <= 1500));
  assert.deepEqual(run.negative, ["TargetNotFound", "NotExecuted", 3]);
  assert.deepEqual([run.apply, run.update, run.remove], ["applied", "updated", "removed"]);
  assert.deepEqual(run.steps.map(s => s.name), Object.keys(expected));
  for (const { name, targets } of run.steps) {
    assert.equal(targets.length, run.roles.length);
    for (const [i, role] of run.roles.entries()) {
      assert.deepEqual(targets[i], i === selected ? expected[name] : empty, [run.run, name, role].join(" "));
    }
  }
  assert.deepEqual(run.exited, [0, null]);
}

test("both fixture launches rebind five targets and change only the chosen document", () => {
  assert.equal(runs.length, 2);
  assert.ok(Date.parse(runs[0].end) < Date.parse(runs[1].start));
  assert.equal(new Set(runs.flatMap(r => r.keys)).size, 10);
  assert.ok(runs.every(r => r.lastIncomplete.total === 1 && r.calls === 82));
  verify(runs[0], 0);
  verify(runs[1], 3);
});

test("detect leaks into another document, stale counter, and leftovers even with successful replies", () => {
  for (const change of [
    r => r.steps[1].targets[3] = applied("0"),
    r => r.steps[2].targets[0] = applied("0"),
    r => r.steps[3].targets[4][1]++,
    r => r.steps[4].targets[3][3] = "1",
    r => r.steps[5].targets[3][5]++,
    r => r.steps[5].targets.pop(),
  ]) {
    const run = structuredClone(runs[1]);
    change(run);
    assert.throws(() => verify(run, 3), assert.AssertionError);
  }
});
