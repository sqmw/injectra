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
