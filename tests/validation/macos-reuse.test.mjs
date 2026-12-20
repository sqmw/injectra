import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import test from "node:test";

const read = name => readFileSync(new URL("../../docs/validation/" + name, import.meta.url), "utf8");
const load = name => JSON.parse(read("t138/" + name + ".json"));
const { products, sha256 } = load("cohort");
const { rows, summary } = load("history");
const digest = /^[a-f0-9]{64}$/;
const csv = name => read(name).trimEnd().split("\n").slice(1)
  .map(row => row.slice(1, -1).split('","').map(v => v.replaceAll('""', '"')));

test("T-138 binds exactly the previous 35 unique CLI passes, including one special build", () => {
  assert.equal(createHash("sha256").update(read("t137/matrix.csv")).digest("hex"), sha256);
  const previous = csv("t137/matrix.csv").filter(r => r[15] === "完整通过");
  assert.deepEqual(products.map(p => [p.id, p.name, p.version, p.build, p.host, p.engine, p.layer, p.batch]),
    previous.map(r => [r[0], r[2], r[3], r[8], r[9], r[10], r[11], r[23]]));
  assert.equal(new Set(products.map(p => p.id)).size, 35);
  assert.deepEqual(products.filter(p => p.build !== "普通版").map(p => p.id), ["N133"]);
  assert.deepEqual(rows.map(r => r.id), products.map(p => p.id));
});

test("audit preserves failure paths, manual gates, raw evidence and unresolved runners", () => {
  const paths = rows.flatMap(r => r.paths);
  assert.equal(paths.length, 63);
  assert.equal(summary.paths, paths.length);
  assert.deepEqual(rows.filter(p => p.grade === "待核").map(p => p.id), ["M009", "M029"]);
  assert.equal(rows.filter(p => p.grade === "C").length, 33);
  assert.equal(rows.filter(p => ["A", "B"].includes(p.grade)).length, summary.formalAB);
  for (const r of rows) {
    for (const key of ["identify", "route", "launch", "discover", "binding", "page", "delivery", "interaction", "feedback", "recovery", "manual"])
      assert.ok(r[key], r.id + " " + key);
    assert.ok(r.paths.some(p => p.grade === r.grade));
    for (const p of r.paths) {
      assert.match(p.sha256, digest);
      if (p.receipt) assert.match(p.receiptSha, digest);
      if (p.exit) assert.match(p.exitSha, digest);
      if (p.panel) assert.match(p.panel.sha256, digest);
    }
    if (r.evidence) {
      assert.deepEqual(r.evidence.nodes, [0, 2, 2, 0]);
      assert.deepEqual(r.evidence.clicks, ["0", "1", "0"]);
      assert.ok(r.evidence.absent && r.evidence.points >= 5 && r.evidence.span >= 4000);
    }
    assert.equal(r.cost.developmentMinutes, null);
  }
  assert.deepEqual(rows.find(p => p.id === "N133").paths.slice(-2).map(p => p.grade), ["D", "C"]);
  assert.ok(rows.find(p => p.id === "M041").paths.some(p => p.grade === "失败"));
  assert.equal(rows.filter(p => p.paths.some(t => t.exit && t.grade === "C")).length, 7);
});

test("cost ranges count a physical line once per distinct source snapshot", () => {
  const unique = new Set(), scopes = { 共享: new Set(), 专用: new Set() };
  for (const row of rows) {
    const local = { 共享: new Set(), 专用: new Set() };
    for (const x of row.adapters) {
      assert.match(x.sha256, digest);
      for (const part of x.lines.split(",")) {
        const [start, end = start] = part.split("-").map(Number);
        assert.ok(start > 0 && end >= start);
        for (let i = start; i <= end; i++) {
          const key = x.sha256 + ":" + i;
          unique.add(key);
          scopes[x.scope].add(key);
          local[x.scope].add(key);
        }
      }
    }
    if (row.adapters.length) {
      assert.equal(row.cost.sharedLines, local.共享.size, row.id);
      assert.equal(row.cost.specificLines, local.专用.size, row.id);
    }
  }
  assert.deepEqual([unique.size, scopes.共享.size, scopes.专用.size],
    [summary.uniqueLines, summary.sharedLines, summary.specificLines]);
});
