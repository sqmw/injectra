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

test("NW.js supports static identification here, independent of the system execution assessment", () => {
  const { others } = load("t131/nwjs");
  assert.equal(others.length, 5);
  assert.equal(new Set(others.map(r => r.bundle)).size, 5);
  for (const app of others) {
    const p = app.inspection;
    assert.equal(p.cliSHA256, cli);
    assert.equal(p.exitCode, 0);
    assert.ok(p.ok && p.staticOnly && !p.installed && !p.launched && !p.submitted);
    assert.deepEqual([p.host_family, p.engine], ["nwjs", "chromium"]);
    assert.ok(p.supported_routes.includes("cdp") && !p.routeVerified);
    assert.ok(!app.accepted && app.assessmentExit !== 0);
    assert.match(app.observed, digest);
    if (app.expected) assert.equal(app.observed, app.expected);
    for (const hash of Object.values(app.sourceRecords)) assert.match(hash, digest);
  }
  assert.deepEqual(others.filter(a => !a.expected).map(a => a.id), ["N140"]);
  const pd = others.find(a => a.id === "N139");
  assert.equal(pd.signatureExit, 0);
  assert.ok(pd.explicitRejection && pd.inspection.detached);
  assert.equal(pd.inspection.filenameLabel, "AppleSilicon");
  assert.equal(pd.arch, "x86_64");
  const purr = others.find(a => a.id === "N137");
  assert.ok(purr.firstIssue && purr.inspection.detached && purr.sourceRecords.review);
});

test("six consecutive Pinegrow discoveries do not constitute a submitted panel", () => {
  const { pinegrow: [a, b] } = load("t131/nwjs");
  for (const row of [a, b]) {
    const r = row.record;
    assert.equal(r.cliSha, cli);
    assert.ok(r.unique && r.identity && r.signature && r.frameworkLoaded && r.inspection.exactExecutable);
    assert.equal(r.inspection.family, "nwjs");
    assert.equal(r.inspection.engine, "chromium");
    assert.ok(!r.attached && !r.submitted && r.normalQuitRequested && r.listenerGone && r.recheckedGone);
    assert.equal(r.remaining, 0);
    assert.deepEqual(row.quality, observationQuality(r.points.map(p => p.elapsedMs)));
  }
  assert.equal(a.quality.status, "missing");
  assert.equal(a.record.points.length, 0);
  const [first, ...steady] = b.record.points;
  assert.equal(first.count, 0);
  assert.ok(first.sameOwner && first.exit === 0);
  assert.equal(steady.length, 6);
  assert.ok(steady.every(p => p.exit === 0 && p.sameOwner && p.count === 1 && p.sameTarget && p.local && p.product));
  assert.deepEqual(b.oneTargetQuality, observationQuality(steady.map(p => p.elapsedMs)));
  assert.equal(b.oneTargetSpan, steady.at(-1).elapsedMs - steady[0].elapsedMs);
});

test("recovery covers both owned fixture builds and exactly one upstream application build", () => {
  const cleanup = load("t131/cleanup");
  assert.ok(cleanup.exited && cleanup.gone && !cleanup.installed && cleanup.sourceUnchanged &&
    cleanup.oldCacheKept && cleanup.finalSourceUnchanged);
  assert.deepEqual(cleanup.packages.map(p => p.digest),
    [...swift.runs.map(r => r.record.fixtureSha256), board.record.executableSha256]);
  const [one, two] = cleanup.packages;
  assert.equal(cleanup.buildBytesReclaimed, one.bytes + two.bytes + cleanup.targetBefore - cleanup.targetAfter);
  assert.equal(cleanup.net, cleanup.afterFree - cleanup.beforeFree);
  const { after } = load("t131/nwjs");
  assert.ok(after.closed && after.mountedImagesGone && after.qaBuildsRemoved);
  assert.equal(after.qaCountBefore, after.qaCountAfter);
});

test("bd board advances from SDK-only to formal CLI once, excluding the standalone fixture", () => {
  const { products, separateFixtures, rows, acrossBatches } = load("t131/results");
  const appRows = rows.filter(r => r.kind !== "独立测试宿主");
  const added = appRows.filter(r => !r.prior);
  const prior = load("t130/results").rows;
  const base = load("t129/results").combined;
  const formerNew = prior.filter(r => r.comparison === "新增");
  const earlierSubmitted = base.submitted + formerNew.filter(r => r.cli !== "未提交").length;
  assert.equal(rows.length - appRows.length, separateFixtures);
  assert.deepEqual(appRows.filter(r => r.submitted).map(r => r.id), ["N133"]);
  assert.equal(prior.find(r => r.id === "N133").cli, "未提交");
  assert.equal(prior.find(r => r.id === "N133").submitted, 1);
  assert.ok(added.every(a => !prior.some(p => p.id === a.id) && !a.submitted));
  assert.deepEqual(added.map(r => r.id), load("t131/nwjs").others.map(r => r.id));
  assert.equal(products.added, added.length);
  assert.equal(products.selected, appRows.length);
  for (const prop of ["launched", "submitted", "passed"]) {
    assert.equal(products[prop], appRows.filter(r => r[prop]).length);
  }
  assert.equal(products.notVerified, appRows.filter(r => !r.submitted).length);
  assert.equal(acrossBatches.selected, base.selected + formerNew.length + added.length);
  assert.equal(acrossBatches.launched, base.launched + formerNew.filter(r => r.launched).length);
  assert.equal(acrossBatches.submitted, earlierSubmitted + 1);
  assert.equal(acrossBatches.passed, base.complete + 1);
  assert.equal(acrossBatches.partial + acrossBatches.passed + acrossBatches.failed, acrossBatches.submitted);
  assert.equal(acrossBatches.notVerified, acrossBatches.selected - acrossBatches.submitted);
});
