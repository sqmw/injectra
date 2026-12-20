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

test("Gecko CLI controller observes the same owned page after updating and removing", () => {
  const r = first.runs.find(row => row.id === "N006"), a = r.run;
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
