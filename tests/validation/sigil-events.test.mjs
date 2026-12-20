import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { observationQuality } from "./observation-quality.mjs";

const read = batch => JSON.parse(readFileSync(new URL(`../../docs/validation/${batch}/sigil.json`, import.meta.url)));
const evidence = read("t130");
const prior = read("t129");
const [first, control, media] = evidence.rows;

test("three independent Sigil observations keep the same owned EPUB, verified target and recovery", () => {
  assert.deepEqual(evidence.rows.map(r => r.kind), ["first", "control", "media"]);
  for (const { file, record: r, sequence, quality, sha } of evidence.rows) {
    assert.equal(r.fixture, prior.runs.at(-1).raw.fixture);
    assert.match(sha, /^[a-f0-9]{64}$/);
    assert.ok(r.owner && r.unchanged && r.gone && r.closed && r.restored && r.exit === 0, file);
    assert.deepEqual(r.samples, sequence.map(s => s.ms));
    assert.deepEqual(quality, observationQuality(r.samples));
    assert.ok(sequence.length >= 5 && sequence.at(-1).ms - sequence[0].ms >= 4000);
    assert.ok(sequence.every(s => s.token && s.token === sequence[0].token && s.candidates === 1 &&
      s.view.visible && s.view.structure && s.view.complete && !s.view.blocked));
  }
});

test("a successful input command and correct paint do not imply callback execution", () => {
  assert.equal(evidence.result, "部分通过");
  for (const r of [first, control]) {
    const q = r.actions;
    assert.ok(r.record.submitted && r.record.same && r.cleaned && !r.passed);
    const p = q.probe;
    assert.ok(p.enabled && p.hit && p.same && p.sameAfter && p.sameRoot && p.returned);
    assert.deepEqual(p.events, []);
    assert.equal(p.entered, "0");
    for (const state of [q.mounted, q.interaction, q.later, q.updated]) {
      assert.equal(state.nodes, 2);
      assert.equal(state.buttons, 1);
      assert.equal(state.background, "rgb(76, 85, 213)");
      assert.equal(state.clicks, "0");
    }
    assert.equal(q.interaction.entered, "0");
    assert.equal(q.later.entered, "0");
    assert.equal(q.later.label, q.mounted.label);
    assert.equal(q.before.nodes, 0);
    assert.equal(q.after.nodes, 0);
    const actions = [q.apply, q.update, q.remove, q.absent];
    assert.ok(actions.every(action => action.id && action.id === q.apply.id));
    assert.deepEqual(actions.map(action => action.status), ["applied", "updated", "removed", "absent"]);
  }
  const q = control.actions;
  assert.ok(q.control.connected && !q.control.disabled && q.pointer.returned);
  assert.equal(q.control.count, 0);
  assert.equal(q.later.events, "");
});

test("document-level scripting reports match the upstream default and the observed missing key", () => {
  assert.equal(media.record.submitted, false);
  assert.equal(media.sequence.length, 6);
  assert.ok(media.sequence.every(p => p.view.scriptingNone === true && p.view.scriptingEnabled === false));
  assert.equal(evidence.source.tag, media.record.version);
  assert.equal(evidence.defaultValue, 0);
  assert.ok(!evidence.overrideSeenInShell && !evidence.overrideSeenInLaunch);
  assert.ok(evidence.setting.sectionPresent && !evidence.setting.explicitlyPresent && evidence.setting.readOnly);
  assert.equal(evidence.setting.keyCount, 0);
});
