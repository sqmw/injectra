import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const read = path => readFileSync(new URL("../../docs/validation/" + path, import.meta.url), "utf8");
const prior = JSON.parse(read("t133/matrix.json")).products;
const results = JSON.parse(read("t134/results.json"));
const browsers = JSON.parse(read("t134/browsers.json"));
const report = read("t134/report.html");
const { products, history } = JSON.parse(report.match(/id="snapshot">(.*?)<\/script>/s)[1]);
const attempted = new Map(results.products.map(p => [p.id, p]));

test("T-134 changes only preselected IDs from the unverified group", () => {
  assert.deepEqual(products.map(p => p.id), prior.map(p => p.id));
  assert.deepEqual(history, JSON.parse(read("t133/history.json")).history);
  assert.equal(products.filter(p => p.prior === "未验证").length, 69);
  assert.equal(attempted.size, results.products.length);
  assert.deepEqual([...attempted.keys()].sort(), ["M044", "M060", "M071", "M072"]);
  for (const [i, p] of products.entries()) {
    const before = prior[i];
    assert.equal(p.prior, before.verdict);
    assert.equal(p.target, attempted.has(p.id));
    assert.ok(p.priority && p.trigger);
    if (p.target) {
      assert.equal(p.prior, "未验证");
      assert.equal(p.priority, "定向补验");
      assert.equal(p.batch, "T-134");
      assert.equal(p.host.includes("Electron"), false);
    } else {
      for (const field of ["launched", "submitted", "verdict", "engine", "host", "layer", "version", "batch"])
        assert.equal(p[field], before[field], p.id + " " + field);
    }
    assert.equal(p.submitted, p.verdict !== "未验证");
    assert.equal(p.historicalMatch, history.some(h => h.id === p.id && h.version === p.version));
  }
});

test("T-134 exports carry all 106 products, with historical verdicts kept separate", () => {
  const table = read("t134/matrix.csv").trimEnd().split("\n").slice(1);
  assert.equal(table.length, 106);
  for (const [i, row] of table.entries()) {
    const p = products[i];
    const values = row.slice(1, -1).split('","').map(v => v.replaceAll('""', '"'));
    assert.deepEqual(values, [
      p.id, p.alias, p.name, p.version, p.category, p.cask, p.rank, p.tier, p.build, p.host,
      p.engine, p.layer, +p.launched, +p.submitted, p.first, p.verdict, p.group, p.note, p.other,
      p.trigger, p.kept, p.history, +p.historicalMatch, p.batch, p.prior, p.priority,
    ].map(v => String(v ?? "")));
  }
  for (const file of ["report.html", "matrix.csv", "results.json", "browsers.json"])
    assert.doesNotMatch(read("t134/" + file), /<script\s+src=|\/Users\/|127\.0\.0\.1|localhost:|file:\/\/|"(?:pid|port|password|token|secret)"\s*:/i);
});

test("browser evidence requires independent observations through cleanup and a new instance", () => {
  const cli = JSON.parse(read("t133/eligibility.json")).cli;
  const clean = {
    identity: true, nodes: 0, buttons: 0, clicks: null, background: null,
    original: true, controlUnchanged: true,
  };
  const panel = (clicks, background) => ({
    ...clean, original: false, nodes: 2, buttons: 1, clicks, background,
  });
  for (const id of ["M071", "M072"]) {
    const { rounds, update } = attempted.get(id);
    const all = browsers.filter(r => r.product === id);
    assert.deepEqual(all.map(r => r.round), rounds);
    if (id === "M072") {
      const first = all[0];
      assert.equal(first.round, "first");
      assert.equal(first.failure.stage, "sampling");
      assert.equal(first.samples[0].identity, false);
      assert.deepEqual(first.checks, {});
      assert.equal(first.passed, false);
      assert.ok(first.closeAcknowledged && first.profileReleased && first.listenerGone);
      assert.equal(first.exitCode, 0);
      assert.equal(update.first, "未验证");
    }
    const runs = all.filter(r => r.passed);
    assert.equal(update.engine, "Chromium");
    assert.equal(update.verdict, "完整通过");
    assert.deepEqual(runs.map(r => r.round), [id === "M071" ? "first" : "review", "restart"]);
    assert.notEqual(runs[0].instanceHash, runs[1].instanceHash);
    assert.notEqual(runs[0].targetHash, runs[1].targetHash);
    assert.ok(Date.parse(runs[0].finished) <= Date.parse(runs[1].started));
    assert.equal(runs[0].profileRef, runs[1].profileRef);
    for (const r of runs) {
      assert.match(r.sha256, /^[a-f0-9]{64}$/);
      assert.equal(r.product, id);
      assert.equal(r.cliSha, cli);
      assert.equal(r.version, update.version);
      assert.equal(r.bundle, id === "M071" ? "com.google.Chrome" : "com.microsoft.edgemac");
      assert.match(r.role, id === "M071" ? /same-title sibling/ : /child frame/);
      if (id === "M072") {
        assert.ok(r.readiness.some(s => s.loaded && !s.owned && !s.title && !s.main));
        const ready = r.readiness.at(-1);
        assert.ok(ready.loaded && ready.owned && ready.title && ready.main);
        assert.ok(ready.ms <= r.samples[0].ms);
      }
      assert.ok(r.profileIdle && r.listenerOwned && r.uniqueOwnedTarget);
      const t = r.samples.map(s => s.ms);
      assert.ok(t.length >= 5 && t.at(-1) - t[0] >= 4000);
      for (const { ms, ...snapshot } of r.samples) assert.deepEqual(snapshot, clean);
      const gaps = t.slice(1).map((ms, i) => ms - t[i]);
      assert.ok(gaps.every(ms => ms > 0));
      assert.deepEqual(r.quality, {
        span: t.at(-1) - t[0], max: Math.max(...gaps),
        over1500: gaps.flatMap((ms, i) => ms > 1500 ? [[t[i], t[i + 1], ms]] : []),
      });
      assert.deepEqual(r.checks, {
        before: clean, apply: "applied", mounted: panel("0", "rgb(76, 85, 213)"),
        clicked: panel("1", "rgb(76, 85, 213)"), update: "updated",
        updated: panel("0", "rgb(21, 120, 91)"), remove: "removed",
        after: clean, again: "absent", restored: clean,
      });
      assert.equal(r.exitCode, 0);
      assert.ok(r.closeAcknowledged && r.profileReleased && r.listenerGone && r.passed);
    }
  }
});

test("package checks stay separate from runtime evidence, and every product is counted once", () => {
  for (const id of ["M044", "M060"]) {
    const { preflight } = attempted.get(id);
    assert.ok(preflight.componentPresent && preflight.signatureIdentifierMatches);
    assert.equal(preflight.launched, false);
    assert.equal(preflight.submitted, false);
    assert.equal(products.find(p => p.id === id).verdict, "未验证");
  }
  const count = pred => products.filter(pred).length;
  assert.deepEqual(Object.values(results.totals), [
    products.length, count(p => p.launched), count(p => p.submitted),
    ...["完整通过", "部分通过", "明确失败", "未验证"].map(v => count(p => p.verdict === v)),
  ]);
  assert.deepEqual(Object.values(results.totals), [106, 55, 39, 33, 4, 2, 67]);
  for (const [engine, n] of [["Chromium", 27], ["Gecko", 5], ["WebKit", 1]]) {
    assert.equal(count(p => p.engine === engine && p.verdict === "完整通过"), n);
  }
});
