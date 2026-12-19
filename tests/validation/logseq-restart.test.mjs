// Replay only. This test never starts an app, opens a graph, or sends a CLI command.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { reviewReadiness } from "./readiness.mjs";

const docs = new URL("../../docs/validation/", import.meta.url);
const read = path => readFileSync(new URL(path, docs), "utf8");
const proof = JSON.parse(read("t122/logseq/proof.json"));
const plan = read("t122/logseq/plan.md");
const lock = read("m8-v1/lock.md");

function nativeView(point) {
  return point.linkCount === 1 && point.demoCount === 0 && point.documents === 1 &&
    point.main === true && point.clear === true && point.activeGraph === true;
}

function matchesPage(row, target) {
  return row.key === target && row.named === 1 && row.demo === 0 &&
    row.main === true && row.ready === true && row.blocked === false;
}

function checkWindow(points, valid, resource, restart) {
  // A single frame here represents an observation of the selected test document.
  const frames = points.map(point => ({
    at: point.at,
    total: 1,
    views: [{
      id: point.key ?? "native", role: "main", isolated: true,
      ready: valid(point), blocked: !valid(point), resource,
      demo: (point.demoCount ?? point.demo) !== 0,
    }],
  }));
  const result = reviewReadiness(frames, { restart });
  assert.equal(result.qualified, true, "no stable binding");
  return [result.count, result.span];
}

function checkRestart(run, previous, expected) {
  assert.equal(previous.closed, true, "prior exit");
  assert.equal(run.previous, previous.id, "predecessor");
  assert.ok(run.fresh && run.id !== previous.id, "new instance");
  assert.ok(Date.parse(run.start) > Date.parse(previous.end), "overlapping instances");
  assert.equal(run.version, previous.version);
  assert.ok(expected && run.dbBefore === expected && run.dbAfter === expected, "resource changed");
  const restart = { previousClosed: previous.closed, fresh: run.fresh, expected };
  const native = checkWindow(run.native, nativeView, run.dbBefore, restart);
  const v = run.verified;
  if (!v) return { native };
  assert.ok(v.localOwner && v.sameInstance && v.live, "missing host proof");
  assert.ok(v.readyMs >= run.native.at(-1).at && v.readyMs <= 60000);
  assert.ok(v.selectionMs >= v.frames.at(-1).at && v.selectionMs <= 15000);
  assert.ok(v.target && nativeView(v.endGraph), "missing final graph proof");
  const web = checkWindow(v.frames, p => matchesPage(p, v.target), run.dbBefore, restart);
  assert.deepEqual(v.guards.map(g => g.stage), ["initial", "A", "click", "B", "remove", "restored"]);
  assert.ok(v.guards.every(g => matchesPage(g, v.target)), "identity lost during operation");
  return { native, web };
}

function checkLifecycle(v) {
  assert.ok([v.cli, v.content].every(hash => /^[0-9a-f]{64}$/.test(hash) && lock.includes(hash)));
  assert.equal(v.unknown, false);
  assert.equal(v.remains, false);
  assert.deepEqual(v.receipts.map(r => [r.verb, r.code, r.status]), [
    ["apply", 3, undefined], ["apply", 0, "applied"], ["apply", 0, "updated"],
    ["remove", 0, "removed"],
  ]);
  assert.equal(v.receipts[0].certainty, "NotExecuted");
  assert.equal(v.receipts[0].error, "TargetNotFound");
  assert.ok(v.receipts.every(r => r.ms >= 0 && r.ms <= 30000));
  for (const stage of ["before", "negative", "A", "click", "B", "removed"]) {
    const present = ["A", "click", "B"].includes(stage);
    const { page, items } = v.observations[stage];
    assert.deepEqual(items, present ? ["owned.t112"] : []);
    const color = stage === "B" ? "rgb(76, 85, 213)" : "rgb(17, 24, 39)";
    assert.deepEqual(page, {
      nodes: present ? 2 : 0, buttons: present ? 1 : 0,
      count: present ? (stage === "click" ? "1" : "0") : "",
      color: present ? color : "", live: true,
    });
  }
}

test("one graph, one unassisted restart and two new real-page runs", () => {
  assert.equal(proof.sample, "P03-WIN");
  assert.ok(plan.includes(proof.graph) && proof.creation.matchingChecks === 8);
  assert.match(proof.dbIdentity, /^[0-9a-f]{64}$/);
  assert.equal(proof.restarts.length, 3);
  let previous = proof.creation;
  const windows = proof.restarts.map(run => {
    assert.equal(run.closed, true);
    const result = checkRestart(run, previous, proof.dbIdentity);
    previous = run;
    return result;
  });
  assert.deepEqual(windows[0], { native: [15, 12100] });
  assert.deepEqual(windows[1].web, [6, 4291]);
  assert.deepEqual(windows[2].web, [6, 4314]);
  assert.equal(new Set(proof.restarts.slice(1).map(r => r.verified.target)).size, 2);
});

test("the negative control, both content revisions and cleanup agree in each run", () => {
  for (const run of proof.restarts.slice(1)) checkLifecycle(run.verified);
});

test("same name with a different file, stale instance or missing exit cannot qualify", () => {
  const [prior, run] = proof.restarts;
  for (const fields of [{ dbBefore: "other" }, { dbAfter: "other" }, { fresh: false },
    { previous: "unrelated" }, { start: prior.start }]) {
    assert.throws(() => checkRestart({ ...run, ...fields }, prior, proof.dbIdentity));
  }
  assert.throws(() => checkRestart(run, { ...prior, closed: false }, proof.dbIdentity));
});

test("reject Demo, a second link, a menu or a target change at any operation", () => {
  const [prior, run] = proof.restarts;
  for (const fields of [{ demo: 1 }, { named: 2 }, { blocked: true }, { key: "changed" }]) {
    for (let i = 0; i < run.verified.guards.length; i++) {
      const copy = structuredClone(run);
      Object.assign(copy.verified.guards[i], fields);
      assert.throws(() => checkRestart(copy, prior, proof.dbIdentity), /identity lost/);
    }
  }
  const copy = structuredClone(run);
  copy.native.at(-1).main = false;
  assert.throws(() => checkRestart(copy, prior, proof.dbIdentity), /no stable binding/);
});

test("a success receipt alone cannot excuse a stale node, bad counter or unknown result", () => {
  const v = proof.restarts[1].verified;
  for (const alter of [
    x => { x.observations.negative.items.push("unexpected"); },
    x => { x.observations.B.page.count = "1"; },
    x => { x.observations.removed.page.nodes = 1; },
    x => { x.unknown = true; },
  ]) {
    const copy = structuredClone(v);
    alter(copy);
    assert.throws(() => checkLifecycle(copy));
  }
});
