import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const { calibration, runs } = JSON.parse(readFileSync(
  new URL("../../docs/validation/t122/observations.json", import.meta.url), "utf8",
));

const samples = ["P03-WIN", "P06-WIN", "P08-WIN", "P14-WIN", "P16-WIN", "W04-WIN"];
const bySample = id => runs.filter(r => r.sample === id);

// This measures native window continuity only. It cannot establish page identity.
function visibleTail(frames) {
  let previous;
  let count = 0;
  let start;
  let last = -1;
  for (const frame of frames) {
    assert.ok(Number.isFinite(frame.at) && frame.at >= 0 && frame.at > last);
    const gap = frame.at - last;
    last = frame.at;
    if (!frame.window || frame.visible !== true || frame.owned !== true) {
      count = 0;
      previous = undefined;
      continue;
    }
    if (previous !== frame.window || gap > 1500) {
      count = 0;
      start = frame.at;
    }
    previous = frame.window;
    count++;
  }
  return { count, span: count ? last - start : 0 };
}

test("a visible calibration window does not guarantee a matched control", () => {
  assert.deepEqual(calibration.map(c => c.check), ["id", "label"]);
  for (const c of calibration) {
    assert.ok(c.interactive && !c.elevated && c.closed);
    assert.equal(c.frames.length, 7);
    assert.ok(c.frames.every(f => f.visible && f.own));
    assert.equal(c.ok, c.frames.every(f => f.matched));
  }
  assert.deepEqual(calibration.map(c => c.ok), [false, true]);
});

test("six original-profile pairs, with only three independent restarts", () => {
  assert.equal(new Set(runs.map(r => r.run)).size, 12);
  assert.equal(runs.length, 12);
  for (const id of samples) {
    const pair = bySample(id);
    assert.deepEqual(pair.map(r => r.round), ["first", "follow"]);
    const warm = ["P06-WIN", "P08-WIN", "P14-WIN"].includes(id);
    assert.equal(pair[1].prior, warm ? pair[0].run : null);
  }
});

test("recheck ownership, observation budget and last continuous window separately", () => {
  let total = 0;
  for (const run of runs) {
    assert.equal(run.session, calibration[1].session);
    assert.ok(run.session > 0 && run.interactive && !run.elevated);
    assert.equal(run.profile, "existing");
    assert.ok(run.readyMs <= 60000 && run.frames.at(-1).at <= 15000);
    assert.ok(run.frames.every(f => f.visible && f.owned));
    total += run.frames.length;
    const tail = visibleTail(run.frames);
    assert.ok(tail.count >= 5 && tail.span >= 4000, run.run);
    assert.equal(run.write, false);
  }
  assert.equal(total, 202);
});

test("window replacement resets the interval, and late dialogs remain visible", () => {
  const [mockitt] = bySample("P08-WIN");
  assert.notEqual(mockitt.frames[0].window, mockitt.frames[1].window);
  assert.equal(visibleTail(mockitt.frames).count, mockitt.frames.length - 1);
  assert.ok(mockitt.frames.every(f => f.documents === 0 && f.controls === 0));
  for (const run of bySample("W04-WIN")) {
    const initial = run.frames.findIndex(f => f.flags.includes("welcome"));
    assert.ok(initial >= 0 && run.frames[initial].dialogs === 0);
    assert.ok(run.frames.slice(initial + 1).some(f => f.dialogs > 0));
    assert.equal(run.frames.at(-1).dialogs, 1);
  }
});

test("a missing, unowned or intermittently visible window invalidates earlier samples", () => {
  const frames = bySample("P03-WIN")[0].frames;
  for (const change of [{ window: "" }, { owned: false }, { visible: false }]) {
    const cut = frames.slice(0, -2).concat({ ...frames.at(-2), ...change }, frames.at(-1));
    assert.equal(visibleTail(cut).count, 1);
  }
  const end = frames.at(-1);
  assert.equal(visibleTail([...frames, { ...end, at: end.at + 1501 }]).count, 1);
});
