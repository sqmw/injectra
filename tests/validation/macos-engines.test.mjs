import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { observationQuality } from "./observation-quality.mjs";

const load = name => JSON.parse(readFileSync(new URL("../../docs/validation/t129/" + name, import.meta.url)));
const first = load("cli-first.json");
const digest = /^[0-9a-f]{64}$/;

function checkSamples(r) {
  const a = r.run;
  assert.ok(a.owner && a.launched && a.submitted && a.cleaned && a.restored);
  assert.equal(a.bundle, r.bundle);
  assert.equal(a.version, r.version);
  assert.match(r.sha, digest);
  assert.equal(r.test, "正式 CLI");
  assert.deepEqual(observationQuality(a.samples), r.quality);
  assert.ok(["regular", "sparse"].includes(r.quality.status));
  assert.ok(a.samples.length >= 5 && a.samples.at(-1) - a.samples[0] >= 4000 && a.samples.at(-1) <= 15000);
}

test("CEF verifies one startup shell without assigning the result to the document", () => {
  const r = first.runs.find(row => row.id === "N001");
  const { run: a, checks: q } = r;
  checkSamples(r);
  assert.equal(r.prior, "M012");
  assert.equal(r.role, "本地启动页");
  assert.ok(a.cef && a.same && a.unchanged && a.gone && a.closed && a.exit === 0);
  assert.deepEqual(a.sequence.map(p => p.ms), a.samples);
  for (const p of [...a.sequence, a.after]) {
    assert.equal(p.pages, 1);
    assert.equal(p.role, "startup shell");
    assert.ok(p.token && p.token === a.after.token);
    assert.ok(p.view.complete && p.view.visible && p.view.focus && !p.view.blocked && p.view.structure);
  }
  assert.match(r.cliSha, digest);
  assert.ok(r.cliPassed && r.cliCleaned);
  assert.ok(q.apply.id && q.apply.id === q.update.id && q.apply.id === q.remove.id);
  assert.deepEqual([q.apply.status, q.update.status, q.remove.status], ["applied", "updated", "removed"]);
  assert.deepEqual([q.before.nodes, q.mounted.nodes, q.interaction.nodes, q.updated.nodes, q.after.nodes], [0, 2, 2, 2, 0]);
  assert.deepEqual([q.mounted.clicks, q.interaction.clicks, q.updated.clicks], ["0", "1", "0"]);
  for (const p of [q.mounted, q.interaction, q.updated]) assert.equal(p.background, "rgb(76, 85, 213)");
});

for (const id of ["N006", "N008"]) test(id + " Gecko observes the same owned page after update and removal", () => {
  const r = first.runs.find(row => row.id === id), a = r.run;
  checkSamples(r);
  assert.match(r.downloadSHA, digest);
  assert.ok(r.sign && r.accepted && r.notarized);
  assert.equal(a.backend, "gecko-bidi");
  assert.equal(a.role, "headless owned test document");
  assert.ok(a.xul && a.mozglue && a.pageReady && a.passed && a.samePage && a.absent);
  assert.ok(a.pre.original && a.exited && a.listenerClosed && a.launchExit === 0);
  assert.deepEqual([a.first, a.update, a.remove], ["applied", "updated", "removed"]);
  assert.deepEqual([a.pre.count, a.initial.count, a.updated.count, a.after.count], [0, 2, 2, 0]);
  assert.deepEqual([a.initial.text, a.click, a.updated.text], ["0", "1", "0"]);
  for (const v of [a.initial, a.updated]) {
    assert.equal(v.color, "rgb(17, 24, 39)");
    assert.equal(v.buttons, 1);
  }
  assert.deepEqual(a.pre, a.after);
  assert.deepEqual(a.after, a.final);
});

test("eight distinct product records keep their first evidence, including five pre-submission stops", () => {
  const pool = load("selection.json");
  const stops = load("stops-first.json");
  assert.equal(pool.length, 8);
  assert.equal(new Set(pool.map(p => p.name)).size, pool.length);
  assert.deepEqual(pool.map(p => p.id), [...first.runs, ...stops].map(p => p.id).sort());
  assert.deepEqual(pool.filter(p => p.prior).map(p => p.prior), ["M012", "M040"]);
  for (const item of pool) {
    assert.match(item.source, /^https:\/\//);
    assert.match(item.sha256, digest);
    assert.match(item.selectionHash, digest);
  }
  for (const p of stops) {
    assert.match(p.sha, digest);
    assert.ok(!p.record.submitted);
    for (const v of p.extra) assert.match(v.sha, digest);
  }
  const [nw, orion, phoenix, sigil, wps] = stops;
  assert.ok(nw.record.signed && !nw.record.accepted && nw.extra[0].data.matched);
  assert.equal(orion.record.loads, 0);
  assert.ok(orion.extra.at(-1).data.absent);
  assert.ok(phoenix.record.editorSelectedOwnFile && !phoenix.record.pageMarkerInPreview && !phoenix.record.appRunningAfter);
  assert.ok(sigil.record.sequence.every(p => p.pages === 2 && p.candidates === 0));
  assert.deepEqual(sigil.quality, observationQuality(sigil.record.sequence.map(p => p.ms)));
  assert.ok(sigil.extra[0].data.gone && sigil.extra[0].data.unchanged);
  const end = wps.extra[0].data;
  assert.ok(!wps.record.present && end.childAbsent && end.appAbsent && end.verifiedDigest && !end.mounted);
});

test("the Sigil XHTML observation correction does not turn a failed click into a pass", () => {
  const { outcome, runs } = load("sigil.json");
  assert.equal(outcome, "部分通过");
  assert.equal(runs.length, 4);
  for (const r of runs) {
    const a = r.raw;
    assert.ok(a.owner && a.gone && a.closed && a.unchanged && a.restored);
    assert.equal(a.fixture, runs[0].raw.fixture);
    assert.deepEqual(observationQuality(a.samples), r.quality);
    if (!a.submitted) continue;
    assert.ok(a.same && a.cleaned && r.cleaned && !r.exitPass);
    assert.ok(r.selection.length >= 5 && a.samples.at(-1) - a.samples[0] >= 4000);
    assert.deepEqual(r.selection.map(p => p.ms), a.samples);
    assert.ok(r.selection.every(p => p.token === a.after.token && p.matchCount === 1 &&
      p.candidates === 1 && p.view.visible && p.view.complete && !p.view.blocked && p.view.structure));
  }
  const [initial, interrupted, repeated, diagnostic] = runs;
  assert.equal(initial.checks.mounted.background, null);
  assert.equal(interrupted.raw.exception, "TypeError");
  assert.equal(interrupted.raw.submitted, false);
  for (const { checks } of [repeated, diagnostic]) {
    const p = checks.mounted;
    assert.equal(p.type, "application/xhtml+xml");
    assert.equal(p.upperDiv, false);
    assert.equal(p.localDiv, true);
    assert.equal(p.rootNS, "http://www.w3.org/1999/xhtml");
    assert.equal(p.buttonNS, p.rootNS);
    assert.equal(p.background, "rgb(76, 85, 213)");
    assert.equal(checks.interaction.clicks, "0");
  }
  const c = diagnostic.checks;
  assert.equal(c.later.clicks, "0");
  assert.equal(c.later.label, c.mounted.label);
  assert.equal(c.interaction.disabled, false);
  assert.deepEqual([c.before.nodes, c.mounted.nodes, c.updated.nodes, c.after.nodes], [0, 2, 2, 0]);
  const steps = [c.apply, c.update, c.remove, c.absent];
  assert.deepEqual(steps.map(s => s.status), ["applied", "updated", "removed", "absent"]);
  assert.ok(steps.every(s => s.id === c.apply.id));
});
