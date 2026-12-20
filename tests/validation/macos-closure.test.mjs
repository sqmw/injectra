import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import test from "node:test";

const docs = new URL("../../docs/", import.meta.url);
const raw = name => readFileSync(new URL("validation/" + name, docs), "utf8");
const load = name => JSON.parse(raw(name + ".json"));
const csv = name => raw(name + ".csv").trimEnd().split(/\r?\n/).slice(1)
  .map(line => line.slice(1, -1).split('","').map(s => s.replaceAll('""', '"')));
const { products, totals, rankSource } = load("t133/matrix");
const { candidates, single, storage, cli } = load("t133/eligibility");
const { history, outside } = load("t133/history");
const digest = /^[a-f0-9]{64}$/;

// Recreate the prior product map without reading the new report or any live machine state.
function baseline() {
  const index = new Map();
  const put = (id, start, sent, verdict) => index.set(id, [!!Number(start), !!Number(sent), verdict]);
  for (const r of csv("t128/results")) put(r[0], r[7], r[8], r[11]);
  for (const r of load("t129/results").rows) {
    if (r.prior) assert.ok(index.delete(r.prior));
    put(r.id, r.launched, r.submitted, r.outcome);
  }
  for (const r of load("t130/results").rows) {
    if (!index.has(r.id)) put(r.id, r.launched, false, "未验证");
  }
  for (const r of load("t131/results").rows) {
    if (r.kind !== "独立测试宿主") put(r.id, r.launched, r.submitted, r.passed ? "完整通过" : "未验证");
  }
  for (const r of load("t132/results").rows) {
    if (r.group === "新增") put(r.id, r.launched, r.submitted, r.cumulative);
    assert.equal(index.get(r.id)[2], r.cumulative);
  }
  return index;
}

const count = group => [
  group.length, group.filter(p => p.launched).length, group.filter(p => p.submitted).length,
  ...["完整通过", "部分通过", "明确失败", "未验证"].map(v => group.filter(p => p.verdict === v).length),
];

test("all 106 historical product IDs and results are retained, without fixture or SDK credit", () => {
  const prior = baseline();
  assert.deepEqual(products.map(p => p.id), [...prior.keys()].sort());
  for (const p of products) {
    assert.deepEqual([p.launched, p.submitted, p.verdict], prior.get(p.id), p.id);
    assert.ok(p.host && p.category && p.layer && p.version && p.trigger && p.batch && p.note);
    assert.equal(p.submitted, p.verdict !== "未验证");
  }
  assert.deepEqual(count(products), [106, 53, 37, 31, 4, 2, 69]);
  assert.deepEqual(Object.values(totals), count(products));
  assert.deepEqual(count(products), Object.values(load("t132/results").totals));
  assert.deepEqual(products.filter(p => p.alias).map(p => [p.id, p.alias]), [["N001", "M012"], ["N003", "M040"]]);
  assert.deepEqual(products.filter(p => p.verdict === "完整通过" && p.build !== "普通版").map(p => p.id), ["N133"]);
});

test("channel tiers and measured engines have separate denominators", () => {
  assert.ok(raw("t128/plan.md").includes(rankSource.sha256));
  assert.equal(rankSource.from, "2025-12-20");
  assert.equal(rankSource.to, "2026-12-20");
  for (const p of products) {
    const tier = p.rank == null ? "无匹配" : p.rank <= 100 ? "前100" :
      p.rank <= 500 ? "101–500" : p.rank <= 1500 ? "501–1500" : "1500以后";
    assert.equal(p.tier, tier);
    if (p.rank) assert.ok(p.cask);
  }
  assert.deepEqual(count(products.filter(p => p.rank && p.rank <= 500)), [40, 23, 15, 13, 1, 1, 25]);
  for (const [engine, expected] of [
    ["Chromium", [40, 40, 31, 25, 4, 2, 9]],
    ["Gecko", [5, 5, 5, 5, 0, 0, 0]],
    ["WebKit", [4, 4, 1, 1, 0, 0, 3]],
    ["未动态确认", [57, 4, 0, 0, 0, 0, 57]],
  ]) assert.deepEqual(count(products.filter(p => p.engine === engine)), expected);
  const passed = products.filter(p => p.verdict === "完整通过");
  assert.equal(passed.filter(p => p.host === "Electron").length, 22);
  assert.equal(passed.filter(p => p.layer === "本地界面未细分").length, 14);
});

test("shortlist closes at upstream and read-only checks, with no application launch or cleanup", () => {
  const ids = [...candidates, ...single].map(r => r.id).sort();
  assert.deepEqual(ids, ["M004", "M021", "M060", "N002", "N130", "N135"]);
  assert.deepEqual(products.filter(p => p.target).map(p => p.id), ids);
  assert.equal(cli, load("t132/installs").start.cli);
  for (const c of candidates) {
    const previous = load("t132/screening").checked.find(s => s.id === c.id);
    assert.equal(c.previous, previous.tag);
    assert.ok(c.matched && c.code === 0 && c.current === c.previous);
    assert.match(c.sha, digest);
  }
  for (const p of single) {
    assert.equal(p.cliSha256, cli);
    assert.equal(p.exit, 0);
    assert.ok(!p.launched && !p.connected && !p.submitted && p.verdict === "static-only");
    assert.match(p.receipt, digest);
  }
  assert.equal(storage.qaCount, load("t132/recovery").qaCount);
  assert.equal(storage.retained.filter(r => r.matched).length, 36);
  assert.deepEqual(storage.retained.filter(r => r.nameOnly), [{ id: "N144", nameOnly: true }]);
  assert.deepEqual([storage.downloadedApps, storage.installed, storage.uninstalled, storage.recoveredBytes], [0, 0, 0, 0]);
  assert.ok(storage.retained.every(r => {
    const p = products.find(t => [t.id, t.alias].includes(r.id));
    return p && (p.verdict !== "完整通过" || p.kept.startsWith("异常保留"));
  }));
});

test("legacy coverage remains cross-referenced only, including alternate evidence and aliases", () => {
  assert.equal(history.length, 45);
  assert.equal(new Set(history.map(r => r.id)).size, 30);
  assert.equal(outside.length, 4);
  for (const r of history) {
    assert.ok(products.some(p => p.id === r.id));
    assert.ok(existsSync(new URL(r.source, docs)), r.source);
  }
  for (const p of products) {
    const entries = history.filter(h => h.id === p.id);
    assert.equal(p.history, entries.length);
    assert.equal(p.historicalMatch, entries.some(h => h.version === p.version));
  }
  const linked = products.filter(p => p.history && p.verdict === "未验证");
  assert.equal(linked.length, 23);
  assert.equal(linked.filter(p => p.historicalMatch).length, 15);
  const actions = history.filter(h => h.receipt).map(h => h.receipt);
  assert.equal(actions.length, 5);
  for (const r of actions) {
    assert.match(r.sha, digest);
    assert.ok(r.sameID && r.cleaned);
    assert.deepEqual(r.nodes, [0, 2, 2, 2, 0]);
    assert.deepEqual(r.clicks, ["0", "1", "0"]);
    assert.deepEqual(r.ops, ["applied", "updated", "removed"]);
  }
  const browsers = history.flatMap(h => h.browsers ?? []);
  assert.equal(browsers.length, 6);
  for (const r of browsers) {
    assert.match(r.sha, digest);
    assert.deepEqual(r.counts, [0, 2, 2, 0]);
    assert.ok(r.exited && r.click === "1");
  }
});

test("the offline report and CSV carry the same product-level decisions as the matrix", () => {
  const html = raw("t133/report.html");
  const embedded = JSON.parse(html.match(/<script type="application\/json" id="snapshot">(.*?)<\/script>/s)[1]);
  assert.deepEqual(embedded, { products, history });
  assert.doesNotMatch(html, /<script\s+src=|\/Users\/|127\.0\.0\.1/i);
  const table = csv("t133/matrix");
  assert.deepEqual(table.map(r => r[0]), products.map(p => p.id));
  for (const [i, p] of products.entries()) {
    const r = table[i];
    assert.deepEqual(r, [
      p.id, p.alias, p.name, p.version, p.category, p.cask, p.rank, p.tier, p.build, p.host,
      p.engine, p.layer, +p.launched, +p.submitted, p.first, p.verdict, p.group, p.note, p.other,
      p.trigger, p.kept, p.history, +p.historicalMatch, p.batch,
    ].map(value => String(value ?? "")));
  }
});
