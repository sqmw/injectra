import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { reviewNativeRoles } from "./role-evidence.mjs";

const { calibration, runs } = JSON.parse(readFileSync(
  new URL("../../docs/validation/t122/roles/observations.json", import.meta.url), "utf8",
));

const point = (at, changes = {}) => ({
  at, surfaces: 1, windows: 1, views: [{
    key: "a", owned: true, visible: true, enabled: true, docs: 1, dialogs: 0,
    modal: false, flags: ["graph"], ...changes,
  }],
});
const regular = [0, 1000, 2000, 3000, 4000].map(at => point(at));

test("calibration separates a visible label from a matched category", () => {
  assert.ok(calibration.before.every(f => f.visible && f.matched && !f.flags.length));
  assert.deepEqual(calibration.after.map(f => f.flags), [
    ["demo"], ["demo"], ["test"], ["test"], ["emptyFeeds"], ["emptyFeeds"], [],
  ]);
  assert.ok(calibration.after.every(f => f.own && f.visible && f.matched));
});

test("a persistent hint never grants access and cannot prove graph binding", () => {
  const result = reviewNativeRoles("P03-WIN", regular);
  assert.deepEqual(result, {
    hint: "graph", state: "role-hint", count: 5, span: 4000, steadySignal: true,
  });
  const last = point(5000, { flags: ["demo", "graph"] });
  const changed = reviewNativeRoles("P03-WIN", [...regular, last]);
  assert.equal(changed.state, "demo");
  assert.equal(changed.count, 1);
  assert.equal(changed.steadySignal, false);
});

test("extra windows, missing observations and lost ownership invalidate the tail", () => {
  for (const last of [
    { ...point(5000), surfaces: 2 }, { ...point(5000), windows: 0 },
    { at: 5000 }, point(5000, { owned: false }), point(5000, { visible: false }),
    point(5000, { flags: undefined }),
  ]) {
    const result = reviewNativeRoles("P03-WIN", [...regular, last]);
    assert.equal(result.count, 0);
    assert.equal(result.steadySignal, false);
  }
});

test("timing limits, new handles, and loss of continuity cannot be bridged", () => {
  assert.ok(reviewNativeRoles("P03-WIN", [...regular, point(5501)]).steadySignal);
  for (const last of [point(4000), point(15001), point(5000, { key: "b" })]) {
    assert.equal(reviewNativeRoles("P03-WIN", [...regular, last]).steadySignal, false);
  }
  assert.equal(reviewNativeRoles("P03-WIN", regular.slice(1)).steadySignal, false);
});

test("order of observations within a frame is irrelevant, but moving a hint is not", () => {
  const pieces = [
    { kind: "document", flags: ["welcome", "auth"] },
    { kind: "dialog", flags: [] },
  ];
  const observed = regular.map(({ at }) => point(at, {
    flags: ["auth", "welcome"], dialogs: 1, parts: pieces,
  }));
  observed[4].views[0].parts = [
    pieces[1], { kind: "document", flags: ["auth", "welcome"] },
  ];
  assert.equal(reviewNativeRoles("W04-WIN", observed).steadySignal, true);
  observed[4].views[0].parts = [
    { kind: "document", flags: ["welcome"] }, { kind: "dialog", flags: ["auth"] },
  ];
  assert.equal(reviewNativeRoles("W04-WIN", observed).count, 1);
});

test("replay all recorded runs with their own session, evidence and clock", () => {
  const primary = runs.filter(r => r.round === "roles");
  assert.equal(new Set(primary.map(r => r.sample)).size, 6);
  assert.equal(new Set(runs.map(r => r.run)).size, runs.length);
  for (const r of runs) {
    assert.ok(r.session > 0 && r.interactive && !r.elevated);
    assert.equal(r.profile, "existing");
    assert.equal(r.write, false);
    assert.deepEqual(reviewNativeRoles(r.sample, r.frames), r.observation);
  }
  for (const r of primary) {
    const scoped = runs.find(x => x.sample === r.sample && x.round === "regions");
    assert.ok(scoped);
    assert.equal(scoped.observation.hint, r.observation.hint);
    assert.equal(scoped.observation.state, r.observation.state);
  }
});

test("welcome and account labels outside the dialog are not proof of a login dialog", () => {
  const scoped = runs.find(r => r.sample === "W04-WIN" && r.round === "regions");
  const view = scoped.frames.at(-1).views[0];
  assert.equal(scoped.observation.hint, "welcome");
  assert.equal(scoped.observation.state, "dialog-signal");
  assert.ok(view.parts.some(p => p.kind === "document" && p.flags.includes("auth")));
  assert.ok(view.parts.some(p => p.kind === "dialog"));
  assert.ok(view.parts.filter(p => p.kind === "dialog").every(p => !p.flags.includes("auth")));
});

test("an empty subscription list and a test graph are not inferred from generic labels", () => {
  for (const run of runs.filter(r => ["P03-WIN", "P16-WIN"].includes(r.sample))) {
    const flags = run.frames.flatMap(f => f.views.flatMap(v => v.flags));
    assert.ok(!flags.includes("test") && !flags.includes("emptyFeeds"));
    assert.ok(run.observation.steadySignal);
    assert.equal(run.observation.hint, run.sample === "P03-WIN" ? "graph" : "feeds");
  }
});
