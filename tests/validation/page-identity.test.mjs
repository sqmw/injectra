import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { reviewPageIdentity } from "./page-identity.mjs";

const runs = JSON.parse(readFileSync(
  new URL("../../docs/validation/t122/five/observations.json", import.meta.url), "utf8",
));
function expand(run) {
  return run.samples.map(([at, index]) => ({ at, ...structuredClone(run.states[index]) }));
}
const sample = (id, round) => runs.find(r => r.sample === id && r.round === round);
const editor = sample("W04-WIN", "stableview");
const inspect = frames => reviewPageIdentity(editor.sample, frames);

test("replay all measurements, including the failed reader, without carrying state across runs", () => {
  assert.equal(new Set(runs.map(r => r.run)).size, 17);
  assert.equal(runs.flatMap(r => r.samples).length, 275);
  for (const run of runs) {
    assert.ok(run.profile === "existing" && run.session > 0 && !run.elevated);
    assert.ok(run.closedWindows && !run.write);
    assert.deepEqual(reviewPageIdentity(run.sample, expand(run)), run.verdict, run.run);
    assert.equal(run.verdict.stable, !run.toolFailure);
  }
  const failed = sample("W04-WIN", "sidecheck");
  assert.equal(failed.toolFailure, "MethodInvocationException");
  assert.equal(failed.verdict.state, "unobserved");
});

test("independent position checks agree with all five primary observations", () => {
  const primary = runs.filter(r => r.round === "markers");
  assert.equal(new Set(primary.map(r => r.sample)).size, 5);
  for (const run of primary) {
    const repeat = sample(run.sample, "bounds");
    assert.equal(repeat.verdict.state, run.verdict.state);
    assert.ok(repeat.verdict.stable && run.verdict.stable);
  }
});

test("observing no document, a welcome phrase or an empty-looking frame cannot establish a blank resource", () => {
  assert.equal(sample("P08-WIN", "bounds").verdict.state, "no-document");
  assert.equal(sample("P14-WIN", "markers").verdict.state, "welcome-hint");
  assert.equal(sample("P06-WIN", "markers").verdict.state, "vault-and-agreement");
  assert.equal(sample("P16-WIN", "markers").verdict.state, "feeds-and-auth");
  const frame = expand(sample("P16-WIN", "markers")).at(-1);
  const [view] = frame.views;
  view.parts[0].direct = ["feeds"];
  view.parts[0].offscreen = ["auth"];
  assert.equal(reviewPageIdentity("P16-WIN", [frame]).state, "feeds-hint");
});

test("a selected welcome title is weaker than an explicit no-folder marker in the same document", () => {
  assert.equal(sample("W04-WIN", "editorcheck").verdict.state, "welcome-tab");
  assert.deepEqual(editor.verdict, {
    state: "welcome-no-folder", count: 14, span: 12632, dialog: true, stable: true,
  });
  assert.equal(editor.status.code, 0);
  assert.equal(editor.status.welcome, 1);
  assert.equal(editor.status.folders, 0);
  const restore = sample("W04-WIN", "restoreview");
  assert.equal(restore.restore.status, "already original");
  assert.equal(restore.verdict.state, "welcome-tab");
  const frames = expand(editor);
  const [view] = frames.at(-1).views;
  const [main, other] = view.parts;
  main.direct = main.direct.filter(tag => tag !== "noFolder");
  other.direct.push("noFolder");
  const outcome = inspect(frames);
  assert.equal(outcome.state, "welcome-tab");
  assert.equal(outcome.stable, false);
});

test("declared screen-reader signals do not remove non-target windows or action boundaries", () => {
  const frames = expand(editor);
  for (const frame of frames) {
    const [view] = frame.views;
    assert.equal(view.layout.overlaps.length, 1);
    assert.equal(view.layout.overlaps[0].modal, "False");
    assert.ok(!view.layout.overlaps[0].coversCenters.length);
    assert.equal(view.editor.welcomeClickable, false);
    assert.equal(view.parts.filter(p => p.kind === "document").length, 2);
  }
  assert.equal(inspect(frames).dialog, true);
});

test("order changes are harmless but a replacement region, extra window, late sample or lost ownership revokes continuity", () => {
  const frames = expand(editor);
  frames.at(-1).views[0].parts.reverse();
  assert.deepEqual(inspect(frames), editor.verdict);
  for (const mutate of [
    point => { point.views[0].parts[0].key = "changed"; },
    point => { point.views[0].parts[0].visible = false; },
    point => { point.views[0].owned = false; },
    point => { point.surfaces = 2; },
    point => { point.at = 15001; },
  ]) {
    const changed = structuredClone(frames);
    mutate(changed.at(-1));
    assert.equal(inspect(changed).stable, false);
  }
  frames.at(-1).at = frames.at(-2).at + 1501;
  assert.ok(inspect(frames).stable);
});
