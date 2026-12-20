import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { observationQuality } from "./observation-quality.mjs";
import { reviewReadiness, reviewLegacyReadiness } from "./readiness.mjs";

const load = name => JSON.parse(readFileSync(new URL("../../docs/validation/" + name, import.meta.url)));
const history = load("t128/history.json");

test("historical gaps belong to separate clocks and missing observations remain unknown", () => {
  const timed = history.rows.filter(r => Object.values(r.series).some(s => s.points >= 2));
  assert.equal(history.rows.length, 176);
  assert.equal(timed.length, 137);
  assert.equal(history.missing.untimed.length, history.rows.length - timed.length);
  const passed = history.rows.filter(r => r.outcome === "pass");
  assert.equal(passed.length, 36);
  const observed = passed.filter(r => r.series.selection);
  assert.equal(observed.length, 27);
  assert.equal(Math.max(...observed.map(r => r.series.selection.maxMs)), 1250);
  for (const [phase, summary] of Object.entries(history.phases)) {
    const group = timed.filter(r => r.series[phase]);
    assert.equal(group.length, summary.series);
    assert.equal(Math.max(...group.map(r => r.series[phase].maxMs)), summary.maximum);
    assert.deepEqual(group.filter(r => r.series[phase].over.length).map(r => r.id).sort(), [...summary.over].sort());
  }
  const extra = history.rows.find(r => r.id === "P05-MAC-43cde2fd-e6f6238d");
  assert.equal(extra.outcome, "pass");
  assert.equal(extra.series.preparation.maxMs, 1526);
  assert.equal(extra.series.selection.maxMs, 784);
});

test("recompute archived T-121 points with both policies, not the original result label", () => {
  const traces = load("t121/traces.json");
  assert.equal(traces.length, history.replay.results.length);
  for (const trace of traces) {
    const reporting = history.replay.results.find(r => r.id === trace.run);
    const old = reviewLegacyReadiness(trace.frames);
    const actual = reviewReadiness(trace.frames);
    assert.deepEqual(old, reporting.before);
    assert.deepEqual(actual, reporting.withoutGap);
    assert.equal(actual.qualified, old.qualified);
    const gaps = observationQuality(trace.frames.map(f => f.at));
    if (gaps.overLimit) {
      const { series } = history.exceedances.find(r => r.id === trace.run);
      assert.deepEqual(gaps.gaps.map(g => [g.from, g.to, g.duration]), series.selection.over);
      assert.ok(["incomplete-set", "short-window"].includes(actual.reason));
    }
  }
});
