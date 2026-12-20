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

const web = load("web").rows;
const desktop = load("desktop").rows;
const fixed = load("input");
const operations = ["applied", "updated", "removed", "absent"];
const colors = ["rgb(76, 85, 213)", "rgb(21, 120, 91)"];

function verifyComplete(r) {
  const ev = r.evidence;
  assert.equal(r.trial, "通过");
  assert.equal(r.adapterLines, 0);
  assert.equal(r.submitted, true);
  assert.deepEqual(ev.ops, operations);
  assert.ok(ev.sameId && ev.sameDocument && ev.exited);
  assert.ok(ev.initial.points >= 5 && ev.initial.spanMs >= 4000);
  assert.match(r.record.sha, digest);
  if (ev.steps) {
    assert.ok(ev.visibleAfter && r.identity && r.candidates === 1);
    const valid = ev.steps.filter(s => s[1] && s[2] === 2 && s[3] === 1 && s[7]);
    assert.ok(valid.some(s => s[4] === "A" && s[5] === "0" && s[6] === colors[0]));
    assert.ok(valid.some(s => s[4] === "A" && s[5] === "1"));
    assert.ok(valid.some(s => s[4] === "B" && s[5] === "0" && s[6] === colors[1]));
    for (const end of ["remove", "absent"])
      assert.ok(ev.steps.some(s => s[0] === end && s[2] === 0 && s[3] === 0));
  } else {
    assert.ok(ev.restored);
    assert.deepEqual(ev.colors, colors);
    assert.deepEqual(ev.counts, [0, 1, 1, 0]);
    assert.deepEqual(ev.clicks, ["0", "1", "0"]);
  }
}

test("fixed manifests, distinct revisions and unchanged click handler", () => {
  assert.equal(fixed.id, "owned.t138");
  assert.equal(fixed.cli, JSON.parse(read("t136/controls.json")).cli);
  const input = new Map(fixed.inputs.map(s => [s.file, s.sha256]));
  assert.equal(input.size, 8);
  for (const hash of input.values()) assert.match(hash, digest);
  for (const name of ["manifest.json", "counter.js"])
    assert.equal(input.get("input/A/" + name), input.get("input/B/" + name));
  for (const name of ["panel.html", "style.css"])
    assert.notEqual(input.get("input/A/" + name), input.get("input/B/" + name));
});

test("browser and initial desktop runs retain unsubmitted and incomplete outcomes", () => {
  assert.equal(web.length, 7);
  assert.equal(desktop.length, 8);
  for (const run of [...web, ...desktop]) {
    assert.equal(run.version, products.find(p => p.id === run.id).version);
    if (run.trial !== "通过") {
      assert.equal(run.grade, null);
      continue;
    }
    verifyComplete(run);
    assert.deepEqual(run.handles, { sessionUses: 5, targetUses: 4 });
  }
  assert.equal(web.find(p => p.id === "M071").submitted, false);
  assert.equal(web.find(p => p.id === "M009").launch, false);
  assert.ok(web.find(p => p.id === "M072").evidence.controlPoints > 0);
  assert.equal(desktop.find(p => p.id === "M001").evidence.visibleAfter, false);
});

test("special build keeps the upstream revision, tracks binary drift and counts CLI handles", () => {
  const { detail, row } = load("board");
  const old = JSON.parse(read("t131/tauri.json"));
  assert.equal(detail.commit, old.build.commit);
  assert.equal(detail.version, old.build.version);
  assert.notEqual(detail.sha256, old.build.binary);
  assert.ok(detail.cliTemporaryHomeException && !detail.release && !detail.webDriverUsed);
  assert.equal(detail.cliSha256, fixed.cli);
  assert.ok(detail.verified && detail.unique && detail.sameProcess && detail.sameTarget);
  assert.equal(new Set(detail.observations.map(s => s.digest)).size, 1);
  assert.ok(detail.normalQuitAccepted && detail.processGone && detail.listenersGone);
  assert.deepEqual(row.handles, {sessionUses: 23, targetUses: 20});
  verifyComplete(row);
});

test("declarative bindings use exactly one target; configuration is not proof of delivery", () => {
  const {rows: restored} = load("restored");
  for (const r of restored) {
    if (!r.grade) continue;
    verifyComplete(r);
    assert.ok(r.evidence.steps.some(s => ["restored", "absent"].includes(s[0]) && s[1] && !s[2] && !s[3]));
    if (r.grade === "B") {
      assert.equal(r.configuration, 3);
      assert.equal(r.recipe.selector.cardinality, "exact-one");
      assert.deepEqual(r.recipe.runs.map(t => t.operation), ["applied", "updated"]);
      for (const execution of r.recipe.runs) {
        assert.ok(execution.sameTarget && execution.sameProcess && execution.reused);
        assert.equal(execution.matched, 1);
        assert.notEqual(execution.verified, "skipped");
      }
      assert.deepEqual(r.handles, { sessionUses: 3, targetUses: 2 });
    }
  }
  const stopped = restored.find(r => r.id === "M005");
  assert.equal(stopped.recipe.runs.length, 0);
  assert.equal(stopped.submitted, false);
  assert.equal(stopped.grade, null);
  assert.equal(restored.find(r => r.id === "M044").error.certainty, "NotExecuted");
});

const all = [...web, ...desktop, ...load("restored").rows, ...load("exceptions").rows, load("board").row];
const byId = new Map(all.map(r => [r.id, r]));

test("all 35 are accounted for; a shell does not complete its document or frame", () => {
  assert.equal(all.length, 35);
  assert.deepEqual([...byId.keys()].sort(), products.map(p => p.id));
  for (const item of products) {
    const r = byId.get(item.id);
    assert.equal(r.version, item.version);
    if (r.grade) {
      assert.ok(["A", "B"].includes(r.grade));
      verifyComplete(r);
      assert.ok(r.handles.targetUses > 0 && r.handles.sessionUses > 0);
      if (r.evidence.steps)
        assert.ok(r.evidence.steps.some(s => ["absent", "restored"].includes(s[0]) && s[1] && !s[2] && !s[3]));
    } else {
      assert.notEqual(r.trial, "通过");
      assert.ok(r.reason);
    }
  }
  const office = byId.get("N001");
  verifyComplete(office.shell);
  assert.equal(office.grade, null);
  assert.equal(office.paths.length, 2);
  for (const r of office.paths) {
    assert.ok(r.exited && r.certainty === "NotExecuted" && r.kind === "TargetNotFound");
  }
  assert.equal(byId.get("N144").launch, false);
  assert.equal(byId.get("M018").error.kind, "Unsupported");
  assert.deepEqual(byId.get("M064").sampleQuality.over1500, [15574]);
  assert.equal(byId.get("M064").sampleQuality.visible, 3);
  for (const id of ["M022", "M034"]) {
    assert.equal(byId.get(id).earlier.submitted, false);
    assert.equal(byId.get(id).earlier.sampleQuality.visible, 0);
    assert.equal(byId.get(id).grade, "B");
  }
});

test("rates by build, engine, host, layer and audit grade reconcile without adding retry counts", () => {
  const metrics = load("metrics");
  function check(stats, values) {
    const n = f => values.filter(f).length;
    assert.equal(stats.total, values.length);
    assert.equal(stats.submitted, n(r => r.submitted));
    assert.equal(stats.launch, n(r => r.launch));
    for (const g of ["A", "B"]) assert.equal(stats[g], n(r => r.grade === g));
    assert.equal(stats.complete, stats.A + stats.B);
    assert.equal(stats.incomplete, stats.submitted - stats.complete);
    assert.equal(stats.noSubmission, values.length - stats.submitted);
    assert.equal(stats.noLaunch, values.length - stats.launch);
    assert.equal(stats.historicalAB, 0);
    assert.equal(stats.noRelay, 0);
    assert.equal(stats.rate, +((100 * stats.complete) / values.length).toFixed(1));
    assert.equal(stats.conditional, stats.submitted ? +(100 * stats.complete / stats.submitted).toFixed(1) : null);
  }
  check(metrics.totals, all);
  const table = csv("t138/audit.csv");
  const html = read("t138/report.html");
  const embedded = JSON.parse(html.match(/id="snapshot">(.*?)<\/script>/s)[1]);
  assert.equal(embedded.data.length, 35);
  assert.deepEqual(embedded.data.map(r => r.map(v => String(v ?? ""))), table);
  for (const [i, p] of products.entries()) {
    const r = byId.get(p.id), data = embedded.data[i];
    assert.deepEqual([data[0],data[7],data[23],data[24],data[26],data[28],data[29]],
      [p.id, rows[i].grade, r.trial, r.grade, +r.submitted, r.configuration ?? null, r.adapterLines ?? null]);
    assert.equal(data[30], r.handles?.sessionUses ?? null);
    assert.equal(data[31], r.handles?.targetUses ?? null);
  }
  for (const [group, index] of [["byBuild",3], ["byEngine",4], ["byHost",5], ["byLayer",6], ["byGrade",7]]) {
    let total = 0;
    for (const [name, stats] of Object.entries(metrics[group])) {
      const values = embedded.data.filter(r => r[index] === name).map(r => byId.get(r[0]));
      check(stats, values);
      total += stats.total;
    }
    assert.equal(total, 35);
  }
  assert.deepEqual([metrics.totals.complete, metrics.totals.submitted, metrics.totals.launch], [21, 23, 31]);
  assert.deepEqual([metrics.byBuild.普通版.complete, metrics.byBuild.专用构建.complete], [20, 1]);
});

test("only exact restored passes were removed and the special test build is separate", () => {
  const { records, retained, totals, interrupted } = load("recovery");
  assert.equal(records.length, new Set(records.map(r => r.id)).size);
  const removed = records.filter(r => r.kind !== "test-build");
  const sources = products.filter(p => p.install === "已回收").map(p => p.id);
  assert.deepEqual([...removed, ...retained].map(r => r.id).sort(), sources);
  assert.deepEqual([sources.length, removed.length, retained.length], [21,13,8]);
  for (const r of records) {
    assert.equal(byId.get(r.id).trial, "通过");
    assert.ok(r.matched && !r.busy && r.signature && r.absent && r.removed);
    assert.equal(r.delta, r.freeAfter - r.freeBefore);
    if (r.kind === "brew") assert.equal(r.receiptGone, true);
  }
  assert.ok(retained.every(r => !byId.get(r.id).grade));
  assert.equal(totals.appBytes, removed.reduce((s,r) => s + r.appBytes, 0));
  assert.equal(totals.net, removed.reduce((s,r) => s + r.delta, 0));
  assert.ok(interrupted.retained && !interrupted.used);
  for (const f of ["history.json", "desktop.json", "web.json", "restored.json", "board.json", "exceptions.json",
    "audit.csv", "report.html", "recovery.json"])
    assert.doesNotMatch(read("t138/" + f), /\/Users\/|127\.0\.0\.1|localhost:|file:\/\/\/|"(?:pid|password|token|secret)"\s*:/i);
});
