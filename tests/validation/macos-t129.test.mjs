import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const load = name => JSON.parse(readFileSync(new URL("../../docs/validation/t129/" + name + ".json", import.meta.url)));
const oldRows = readFileSync(new URL("../../docs/validation/t128/results.csv", import.meta.url), "utf8")
  .trimEnd().split("\n").slice(1).map(line => line.slice(1, -1).split('","'));
const { rows, summary, combined } = load("results");
const pool = load("selection");
const packages = load("packages");
const first = load("cli-first").runs;
const recovered = load("followup-recovery");

function totals(group) {
  const count = pred => group.filter(pred).length;
  const values = ["完整通过", "部分通过", "明确失败", "未验证"].map(value => count(r => r.outcome === value));
  const [complete, partial, failed, untested] = values;
  assert.equal(values.reduce((n, v) => n + v, 0), group.length);
  return { selected: group.length, installed: count(r => r.installed), launched: count(r => r.launched),
    submitted: count(r => r.submitted), complete, partial, failed, untested };
}

test("T-129 counts one outcome per ID and never promotes document-only comparisons into CLI results", () => {
  assert.deepEqual(rows.map(r => r.id), pool.map(r => r.id));
  assert.deepEqual(totals(rows), summary);
  for (const [i, r] of rows.entries()) {
    const selection = pool[i], pkg = packages[i];
    assert.equal(r.product, selection.name);
    assert.equal(pkg.id, selection.id);
    assert.equal(r.installed, pkg.installed);
    assert.ok(pkg.actualDigestMatched && selection.sha256 === pkg.hash);
    assert.equal(r.prior, selection.prior);
    assert.equal(r.first === "完整通过", first.some(a => a.id === r.id));
    assert.equal(r.outcome !== "未验证", r.submitted);
    if (r.submitted) assert.ok(r.launched && r.installed);
    if (r.runtime === "通过") assert.ok(!r.submitted && r.disposition === "QA 保留");
    if (r.disposition === "已卸载") assert.ok(recovered.runs.some(a => a.id === r.id));
    if (!r.installed) assert.ok(!r.launched && r.disposition === "未安装");
    assert.ok(r.reason && r.observations.length);
  }
  assert.equal(rows.filter(r => r.host === "Tauri").length, 1);
  assert.deepEqual(rows.filter(r => r.engine === "Gecko").map(r => r.id), ["N006", "N008"]);
  const unchanged = oldRows.filter(row => !pool.some(r => r.prior === row[0]))
    .map(row => ({ installed: row[6] === "1", launched: row[7] === "1", submitted: row[8] === "1", outcome: row[11] }));
  assert.equal(unchanged.length, 83);
  assert.deepEqual(totals([...unchanged, ...rows]), combined);
  assert.equal(combined.selected, 91);
});

test("new and carried-forward removal evidence reconcile to the QA app count", () => {
  const old = load("recovery");
  const { volume, runs } = recovered;
  const proof = packages.find(item => item.id === "N008").rechecked;
  assert.equal(proof.files, proof.observed);
  assert.ok(proof.originalMatched && proof.unchangedInode && proof.verified && proof.detached);
  assert.equal(proof.differences, 0);
  const oldIDs = old.facts.filter(r => r.removal).map(r => r.id);
  assert.equal(oldIDs.length, 17);
  let bytes = old.after.apps, windows = old.after.netWindows;
  const seen = new Set(oldIDs);
  for (const v of runs) {
    const row = rows.find(r => r.id === v.id), a = v.record;
    assert.equal(row.outcome, "完整通过");
    assert.equal(row.disposition, "已卸载");
    assert.ok(!seen.has(row.prior ?? row.id));
    seen.add(row.prior ?? row.id);
    assert.ok(a.idle && a.priorMatch && a.verified && a.archived && a.cleanup);
    assert.ok(a.packageGone && a.receiptGone && a.removed && !a.runningAfter && a.code === 0);
    assert.equal(a.bundle, packages.find(p => p.id === v.id).bundle);
    assert.equal(a.net, a.afterFree - a.beforeFree);
    bytes += a.appBytes;
    windows += a.net;
  }
  assert.equal(volume.count, seen.size);
  assert.equal(volume.allocated, bytes);
  assert.equal(volume.windows, windows);
  assert.equal(volume.net, volume.after - volume.before);
  assert.equal(volume.before, old.before.free);
  assert.equal(volume.qaLeft, old.before.oldCount + rows.filter(r => !r.prior && r.installed).length - volume.count);
});

test("the Orion QA instance actually quit after the initial negative check", () => {
  const state = load("extra").orionFinal.record;
  assert.ok(state.matchedOriginalInstance && state.remainingOwnedMarker);
  assert.ok(state.onlyOwnedLoopbackTabs === 2 && state.afterFirstClose === 1);
  assert.ok(state.warningPreferenceUnchanged && state.quitConfirmed && state.afterAbsent && !state.forceQuit);
});

test("all eight final states agree with app presence and the non-submission evidence", () => {
  const { wpsEvidence, phoenixFinal, finalPresence } = load("extra");
  assert.equal(finalPresence.snapshot.length, rows.length);
  for (const [i, app] of finalPresence.snapshot.entries()) {
    assert.equal(app.id, rows[i].id);
    assert.equal(app.present, rows[i].disposition === "QA 保留");
    assert.equal(app.running, false);
    if (app.present) assert.equal(app.matching, true);
  }
  assert.ok(phoenixFinal.record.afterAbsent && phoenixFinal.record.fixtureUnchanged);
  assert.equal(phoenixFinal.record.unrelatedFolderOpened, false);
  const wps = wpsEvidence.record;
  assert.ok(!wps.launched && !wps.connected && !wps.submitted);
  assert.equal(wps.component.dynamicEngine, null);
  assert.equal(wps.helper.host_family, "cef");
  assert.equal(rows.find(r => r.id === "N007").engine, "未动态确认");
  const pkg = packages.find(r => r.id === "N007");
  assert.equal(pkg.bundle, wps.bundle);
  assert.ok(pkg.brew.every(r => !r.present));
  assert.ok(pkg.direct.detached && pkg.direct.installed.signed && pkg.direct.installed.accepted);
});

test("the aggregate counts products across engines without re-adding CEF, Qt or Tauri", () => {
  const all = oldRows.filter(r => !pool.some(v => v.prior === r[0])).map(r => ({
    engine: r[15] === "未确认" ? "未动态确认" : r[15], outcome: r[11], submitted: r[8] === "1",
  })).concat(rows);
  for (const [name, expected] of [
    ["Chromium", [36, 28, 24, 3, 1, 8]], ["Gecko", [5, 5, 5, 0, 0, 0]],
    ["WebKit", [2, 0, 0, 0, 0, 2]], ["未动态确认", [48, 0, 0, 0, 0, 48]],
  ]) {
    const a = totals(all.filter(r => r.engine === name));
    assert.deepEqual([a.selected, a.submitted, a.complete, a.partial, a.failed, a.untested], expected);
  }
});
