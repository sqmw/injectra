import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { observationQuality } from "./observation-quality.mjs";

// Offline checks only. A receipt belongs to one application, one round, and one observed page.
const read = file => readFileSync(new URL("../../docs/validation/t128/" + file, import.meta.url), "utf8");
function table(name) {
  const [head, ...lines] = read(name + ".csv").trim().split(/\r?\n/).map(line => line.slice(1, -1).split('","'));
  for (const line of lines) assert.equal(line.length, head.length, line[0]);
  return lines;
}
const pool = table("pool");
const audience = table("audience");
const results = table("results");
const delivery = table("distribution");
const attempts = table("attempts");
const { runs } = JSON.parse(read("proof.json"));
const digest = /^[a-f0-9]{64}$/;
const labels = { pass: "完整通过", partial: "部分通过", failure: "明确失败", unverified: "未验证" };

test("selection, distribution and final product status use identical IDs and no duplicate product", () => {
  const ids = rows => rows.map(r => r[0]);
  assert.deepEqual(ids(delivery), ids(pool));
  assert.deepEqual(ids(audience), ids(pool));
  assert.deepEqual(ids(results), ids(pool));
  const bundles = delivery.map(row => row[6]).filter(Boolean);
  assert.equal(new Set(bundles).size, bundles.length);
  for (const [i, row] of results.entries()) {
    const p = pool[i], d = delivery[i];
    assert.deepEqual(row.slice(0, 4), p.slice(0, 4));
    assert.equal(row[4], audience[i][4]);
    assert.equal(row[5], p[6] ? "复测" : "新增");
    assert.equal(row[6], d[4]);
    const group = runs.filter(r => r.id === p[0]);
    const first = group.filter(r => r.phase === "首轮");
    const later = group.filter(r => r.phase === "补测");
    assert.ok(first.length <= 1);
    assert.equal(row[9], labels[first[0]?.outcome ?? "unverified"]);
    assert.equal(row[7], String(+group.some(r => r.launched)));
    assert.equal(row[8], String(+group.some(r => r.submitted)));
    assert.equal(!!row[10], later.length > 0);
    assert.equal(row[11] === "完整通过", group.some(r => r.outcome === "pass"));
    assert.ok(row[18] && row[19]);
  }
});

test("all recorded attempts retain original and supplemental boundaries", () => {
  assert.equal(attempts.length, runs.length);
  assert.equal(new Set(runs.map(r => r.receipt)).size, runs.length);
  for (const r of runs) {
    const row = attempts.find(x => x[12] === r.receipt);
    assert.ok(row && row[0] === r.id && row[1] === r.phase && row[8] === labels[r.outcome]);
    assert.deepEqual(row.slice(3, 8), [r.version ?? "", r.start, r.end, String(+!!r.launched), String(+!!r.submitted)]);
    assert.ok(pool.some(p => p[0] === r.id));
    assert.deepEqual(row.slice(13, 18), [r.sha, r.followup?.file ?? "", r.followup?.sha ?? "", r.raw ?? "", r.digest ?? ""]);
    assert.match(r.sha, digest);
    if (r.followup) {
      assert.match(r.followup.sha, digest);
      assert.equal(r.followup.restored, true);
    }
    if (!r.submitted) assert.equal(r.outcome, "unverified");
    if (r.submitted) {
      assert.ok(r.owner && r.launched && r.raw && r.digest);
      assert.match(r.digest, digest);
      assert.ok(r.cleaned && r.samePage);
    }
    if (r.launched) assert.ok(r.restored && (r.exitFirst || r.followup?.restored), r.id);
  }
});

function checkBehavior(r) {
  assert.ok(r.owner && r.submitted && r.cleaned && r.restored && r.samePage && r.absent);
  assert.ok(r.samples.length >= 5 && r.samples.at(-1) - r.samples[0] >= 4000);
  assert.ok(Number.isFinite(r.samples[0]) && r.samples[0] >= 0 && r.samples.at(-1) <= 15000);
  assert.ok(r.samples.slice(1).every((t, i) => Number.isFinite(t) && t > r.samples[i]));
  assert.deepEqual(r.actions, ["applied", "updated", "removed"]);
  assert.deepEqual(r.nodes, [0, 2, 2, 0]);
  assert.deepEqual(r.clicks, ["0", "1", "0"]);
  if (r.backend === "gecko-bidi" || r.mode === "chapter") {
    assert.ok(r.originalRestored);
    assert.equal(r.observedClick, "1");
    assert.deepEqual(r.steps.filter(step => ["apply", "remove"].includes(step)), ["apply", "apply", "remove", "remove"]);
    assert.deepEqual(r.state, [[0, "", ""], [2, "0", r.style], [2, "0", r.style], [0, "", ""]]);
    assert.equal(r.style, "rgb(17, 24, 39)");
  } else {
    assert.ok(r.sameID && r.success);
    assert.equal(r.style, "rgb(76, 85, 213)");
    assert.deepEqual(r.state, [
      [0, null, null], [2, "0", r.style], [2, "1", r.style], [2, "0", r.style], [0, null, null],
    ]);
  }
}

test("full pass needs an unchanged target, observed style, interaction, update and cleanup", () => {
  for (const r of runs.filter(r => r.outcome === "pass")) checkBehavior(r);
  const positive = runs.find(r => r.id === "M054" && r.outcome === "pass");
  for (const change of [
    r => r.owner = false, r => r.samePage = false, r => r.sameID = false, r => r.samples[2] = r.samples[1],
    r => r.actions[1] = "applied", r => r.state[1][2] = "transparent",
    r => r.state[2][1] = "0", r => r.nodes[3] = 1, r => r.restored = false,
  ]) {
    const copy = structuredClone(positive);
    change(copy);
    assert.throws(() => checkBehavior(copy), assert.AssertionError);
  }
});

test("manual distribution checks preserve first installation failures and identify both originals", () => {
  const upstream = JSON.parse(read("upstream.json"));
  const firstRound = table("first");
  assert.deepEqual(firstRound.map(r => r[0]), pool.map(r => r[0]));
  for (const [i, d] of delivery.entries()) {
    const [, , , , , , , source, , , pin] = pool[i];
    const initial = firstRound[i];
    assert.equal(initial[1], d[3]);
    assert.equal(initial[4], results[i][9]);
    if (source !== "Homebrew Cask") continue;
    if (d[1] === "Homebrew") {
      assert.deepEqual([d[3], d[4], d[11], d[12]], ["1", "1", "1", "1"]);
    } else {
      assert.deepEqual([d[3], d[4], d[15], d[16]], ["0", "1", "done", pin]);
      const final = upstream.find(r => r.id === d[0] && r.installed);
      assert.ok(final?.detached && final.hash === pin && final.bundle === d[6]);
      assert.ok(final.assessment || final.system === true);
    }
  }
  const zen = upstream.find(r => r.id === "M009" && r.normal);
  assert.ok(zen.strict.attrs && zen.strict.result !== 0 && zen.normal.result === 0);
  assert.ok(zen.system.notarized && zen.system.accepted);
});

test("partial color mismatches and policy failures cannot be counted as a full first pass", () => {
  for (const id of ["M037", "M047"]) {
    const attempts = runs.filter(r => r.id === id);
    const first = attempts.find(r => r.phase === "首轮");
    const check = attempts.find(r => r.phase === "补测" && r.actionsComplete);
    assert.equal(first.outcome, "partial");
    assert.equal(first.state[1][0], 2);
    assert.notEqual(first.state[1][2], "rgb(76, 85, 213)");
    assert.equal(first.state[2], null);
    assert.ok(check && check.cleaned && check.restored && check.outcome === "partial");
    assert.ok(check.sameID && check.samePage && check.absent && check.stylePass === false);
    assert.deepEqual(check.actions, ["applied", "updated", "removed"]);
    assert.deepEqual(check.nodes, [0, 2, 2, 0]);
    assert.deepEqual(check.clicks, ["0", "1", "0"]);
    assert.equal(check.style, first.style);
  }
  for (const id of ["M008", "M041"]) {
    const first = runs.find(r => r.id === id && r.phase === "首轮");
    assert.ok(first.outcome === "failure" && first.problem === "policy" && first.cleaned);
    assert.equal(first.mode, "html-string");
    assert.equal(first.state[1], null);
  }
});

test("timing annotations are independently reproducible without changing the observed behavior", () => {
  const sparse = [];
  for (const r of runs) {
    const q = observationQuality(r.sequence?.map(p => p.at) ?? r.samples);
    const row = attempts.find(a => a[12] === r.receipt);
    assert.deepEqual(q, r.quality);
    assert.deepEqual(row.slice(18), [
      labels[r.legacyOutcome], String(q.maxGapMs ?? ""), String(q.overLimit ?? ""),
      q.gaps.map(g => g.from + "–" + g.to).join("|"), q.status,
    ]);
    if (q.status === "sparse") sparse.push(r.id);
    if (r.outcome !== r.legacyOutcome) {
      assert.equal(r.id, "M054");
      assert.equal(q.maxGapMs, 1565);
      assert.deepEqual([r.legacyOutcome, r.outcome], ["partial", "pass"]);
      checkBehavior(r);
    }
  }
  assert.deepEqual(sparse.sort(), ["M045", "M047", "M054"]);
  const reading = runs.find(r => r.id === "M045" && r.quality.status === "sparse");
  assert.equal(reading.quality.maxGapMs, 4915);
  assert.equal(reading.submitted, false);
  assert.equal(reading.sequence.findIndex(p => p.issues.length), 4);
  assert.ok(reading.nativeConfirmed && reading.sequence.slice(0, 4).every(p =>
    p.views.canvas.one && p.views.canvas.focus && p.views.canvas.visible));
  assert.ok(reading.sequence.slice(4).every(p =>
    !p.views.canvas.focus && !p.views.canvas.visible && !p.views.shell.visible));
  assert.ok(reading.followup.pidAbsent && reading.followup.processAbsent && reading.followup.listenerAbsent);
  assert.match(reading.followup.sha256, digest);
  assert.ok(reading.sequence.at(-1).issues.includes("canvas hidden"));
  const z = runs.find(r => r.id === "M054" && r.submitted);
  const dense = structuredClone(z);
  dense.samples = [0, 1000, 2000, 3000, 4000];
  checkBehavior(dense);
  checkBehavior(z);
});

test("per-product comparison includes startup and role gaps but never double counts outcomes", () => {
  const changes = [];
  for (const row of results) {
    const seen = runs.filter(r => r.id === row[0]);
    const series = seen.map(r => r.quality).filter(q => q.maxGapMs !== null);
    const max = series.length ? Math.max(...series.map(r => r.maxGapMs)) : "";
    const over = series.length ? series.reduce((n, r) => n + r.overLimit, 0) : "";
    assert.equal(row[22], String(max));
    assert.equal(row[23], String(over));
    if (row[21] !== row[11]) changes.push(row[0]);
    for (const [key, col] of [["legacyOutcome", 21], ["outcome", 11]]) {
      const best = ["pass", "partial", "failure"].find(k => seen.some(r => r[key] === k));
      assert.equal(row[col], labels[best ?? "unverified"]);
    }
  }
  assert.deepEqual(changes, ["M054"]);
});

test("the coverage summary separates products, actual submissions and UI roles", () => {
  const count = (group, key) => group.reduce((out, row) => {
    out[row[key]] = (out[row[key]] ?? 0) + 1;
    return out;
  }, {});
  const passed = results.filter(row => row[11] === "完整通过");
  assert.deepEqual(count(results, 11), { 完整通过: 26, 部分通过: 2, 明确失败: 1, 未验证: 56 });
  assert.deepEqual(count(results, 21), { 完整通过: 25, 部分通过: 3, 明确失败: 1, 未验证: 56 });
  assert.deepEqual(count(passed, 12), { 主内容区: 4, 自有文档页: 1, 外壳: 4, 本地界面未细分: 14, 自有网页: 3 });
  assert.deepEqual(count(passed, 15), { Chromium: 23, Gecko: 3 });
  const popular = results.filter(row => row[4] === "前100");
  assert.deepEqual(count(popular, 11), { 完整通过: 6, 明确失败: 1, 未验证: 10 });
  assert.deepEqual(count(runs, "phase"), { 首轮: 61, 补测: 30 });
  assert.deepEqual(count(runs.map(r => r.quality), "status"), { sparse: 3, regular: 32, missing: 56 });
  for (const [key, column, n, products] of [["launched", 7, 69, 42], ["submitted", 8, 32, 29]]) {
    const group = runs.filter(r => r[key]);
    assert.equal(group.length, n);
    assert.equal(new Set(group.map(r => r.id)).size, products);
    assert.equal(results.filter(row => row[column] === "1").length, products);
  }
});
