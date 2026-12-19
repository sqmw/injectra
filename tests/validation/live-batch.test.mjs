// Replay T-123 receipts only. No app launch, user data lookup, or network access.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { reviewReadiness } from "./readiness.mjs";

const read = name => readFileSync(new URL("../../docs/validation/t123/" + name, import.meta.url), "utf8");
const { runs, inputs } = JSON.parse(read("proof.json"));
const native = JSON.parse(read("native.json"));
const passed = runs.filter(r => r.passed);
// The fixed inventory and run tables use one quoted record per line, with no embedded quotes.
function table(name) {
  const [head, ...rows] = read(name).trim().split(/\r?\n/).map(line => line.slice(1, -1).split('","'));
  for (const row of rows) assert.equal(row.length, head.length);
  return rows;
}
const index = table("runs.csv");
const results = table("results.csv");
const facts = table("facts.csv");
const series = r => r.samples.map(([at, i]) => ({ at, ...r.states[i] }));

test("account for all 51 positions, including version changes and deferred apps", () => {
  const baseline = table("../m8-v1/samples.csv");
  assert.equal(baseline.length, 51);
  assert.deepEqual(results.map(r => r.slice(0, 5)), baseline.map(r => [r[0], r[4], r[2], r[6], r[5]]));
  assert.deepEqual(["已验证", "仅原生", "跳过"].map(k => results.filter(r => r[9] === k).length), [7, 6, 38]);
  assert.deepEqual(results.filter(r => r[4] !== r[5] || r[5] !== r[6]).map(r => r[0]),
    ["P02-MAC", "P09-MAC", "P10-MAC", "P15-MAC"]);
  for (const row of results) {
    const n = passed.filter(r => r.id === row[0]).length;
    assert.equal(n, Number(row[13]));
    assert.equal(n, row[9] === "已验证" ? 2 : 0);
    assert.equal(index.some(r => r[0] === row[0]), row[9] !== "跳过");
    assert.ok(row[14] && (!Number(row[7]) || row[9] === "跳过"));
  }
});

test("every observation links to one run, with same-instance follow-ups kept separate", () => {
  assert.equal(index.length, 37);
  assert.equal(new Set(index.map(r => r[1])).size, index.length);
  assert.equal(native.runs.filter(r => r.previous).length, 4);
  for (const r of [...runs, ...native.runs]) {
    const row = index.find(x => x[1] === r.run);
    assert.equal(row[0], r.id);
    assert.equal(row[2], r.started);
    assert.equal(Number(row[11]), r.calls ?? 0);
    assert.match(row[15], /^[a-f0-9]{64}$/);
    if (r.previous) assert.ok(native.runs.some(n => n.run === r.previous && n.id === r.id && !n.close));
  }
  assert.equal(runs.length, 17);
  assert.equal(runs.reduce((total, r) => total + r.calls, 0), 1148);
  assert.equal(native.cleanup.temporaryJobs, 0);
  assert.deepEqual(native.cleanup.background, [["P06-WIN", 5], ["P08-WIN", 3], ["P14-WIN", 7]]);
  const figma = native.runs.find(r => r.id === "P09-WIN");
  assert.ok(figma.close && figma.after.windows === 0 && figma.after.remaining === 5);
});

test("the original 13 positions retain their IDs and exclude the supplementary reader", () => {
  const prior = table("../t120/results.csv").filter(row => row[6] === "未验证").map(row => row[0]);
  assert.equal(prior.length, 13);
  assert.deepEqual(table("../t121/results.csv").map(row => row[0]).sort(), prior.sort());
  const stillMissing = prior.filter(id => !passed.some(r => r.id === id));
  assert.deepEqual(stillMissing, [
    "P04-WIN", "P06-MAC", "P06-WIN", "P08-MAC", "P08-WIN",
    "P14-MAC", "P14-WIN", "P16-MAC", "P16-WIN", "W04-WIN",
  ]);
  assert.deepEqual(prior.filter(id => !stillMissing.includes(id)), ["P03-WIN", "P04-MAC", "P05-MAC"]);
});

test("replay every selection interval, including three non-writing Xmind attempts", () => {
  assert.equal(passed.length, 14);
  assert.equal(facts.length, 84);
  for (const r of runs) {
    assert.deepEqual(reviewReadiness(series(r)), r.readiness, r.run);
    assert.equal(r.readiness.qualified, r.passed);
    assert.ok(r.prepareMs <= 60000 && r.selectionMs <= 15000 && r.longest <= 30000);
    assert.ok(r.ownerSignal && r.remaining === 0 && !r.unknown && !r.remains);
    if (!r.closed) {
      assert.ok(r.exitRecheck.pidGone && r.exitRecheck.main === 0 && r.exitRecheck.helpers === 0);
      assert.equal(r.exitRecheck.hash, inputs.draw);
    }
    if (!r.passed) {
      assert.equal(r.id, "P04-MAC");
      assert.deepEqual(r.actions, []);
      assert.ok(!facts.some(x => x[1] === r.run));
    }
  }
  assert.deepEqual(runs.filter(r => !r.passed).map(r => r.readiness.reason),
    ["incomplete-set", "incomplete-set", "blocked"]);
});

test("each restart observes new target IDs, the same version, and the same test resource", () => {
  const lock = read("../m8-v1/lock.md");
  for (const digest of [inputs.cli.MAC, inputs.cli.WIN, inputs.content]) assert.ok(lock.includes(digest));
  for (const id of new Set(passed.map(r => r.id))) {
    const [first, second] = passed.filter(r => r.id === id);
    assert.equal(second.restartedFrom, first.run);
    assert.equal(first.app, second.app);
    assert.ok(Date.parse(first.ended) < Date.parse(second.started));
    assert.notEqual(second.selected, first.selected);
    assert.equal(first.doc, second.doc);
    if (first.doc) assert.ok(first.sameFile && second.sameFile);
    if (first.graph) assert.equal(second.graph.previous, first.run);
  }
});

const empty = ["true", "0", "0", "", "", "0", ""];
const panel = (count, rgb) => ["true", "2", "1", count, rgb, "1", "owned.t112"];
const steps = {
  before: empty, negative: empty,
  A: panel("0", "rgb(17, 24, 39)"), click: panel("1", "rgb(17, 24, 39)"),
  B: panel("0", "rgb(76, 85, 213)"), removed: empty,
};
function verifyActions(r, rows) {
  assert.deepEqual(r.actions, [
    ["apply", 3, "TargetNotFound", "NotExecuted"], ["apply", 0, "applied", null],
    ["apply", 0, "updated", null], ["remove", 0, "removed", null],
  ]);
  assert.deepEqual(r.replies, ["applied", "1", "updated", "removed"]);
  assert.equal(r.restored, true);
  assert.deepEqual(rows.map(x => x[2]), Object.keys(steps));
  for (const row of rows) {
    assert.deepEqual(row.slice(0, 2), [r.id, r.run]);
    assert.deepEqual(row.slice(3, 10), steps[row[2]]);
    assert.deepEqual(row.slice(10), r.id === "P04-MAC" ? ["2", "0|0"] : ["0", ""]);
  }
}
test("six independent page/list readings corroborate each successful run", () => {
  for (const r of passed) verifyActions(r, facts.filter(row => row[1] === r.run));
});

test("reject false success on negative control, stale counter, wrong color, peer leak or residue", () => {
  const r = passed.find(v => v.id === "P04-MAC");
  for (const [i, j, value] of [[1, 4, "2"], [3, 6, "0"], [4, 7, ""], [2, 11, "0|1"], [5, 8, "1"]]) {
    const rows = structuredClone(facts.filter(row => row[1] === r.run));
    rows[i][j] = value;
    assert.throws(() => verifyActions(r, rows), assert.AssertionError);
  }
});
