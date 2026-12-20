import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const read = name => readFileSync(new URL("../../docs/validation/" + name, import.meta.url), "utf8");
const load = name => JSON.parse(read("t135/" + name + ".json"));
const cli = JSON.parse(read("t133/eligibility.json")).cli;
const hash = /^[a-f0-9]{64}$/;

function verifyRun(row, id, role) {
  assert.equal(row.id, id);
  assert.equal(row.cliSha, cli);
  assert.match(row.sha256, hash);
  assert.match(row.receiptSha256, hash);
  assert.ok(row.idle && row.launched && row.owner && row.loadedFramework && row.submitted);
  assert.ok(row.same && row.cleaned && row.restored && row.closed && row.gone);
  assert.equal(row.exit, 0);
  const times = row.points.map(p => p.ms);
  assert.ok(times.length >= 5 && times.at(-1) <= 15000);
  assert.equal(row.span, times.at(-1) - times[0]);
  assert.ok(row.span >= 4000);
  const gaps = times.slice(1).map((t, i) => t - times[i]);
  assert.ok(gaps.every(n => n > 0));
  assert.equal(row.quality.max, Math.max(...gaps));
  assert.equal(row.quality.gaps.length, gaps.filter(n => n > 1500).length);
  assert.ok(row.after.identity);
  for (const p of [...row.points, row.after]) {
    assert.equal(p.role, role);
    assert.equal(p.identity, row.after.identity);
    assert.ok(p.unique && p.view.body && p.view.complete && p.view.structure && p.view.visible);
    assert.equal(p.view.blocked, false);
    assert.equal(p.view.panels, 0);
  }
  assert.equal(row.sameId, true);
  assert.deepEqual(row.ops, ["applied", "updated", "removed", "absent"]);
  const { before, mounted, interaction, updated, after, final } = row.observations;
  assert.deepEqual([before, mounted, interaction, updated, after, final].map(p => p.nodes), [0, 2, 2, 2, 0, 0]);
  assert.deepEqual([mounted, interaction, updated].map(p => p.clicks), ["0", "1", "0"]);
  assert.deepEqual(before, after);
  assert.deepEqual(after, final);
  assert.equal(mounted.background, "rgb(76, 85, 213)");
  assert.equal(interaction.background, mounted.background);
  if (row.file !== "qa/M060-first.json") {
    assert.deepEqual([mounted.marker, interaction.marker, updated.marker], ["A", "A", "B"]);
    for (const p of [mounted, interaction, updated]) assert.ok(p.roots === 1 && p.styles === 1);
  }
}

function verifyRestart(a, b) {
  assert.ok(Date.parse(a.end) <= Date.parse(b.start));
  assert.notEqual(a.instance, b.instance);
  assert.notEqual(a.after.identity, b.after.identity);
  for (const key of ["bundle", "build", "version", "host", "chromium"]) assert.equal(a[key], b[key]);
}

test("M060 CEF application page passes, including an independent relaunch and distinguishable revisions", () => {
  const rows = load("music");
  assert.equal(rows.length, 2);
  for (const r of rows) {
    verifyRun(r, "M060", "orpheus main app");
    assert.equal(r.bundle, "com.netease.163music");
    assert.equal(r.host, "CEF");
    assert.equal(r.chromium, "Chrome/120.0.0.0");
    assert.equal(r.observations.updated.background, r.observations.mounted.background);
  }
  verifyRestart(...rows);
});

test("M044 keeps the ambiguous first run and verifies only the visible deck table on later runs", () => {
  const [first, review, restart] = load("anki");
  assert.equal(first.submitted, false);
  assert.equal(first.stage, "page");
  assert.ok(first.closed && first.gone && first.restored && first.exit === 0);
  assert.equal(first.unresolved.length, 15);
  for (const p of first.unresolved) {
    assert.equal(p.pages, 3);
    assert.equal(p.candidates, 2);
    assert.equal(p.visibleMatches, 1);
  }
  assert.ok(Date.parse(first.end) <= Date.parse(review.start));
  for (const r of [review, restart]) {
    verifyRun(r, "M044", "deck browser");
    assert.equal(r.bundle, "net.ankiweb.anki");
    assert.equal(r.host, "QtWebEngine");
    assert.equal(r.qtVersion, "QtWebEngine/6.11.2");
    assert.equal(r.chromium, "Chrome/140.0.0.0");
    assert.equal(r.observations.updated.background, r.observations.mounted.background);
    for (const p of [...r.points, r.after]) {
      assert.equal(p.pages, 3);
      assert.equal(p.view.deckTable, true);
    }
  }
  verifyRestart(review, restart);
});

test("ordinary WebKit packages have static route results only, including both Tauri products", () => {
  const rows = load("webkit");
  assert.deepEqual(rows.map(r => r.id).sort(), ["M004", "M007", "M031"]);
  assert.equal(rows.filter(r => r.framework?.startsWith("Tauri")).length, 2);
  for (const r of rows) {
    assert.ok(r.signed && r.bundle && r.version && r.build);
    assert.equal(r.cliSha, cli);
    assert.match(r.sha256, hash);
    assert.match(r.inspectSha, hash);
    assert.equal(r.engineHint, "wkwebview");
    assert.equal(r.reason, "hardened_runtime_blocks_dyld");
    assert.deepEqual([r.supported, r.launched, r.submitted], [false, false, false]);
  }
});

test("only the QA Anki install was removed, after the matching receipt and final clean exit", () => {
  const r = load("recovery");
  const origin = JSON.parse(read("t129/recovery.json")).facts.find(f => f.id === "M044");
  assert.ok(origin.installedByQA && origin.originalAbsent && r.originalAbsent && r.identityMatched);
  assert.equal(r.id, origin.id);
  const last = load("anki").at(-1);
  for (const p of [r.before, r.pre]) {
    assert.ok(p.signatureOk && !p.duplicate && !p.running && !p.preexisting && p.spotlight);
    assert.equal(p.bundle, last.bundle);
    assert.equal(p.version, last.version);
    assert.equal(p.receipt, origin.installedReceiptHash);
    assert.ok(p.appBytes > 0);
  }
  assert.ok(Date.parse(r.pre.lastUsed) <= Date.parse(last.end));
  assert.ok(Date.parse(last.end) <= Date.parse(r.pre.time));
  assert.ok(r.removed && r.receiptGone && !r.runningAfter && r.code === 0);
  assert.equal(r.afterFreeBytes - r.pre.freeBytes, r.volumeDelta);
  assert.match(r.recordSha, hash);
  assert.match(r.logSha256, hash);
});

test("the five reviewed IDs reconcile with all 106 prior products and both exports", () => {
  const snapshot = name => JSON.parse(read(name + "/report.html").match(/id="snapshot">(.*?)<\/script>/s)[1]);
  const old = snapshot("t134");
  const { products, history } = snapshot("t135");
  const results = load("results");
  const table = read("t135/matrix.csv").trimEnd().split("\n").slice(1);
  assert.deepEqual(history, old.history);
  assert.equal(table.length, 106);
  assert.deepEqual(products.map(p => p.id), old.products.map(p => p.id));
  assert.deepEqual(products.filter(p => p.target).map(p => p.id), ["M004", "M007", "M031", "M044", "M060"]);
  for (const [i, p] of products.entries()) {
    const prev = old.products[i];
    assert.equal(p.prior, prev.verdict);
    if (!p.target) {
      assert.deepEqual(p, { ...prev, target: false, prior: prev.verdict, priority: "沿用基线" });
    } else {
      assert.equal(p.prior, "未验证");
      const item = results.products.find(r => r.id === p.id);
      for (const [k, v] of Object.entries(item)) assert.equal(p[k], v);
      const rows = JSON.parse(read("t135/" + p.evidence)).filter(r => r.id === p.id);
      assert.ok(rows.length && rows.every(r => r.version === p.version));
      assert.equal(p.launched, rows.some(r => r.launched));
      assert.equal(p.submitted, rows.some(r => r.submitted));
      assert.equal(p.first, rows[0].submitted ? "完整通过" : "未验证");
      assert.equal(p.verdict, p.submitted ? "完整通过" : "未验证");
      assert.equal(p.engine, p.submitted ? "Chromium" : "未动态确认");
    }
    const fields = table[i].slice(1, -1).split('","').map(v => v.replaceAll('""', '"'));
    assert.deepEqual(fields, [
      p.id, p.alias, p.name, p.version, p.category, p.cask, p.rank, p.tier, p.build, p.host,
      p.engine, p.layer, +p.launched, +p.submitted, p.first, p.verdict, p.group, p.note, p.other,
      p.trigger, p.kept, p.history, +p.historicalMatch, p.batch, p.prior, p.priority,
    ].map(v => String(v ?? "")));
  }
  const count = pred => products.filter(pred).length;
  assert.deepEqual(Object.values(results.totals), [
    products.length, count(p => p.launched), count(p => p.submitted),
    ...["完整通过", "部分通过", "明确失败", "未验证"].map(v => count(p => p.verdict === v)),
  ]);
  assert.deepEqual(Object.values(results.totals), [106, 56, 41, 35, 4, 2, 65]);
  const full = products.filter(p => p.verdict === "完整通过");
  assert.equal(full.filter(p => p.host === "CEF").length, 2);
  assert.equal(full.filter(p => p.host.includes("QtWebEngine")).length, 3);
  assert.equal(full.filter(p => p.engine === "Chromium").length, 29);
  for (const file of ["music.json", "anki.json", "webkit.json", "recovery.json", "results.json", "matrix.csv", "report.html"])
    assert.doesNotMatch(read("t135/" + file), /<script\s+src=|\/Users\/|127\.0\.0\.1|localhost:|file:\/\/|"(?:pid|port|password|token|secret)"\s*:/i);
});
