import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { reviewReadiness } from "./readiness.mjs";

// Only the redacted, pre-action evidence is needed. There is no live client here.
const snapshots = JSON.parse(readFileSync(
  new URL("../../docs/validation/t121/traces.json", import.meta.url), "utf8",
));

test("replay actual decision windows without mixing runs or native observations", () => {
  const seen = new Set();
  for (const { run, frames, decision } of snapshots) {
    assert.ok(!seen.has(run) && frames.length, run);
    seen.add(run);
    assert.deepEqual(reviewReadiness(frames), decision, run);
    const reversed = frames.map(frame => ({ ...frame, views: [...frame.views].reverse() }));
    assert.deepEqual(reviewReadiness(reversed), decision, run);
  }
  assert.equal(seen.size, 10);
  assert.deepEqual(snapshots.filter(s => s.decision.qualified).map(s => s.run),
    ["P05-MAC-prepared-529e4aa0"]);
});

test("the first empty task view is too short despite five positive observations", () => {
  const first = snapshots.find(s => s.run === "P05-MAC-today-fda78c17");
  assert.ok(first.frames.some(f => f.views.some(v => v.blocked)));
  assert.deepEqual(reviewReadiness(first.frames),
    { qualified: false, reason: "short-window", count: 5, span: 3326 });
  const retry = snapshots.find(s => s.run === "P05-MAC-prepared-529e4aa0");
  assert.deepEqual(reviewReadiness(retry.frames),
    { qualified: true, reason: "stable", count: 7, span: 4680 });
});

test("a native editor label cannot account for extra unbound application pages", () => {
  const map = snapshots.find(s => s.run === "P04-MAC-doc-53aef342");
  assert.ok(map.frames.some(f => f.views.length === 2 && f.total > 2));
  assert.equal(reviewReadiness(map.frames).reason, "incomplete-set");
});

test("previous Windows Logseq Demo never qualifies as the prepared graph", () => {
  const control = JSON.parse(readFileSync(
    new URL("../../docs/validation/t121/restart-control.json", import.meta.url), "utf8",
  ));
  assert.equal(control.origin, "P03-WIN-supp1-M0aBQI");
  const observations = control.observations;
  assert.equal(observations.length, 20);
  assert.equal(observations.filter(s => s.isDemo && !s.linked).length, 19);
  // Grant all other conditions to test only the resource binding. These are
  // launch-relative offsets, so normalize them to the first observation.
  const frames = observations.map(s => ({
    at: s.at - observations[0].at,
    total: 1,
    views: [{
      id: "test", role: "main", isolated: true, ready: s.isGraph,
      blocked: false, resource: s.linked ? "prepared" : "unconfirmed", demo: s.isDemo,
    }],
  }));
  const restart = { previousClosed: true, fresh: true, expected: "prepared" };
  assert.equal(reviewReadiness(frames).qualified, true);
  assert.equal(reviewReadiness(frames, { restart }).reason, "restart-unconfirmed");
});
