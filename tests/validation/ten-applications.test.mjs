// Offline replay of T-124. No desktop access or live application calls.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const read = file => readFileSync(new URL("../../docs/validation/" + file, import.meta.url), "utf8");
const rows = name => read(name).trim().split(/\r?\n/).slice(1).map(s => s.slice(1, -1).split('","'));
const native = JSON.parse(read("t124/native.json"));
const pages = JSON.parse(read("t124/welcome.json")).runs;
const results = rows("t124/results.csv");
const index = rows("t124/runs.csv");
const record = (id, round) => native.runs.find(r => r.id === id && r.round === round);
const views = r => r.samples.map(([, i]) => r.states[i].views[0]);

test("all outstanding positions have current observations, with one separate renderer comparison", () => {
  const complete = rows("t123/results.csv").filter(row => row[9] === "已验证").map(row => row[0]);
  const prior = rows("t121/results.csv").map(row => row[0]).filter(id => !complete.includes(id));
  assert.equal(new Set(prior).size, 10);
  assert.deepEqual(results.map(row => row[0]), prior);
  const all = [...native.runs, ...pages];
  assert.equal(index.length, 21);
  assert.equal(all.length, index.length);
  assert.equal(new Set(all.map(r => r.run)).size, index.length);
  for (const r of all) {
    const row = index.find(s => s[1] === r.run);
    assert.equal(row[0], r.id);
    assert.equal(row[3], r.version ?? r.actual);
    assert.equal(+row[8], r.calls ?? 0);
    assert.match(row[11], /\.json$/);
    assert.match(row[12], /^[a-f0-9]{64}$/);
  }
  for (const [id, , version, , before, after, result, extra, count] of results) {
    const start = native.initial.find(row => row.id === id);
    const end = native.final.find(row => row.id === id);
    assert.ok(start.identified && start.version === version && end.version === version);
    assert.deepEqual([start.live, end.live], [+before, +after]);
    assert.equal(index.filter(row => row[0] === id).length, +count);
    assert.ok(record(id) || record(id, "business") || record(id, "welcome124"));
    if (id === "W04-WIN") assert.deepEqual([result, extra], ["执行失败", "声明式模式两轮通过"]);
    else assert.deepEqual([result, extra], ["未验证", ""]);
  }
});

test("original background processes are accounted for, and a redisplay is not a restart", () => {
  assert.equal(native.ops, 0);
  const win = native.runs.filter(r => r.session === 1);
  assert.equal(win.reduce((sum, r) => sum + r.samples.length, 0), 187);
  for (const r of win) {
    assert.ok(r.interactive && !r.elevated && r.profile === "existing" && !r.write);
    assert.ok(r.attemptedClose === 1 && r.windowsAfter === 0);
    const current = native.final.find(item => item.id === r.id);
    assert.equal(r.remaining, current.retained);
    if (r.sameInstance) {
      assert.ok(r.prior.startsWith(r.id + "-first-"));
      assert.equal(r.beforeCount, current.retained);
    } else assert.equal(current.retained, 0);
  }
  const map = record("P04-WIN", "business");
  assert.ok(map.same && map.original.toLowerCase() === native.diagram);
  assert.equal(views(map).filter(v => v.parts.some(d => d.matches?.consent && d.matches?.decline &&
    d.inText.includes("legal") && !d.direct.includes("file") && !d.direct.includes("topic"))).length, 16);
});

test("zero timeline items do not imply zero subscriptions, on either desktop", () => {
  const follow = record("P16-MAC");
  assert.equal(follow.version, "0.3.3-beta.0");
  assert.ok(follow.points.some(([, p]) => p.loginRegion));
  const newer = native.runs.find(r => r.additional);
  assert.equal(newer.version, "1.19.0");
  assert.deepEqual(newer.points.map(([, p]) => p.section), ["articles", "pictures", "articles"]);
  assert.ok(newer.points.every(([, p]) => p.sampleFeed && p.zeroItems && !p.explicitEmpty));
  const frames = views(record("P16-WIN", "extra124"));
  assert.ok(frames.at(-1).parts.some(d => d.matches?.noContent && d.matches?.sampleFeed &&
    d.inText.includes("onboarding") && !d.direct.includes("addFeed")));
});

test("workspace controls, sign-in and initial setup cannot stand in for empty business pages", () => {
  const point = id => record(id).points.at(-1)[1];
  assert.ok(point("P06-MAC").intro && !point("P06-MAC").testLabel);
  assert.ok(point("P08-MAC").qrLogin && !point("P08-MAC").editorRoute);
  assert.equal(point("P14-MAC").workspaceGroups, 2);
  assert.ok(views(record("P06-WIN", "business")).every(v =>
    v.parts.some(d => d.direct.includes("agreement") && d.inText.includes("vault"))));
  assert.ok(views(record("P08-WIN", "extra124")).every(v => v.parts.length === 0 && v.shape.Pane === 3));
  assert.ok(views(record("P14-WIN", "extra124")).at(-1).parts.some(d =>
    d.inText.includes("welcome") && d.inText.includes("credentialOption") && !d.direct.includes("noFolder")));
});
