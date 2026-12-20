import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

// Offline audit of the first cleanup snapshot. No filesystem operations on applications.
const read = file => readFileSync(new URL("../../docs/validation/" + file, import.meta.url), "utf8");
const csv = file => read(file + ".csv").trim().split(/\r?\n/).slice(1).map(line => line.slice(1, -1).split('","'));
const { before, after, facts } = JSON.parse(read("t129/recovery.json"));
const status = csv("t128/results");
const dist = csv("t128/distribution");
const audit = csv("t129/recovery");
const { runs } = JSON.parse(read("t128/proof.json"));
const digest = /^[a-f0-9]{64}$/;

test("the initial cleanup reconciles all and only new T-128 packages", () => {
  const added = dist.filter(row => ["Homebrew", "上游直接安装"].includes(row[1]));
  assert.equal(added.length, 46);
  assert.equal(new Set(added.map(row => row[6])).size, added.length);
  assert.deepEqual(facts.map(r => r.id), added.map(row => row[0]));
  assert.deepEqual(audit.map(row => row[0]), facts.map(r => r.id));
  for (const [i, r] of facts.entries()) {
    const app = added[i], row = audit[i], end = status.find(item => item[0] === r.id);
    assert.deepEqual(row.slice(1, 6), [end[1], app[5], app[6], app[1], end[11]]);
    assert.ok(r.originalAbsent && r.installedByQA);
    assert.deepEqual(row.slice(6, 10), ["1", "1", "1", String(+r.busy)]);
    for (const hash of [r.recordSha, r.installedReceiptHash, r.installLogHash]) assert.match(hash, digest);
    assert.equal(row[12], r.reason);
    assert.equal(r.afterPresent, !r.removal);
    assert.equal(row[15], String(+r.afterPresent));
    if (!r.removal) {
      assert.equal(row[11], "保留");
      assert.equal(row[14], "");
      continue;
    }
    const action = r.removal;
    assert.equal(end[11], "完整通过");
    assert.ok(!r.busy && !r.laterUse && !r.duplicate && r.archived);
    const receipts = runs.filter(run => run.id === r.id);
    assert.ok(receipts.some(run => run.outcome === "pass" && run.submitted && run.cleaned && run.samePage && run.absent));
    assert.ok(receipts.every(run => !run.launched || run.restored));
    assert.deepEqual([action.id, action.name, action.version, action.bundle], row.slice(0, 4));
    assert.equal(action.receiptHash, r.installedReceiptHash);
    assert.ok(action.priorMatch && action.idle && action.verified && action.archived && action.cleanup);
    assert.ok(action.packageGone && action.receiptGone && !action.runningAfter && action.removed);
    assert.equal(action.code, 0);
    assert.equal(row[11], "已卸载");
    assert.equal(Number(row[13]), action.appBytes);
    assert.equal(Number(row[14]), action.afterFree - action.beforeFree);
    assert.equal(action.net, Number(row[14]));
    for (const hash of [r.preSha, r.removalSha, action.logHash]) assert.match(hash, digest);
  }
  assert.deepEqual(audit.filter(row => row[5] === "完整通过" && row[11] === "保留").map(row => row[0]), ["M009", "M041"]);
});

test("allocated bytes, each operation's volume delta and the whole interval remain independent", () => {
  const actions = facts.filter(r => r.removal).map(r => r.removal);
  assert.equal(actions.length, 17);
  assert.equal(before.oldCount, facts.length);
  assert.equal(after.n, actions.length);
  assert.equal(after.remain, facts.length - actions.length);
  assert.equal(after.apps, actions.reduce((sum, a) => sum + a.appBytes, 0));
  assert.equal(after.netWindows, actions.reduce((sum, a) => sum + a.net, 0));
  assert.equal(after.netAll, after.free - before.free);
  assert.ok(actions.some(action => action.net < 0));
  let last = before.time;
  for (const action of actions) {
    assert.ok(action.started >= last && action.end >= action.started && action.end <= after.at);
    last = action.end;
  }
});
