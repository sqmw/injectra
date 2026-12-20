import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { observationQuality } from "./observation-quality.mjs";

const load = name => JSON.parse(readFileSync(new URL("../../docs/validation/" + name + ".json", import.meta.url)));
const get = name => load("t132/" + name);
const { start, deliveries } = get("installs");
const digest = /^[0-9a-f]{64}$/;

test("release audit starts from T-131 and preserves all four version and acquisition records", () => {
  assert.deepEqual(start.previous, load("t131/results").acrossBatches);
  assert.equal(start.cli, load("t128/proof").cli);
  assert.equal(start.qa, 33);
  assert.equal(new Set(start.check.map(r => r.bundle)).size, 33);
  assert.ok(start.check.every(r => r.matched && !r.busy));
  assert.deepEqual(deliveries.map(r => r.id), ["N142", "N143", "N144", "N145"]);
  for (const { id, locked, downloadSHA, matched, verified } of deliveries) {
    assert.ok(verified.originalAbsent && verified.present && verified.provenance);
    assert.ok(verified.original.signed && verified.original.accepted && verified.original.notarized);
    assert.ok(verified.signature && verified.accepted && verified.notarized);
    assert.match(downloadSHA, digest);
    if (id === "N143") {
      assert.equal(matched, null);
      assert.equal(verified.webVersion, "2.2.0-0");
      assert.equal(verified.version, "1.14.2");
    } else {
      assert.ok(matched);
      assert.equal(locked.sha256, downloadSHA);
    }
  }
});

function checkPage(run) {
  const r = run.record;
  assert.ok(r.owner && r.launched && r.submitted && r.restored && r.gone && r.closed && r.same && r.unchanged);
  assert.equal(r.cliHash, start.cli);
  assert.ok(r.cleaned && run.cli.cleaned && !r.after.view.panels);
  assert.match(run.sha, digest);
  assert.match(run.cli.sha, digest);
  assert.deepEqual(observationQuality(r.samples), run.quality);
  assert.deepEqual(run.phases.map(p => p.at), r.samples);
  assert.ok(r.samples.length >= 5 && r.samples.at(-1) - r.samples[0] >= 4000);
  assert.ok(run.phases.every(p => p.candidates === 1 && p.identity && p.identity === r.after.token &&
    p.view.complete && p.view.structure && p.view.visible && !p.view.panels && !p.view.blocked));
  assert.equal(r.checks.before.nodes, 0);
  assert.equal(r.checks.apply.status, "applied");
  assert.equal(r.checks.mounted.nodes, 2);
  assert.equal(r.checks.mounted.background, "rgb(76, 85, 213)");
}

function full(run) {
  checkPage(run);
  const r = run.record, c = r.checks;
  assert.ok(run.cli.passed && r.panelPassed);
  const ops = [c.apply, c.update, c.remove, c.again];
  assert.ok(ops.every(op => op.id && op.id === c.apply.id));
  assert.deepEqual(ops.map(op => op.status), ["applied", "updated", "removed", "absent"]);
  assert.deepEqual([c.before.nodes, c.mounted.nodes, c.updated.nodes, c.after.nodes], [0, 2, 2, 0]);
  assert.deepEqual([c.mounted.clicks, c.interaction.clicks, c.updated.clicks], ["0", "1", "0"]);
  assert.equal(c.interaction.background, c.mounted.background);
  assert.equal(c.updated.background, c.mounted.background);
}

test("OpenBoard has two independent complete application lifetimes in the embedded browser", () => {
  const { rounds } = get("openboard");
  assert.equal(rounds.length, 2);
  const [a, b] = rounds.map(run => run.record);
  assert.ok(a.end < b.start);
  assert.equal(a.exeHash, b.exeHash);
  assert.equal(a.version, b.version);
  assert.notEqual(a.instance, b.instance);
  assert.notEqual(a.fixture, b.fixture);
  assert.notEqual(a.checks.apply.id, b.checks.apply.id);
  assert.notEqual(a.after.token, b.after.token);
  for (const run of rounds) {
    full(run);
    const r = run.record;
    assert.ok(r.qt && r.served === 1 && r.siteClosed);
    assert.equal(r.qtVersion, "QtWebEngine/6.9.3");
    assert.ok(run.phases.every(p => p.pages === 2 && p.role === "built-in browser owned HTML"));
    for (const alter of [
      x => x.record.checks.again.status = "removed", x => x.record.checks.updated.nodes = 4,
      x => x.record.checks.interaction.clicks = "0", x => x.phases[0].identity = "other",
      x => x.record.closed = false,
    ]) {
      const copy = structuredClone(run);
      alter(copy);
      assert.throws(() => full(copy), assert.AssertionError);
    }
  }
});

test("PageEdit first attempt records successful paint but not interaction or an unobserved update", () => {
  const r = get("pageedit-first");
  checkPage(r);
  assert.ok(!r.cli.passed && r.outcome === "部分通过");
  assert.equal(r.record.checks.interaction.clicks, "0");
  assert.equal(r.record.checks.update, undefined);
  assert.ok(r.phases.every(p => p.view.editable && p.view.contentType === "application/xhtml+xml"));
});
