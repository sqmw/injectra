import assert from "node:assert/strict";
import { test } from "node:test";
import { reviewReadiness, reviewLegacyReadiness } from "./readiness.mjs";
import { observationQuality } from "./observation-quality.mjs";

const primary = { id: "p", role: "main", isolated: true, ready: true, blocked: false };
const other = { ...primary, id: "s", role: "other" };
const sample = (at, views = [primary, other]) => ({ at, total: views.length, views });
const series = (step = 1000, n = 5) => Array.from({ length: n }, (_, i) => sample(i * step));

test("order does not change identity, including on the final observation", () => {
  const trace = series();
  trace[4].views.reverse();
  assert.deepEqual(reviewReadiness(trace), { qualified: true, reason: "stable", count: 5, span: 4000 });
});

test("missing views, duplicated IDs, unknown, ambiguous and unbound roles stop review", () => {
  for (const [bad, reason] of [
    [{ ...sample(5000), total: 3 }, "incomplete-set"],
    [sample(5000, [primary, primary]), "invalid-id"],
    [sample(5000, [primary, { ...other, role: "unknown" }]), "unknown-role"],
    [sample(5000, [other]), "not-unique"],
    [sample(5000, [primary, { ...other, role: "main" }]), "not-unique"],
    [sample(5000, [primary, { ...other, isolated: false }]), "unbound"],
    [sample(5000, [{ ...primary, blocked: undefined }]), "blocked"],
  ]) assert.equal(reviewReadiness([...series(), bad]).reason, reason);
});

test("a late blocker revokes readiness and a new full window is required", () => {
  const trace = [...series(), sample(4900, [{ ...primary, blocked: true }, other])];
  assert.equal(reviewReadiness(trace).reason, "blocked");
  const recovery = series().map(f => ({ ...f, at: f.at + 5000 }));
  assert.equal(reviewReadiness([...trace, ...recovery.slice(1)]).qualified, false);
  assert.equal(reviewReadiness([...trace, ...recovery]).qualified, true);
});

test("observed target, peer or resource changes reset the interval", () => {
  for (const end of [
    sample(5000, [primary]),
    sample(5000, [primary, { ...other, id: "replaced" }]),
    sample(5000, [other, { ...primary, resource: "another" }]),
    sample(5000, [{ ...primary, role: "other" }, { ...other, role: "main" }]),
  ]) assert.equal(reviewReadiness([...series(), end]).count, 1);
});

test("sample count, span and deadline are still binding", () => {
  assert.equal(reviewReadiness(series(500)).qualified, false);
  assert.equal(reviewReadiness(series(1500, 4)).qualified, false);
  assert.equal(reviewReadiness(series(1500, 11)).qualified, true);
  for (const at of [4000, 3999, 15001, NaN]) {
    assert.equal(reviewReadiness([...series(), sample(at)]).reason, "invalid-time");
  }
});

test("report long gaps separately without discarding matching observations", () => {
  const trace = [0, 1500, 3065, 4065, 5633].map(at => sample(at));
  assert.equal(reviewLegacyReadiness(trace).qualified, false);
  assert.equal(reviewReadiness(trace).qualified, true);
  assert.deepEqual(observationQuality(trace.map(f => f.at)), {
    status: "sparse", maxGapMs: 1568, overLimit: 2,
    gaps: [{ from: 1500, to: 3065, duration: 1565 }, { from: 4065, to: 5633, duration: 1568 }],
  });
  assert.equal(reviewReadiness([...trace, sample(9000, [other])]).qualified, false);
  for (const times of [[], [0], [0, 0], [1, NaN], [500, 400], [null, 2000]]) {
    assert.equal(observationQuality(times).maxGapMs, null);
  }
});

test("restart requires prior exit, new instance, expected resource and non-demo state", () => {
  const restart = { expected: "blank", previousClosed: true, fresh: true };
  const trace = (fields = {}) => series().map(f =>
    sample(f.at, [{ ...primary, resource: "blank", demo: false, ...fields }]));
  assert.equal(reviewReadiness(trace(), { restart }).qualified, true);
  for (const fields of [{ demo: true }, { demo: undefined }, { resource: "Demo" }]) {
    assert.equal(reviewReadiness(trace(fields), { restart }).qualified, false);
  }
  for (const fields of [{ previousClosed: false }, { fresh: false }, { expected: "" }]) {
    assert.equal(reviewReadiness(trace(), { restart: { ...restart, ...fields } }).qualified, false);
  }
});
