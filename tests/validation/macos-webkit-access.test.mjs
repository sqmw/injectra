import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const read = name => readFileSync(new URL("../../docs/validation/" + name, import.meta.url), "utf8");
const load = name => JSON.parse(read(name + ".json"));
const snapshot = batch => JSON.parse(read(batch + "/report.html").match(/id="snapshot">(.*?)<\/script>/s)[1]);
const controls = load("t136/controls");
const { attempts, ownDocumentSha } = load("t136/observations");
const known = load("t135/webkit");
const digest = /^[a-f0-9]{64}$/;

test("six ordinary launches remain observations without a CLI session or a write", () => {
  assert.equal(attempts.length, 6);
  assert.equal(new Set(attempts.map(a => a.file)).size, 6);
  assert.match(ownDocumentSha, digest);
  const observed = [];
  for (const r of attempts) {
    const prev = known.find(p => p.id === r.id);
    assert.equal(prev.bundle, r.bundle);
    assert.equal(prev.version, r.version);
    assert.equal(prev.cliSha, controls.cli);
    assert.equal(prev.supported, false);
    assert.equal(r.submitted, false);
    assert.match(r.sha256, digest);
    assert.match(r.observerSha, digest);
    assert.ok(r.emptyBefore && r.signature && r.normalQuitRequested && r.emptyAfter && r.signatureAfter);
    assert.ok(r.samples.every(s => s.sameInstance));
    const valid = r.samples.filter(s => !s.hidden && s.windows.some(w =>
      !w.minimized && (r.observer !== "owned.swift" || w.ownedMatch) &&
      w.web.some(([width, height]) => width > 0 && height > 0)));
    const times = valid.map(s => s.ms);
    assert.equal(times.length, r.webPoints);
    const gaps = times.slice(1).map((t, i) => t - times[i]);
    assert.ok(gaps.every(ms => ms > 0));
    assert.equal(r.spanMs, times.length > 1 ? times.at(-1) - times[0] : null);
    assert.equal(r.maxGapMs, gaps.length ? Math.max(...gaps) : null);
    assert.deepEqual(r.over1500, gaps.filter(ms => ms > 1500));
    if (times.length < 5 || r.spanMs < 4000) continue;
    // A continuous observed region is not proof of a stable script target.
    const first = r.samples.indexOf(valid[0]);
    assert.deepEqual(valid, r.samples.slice(first, first + times.length));
    if (r.id === "M007") {
      assert.equal(r.observer, "owned.swift");
      assert.ok(valid.every(s => s.windows.filter(w => w.ownedMatch && w.web.length).length === 1));
      assert.ok(r.frameworkListed);
    } else {
      assert.equal(r.id, "M004");
      assert.ok(valid.every(s => s.windows.length === 1 && s.windows[0].first));
    }
    observed.push(r.id);
  }
  assert.deepEqual(observed.sort(), ["M004", "M007"]);
  assert.deepEqual(attempts.filter(a => a.id === "M031").map(a => a.webPoints), [4, 3]);
});

test("CLI argument errors and historical controls distinguish entry, execution and provenance", () => {
  const [missing, file, conflict] = controls.checks;
  assert.deepEqual(missing.reportedMissing, ["port", "session"]);
  assert.equal(file.certainty, "NotExecuted");
  assert.equal(file.error, "FileNotFoundError");
  assert.equal(conflict.error, "port conflicts with session");
  assert.deepEqual(controls.checks.map(c => c.exit), [2, 1, 2]);
  assert.deepEqual(controls.refs.map(r => r.cli), [false, false, true, true]);
  for (const ref of controls.refs) {
    const prior = load(ref.ref);
    const item = prior.runs?.at(-1) ?? prior;
    assert.equal(item.sha, ref.sha256);
    assert.equal(prior.id, ref.id);
    if (ref.cli) {
      assert.equal(item.record.cliSha256, controls.cli);
      assert.ok(item.record.passed && item.record.processGone);
      assert.deepEqual(item.record.actions.map(a => a.status).filter(Boolean),
        ["applied", "updated", "removed", "absent"]);
    } else {
      assert.equal(prior.formalCli, false);
    }
  }
});

test("three launch upgrades, no promotion of targeting evidence into an injection result", () => {
  const old = snapshot("t135"), now = snapshot("t136"), summary = load("t136/results");
  const csv = read("t136/matrix.csv").trimEnd().split("\n").slice(1);
  assert.deepEqual(now.history, old.history);
  assert.equal(csv.length, 106);
  assert.deepEqual(now.products.filter(p => p.target), summary.products);
  assert.deepEqual(summary.products.map(p => p.id), ["M004", "M007", "M031"]);
  for (const [i, p] of now.products.entries()) {
    const prev = old.products[i];
    for (const field of ["id", "version", "submitted", "verdict"]) assert.equal(p[field], prev[field]);
    assert.equal(p.prior, prev.verdict);
    assert.equal(p.launched, p.target || prev.launched);
    if (p.target) assert.ok(!prev.launched && !p.submitted && p.verdict === "未验证");
    const columns = csv[i].slice(1, -1).split('","').map(s => s.replaceAll('""', '"'));
    assert.deepEqual(columns, [
      p.id, p.alias, p.name, p.version, p.category, p.cask, p.rank, p.tier, p.build, p.host,
      p.engine, p.layer, +p.launched, +p.submitted, p.first, p.verdict, p.group, p.note, p.other,
      p.trigger, p.kept, p.history, +p.historicalMatch, p.batch, p.prior, p.priority,
    ].map(v => String(v ?? "")));
  }
  const count = predicate => now.products.filter(predicate).length;
  assert.deepEqual(Object.values(summary.totals), [
    now.products.length, count(p => p.launched), count(p => p.submitted),
    ...["完整通过", "部分通过", "明确失败", "未验证"].map(v => count(p => p.verdict === v)),
  ]);
  assert.deepEqual(Object.values(summary.totals), [106, 59, 41, 35, 4, 2, 65]);
  for (const file of ["observations.json", "controls.json", "report.html", "matrix.csv", "results.json"])
    assert.doesNotMatch(read("t136/" + file), /<script\s+src=|\/Users\/|127\.0\.0\.1|localhost:|file:\/\/|"(?:pid|password|token|secret)"\s*:/i);
});
