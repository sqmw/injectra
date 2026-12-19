// Replay Windows UI Automation evidence only. No account or Web page identity is inferred here.
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const runs = JSON.parse(readFileSync(
  new URL("../../docs/validation/t122/vscode/observations.json", import.meta.url), "utf8",
));
const [first, menu, repeat, restore] = runs;
const expand = run => run.samples.map(([at, i]) => ({ at, ...structuredClone(run.states[i]) }));
const unique = ids => ids.every(id => id && id !== "unavailable") && new Set(ids).size === ids.length;

// The accessibility tree includes descendants. A matching label at the root alone is insufficient.
function nativeKey({ windows, surfaces, views }) {
  if (windows !== 1 || surfaces !== 1 || views.length !== 1) return;
  const [v] = views;
  const { editor, root, areas, tree, overlaps } = v;
  if (!v.owned || !v.enabled || !v.visible || v.menus !== 0 || !v.key ||
      ![root, ...areas].every(a => a.visible && a.enabled && a.modal === false)) return;
  if (!editor.exactTitle || !editor.welcomeSelected || editor.welcomeTabs !== 1 ||
      !editor.welcomeOption || !editor.explorerSelected || !editor.explorerTab ||
      !editor.explicitNoFolder || editor.textCheckError !== false || editor.trustLabel !== false) return;
  const docs = areas.filter(a => a.kind === "document");
  const dialogs = areas.filter(a => a.kind === "dialog");
  if (docs.length !== 2 || tree?.length !== 2 || dialogs.length > 1 ||
      docs.length + dialogs.length !== areas.length || overlaps.length !== dialogs.length) return;
  const main = tree.find(d => d.welcome.length === 1);
  const sub = tree.find(d => d.welcome.length === 0);
  if (!main?.emptyRecent || !sub || !unique([root.key, ...areas.map(a => a.key), ...main.welcome]) ||
      main.tabCount.length !== 1 || main.tabCount[0] !== 1 || sub.tabCount.length ||
      main.documents.length !== 1 || main.documents[0] !== sub.key || sub.documents.length ||
      main.dialogs.length !== dialogs.length || sub.dialogs.length) return;
  const parent = docs.find(d => d.key === main.key);
  const child = docs.find(d => d.key === sub.key);
  if (!child || !parent || !["welcome", "noFolder"].every(tag =>
    parent.direct.includes(tag) && !child.direct.includes(tag))) return;
  const [overlay] = overlaps;
  if (overlay && (overlay.key !== dialogs[0].key || main.dialogs[0] !== overlay.key ||
      overlay.modal !== "False" || overlay.hasFocus !== false || overlay.coversCenters.length ||
      overlay.touches.some(tag => tag !== "auth"))) return;
  return JSON.stringify([v.key, root.key, main.key, main.welcome[0], sub.key, overlay ?? null]);
}

function tail(points) {
  let last = -1, previous, count = 0, start;
  for (const [at, key] of points) {
    assert.ok(Number.isFinite(at) && at >= 0 && at > last && at <= 15000);
    if (!key || previous !== key || at - last > 1500) {
      count = 0;
      start = at;
    }
    if (key) count++;
    last = at;
    previous = key;
  }
  const span = count ? last - start : 0;
  return { count, span, stable: count >= 5 && span >= 4000 };
}
const review = frames => tail(frames.map(frame => [frame.at, nativeKey(frame)]));

test("four distinct native launches, no payload, original Explorer state on the final launch", () => {
  assert.deepEqual(runs.map(r => r.round), ["boundcheck", "boundary", "cleantab", "layoutproof"]);
  assert.equal(runs.flatMap(r => r.samples).length, 64);
  let end = 0;
  for (const r of runs) {
    assert.ok(r.sample === "W04-WIN" && r.version === "1.149.1" && r.profile === "existing");
    assert.ok(r.session === 1 && r.interactive && !r.elevated && r.ownStarted && r.write === false);
    assert.ok(r.readyMs <= 60000 && Date.parse(r.start) > end && Date.parse(r.end) > Date.parse(r.start));
    end = Date.parse(r.end);
    assert.deepEqual(r.statusEvidence, { code: 0, welcome: 1, emptyTitle: 1, workspaceStats: 0, folders: 0 });
    assert.ok(r.attemptedClose === 1 && r.windowsAfter === 0 && r.remaining === 0);
    if (r !== restore) {
      assert.ok(r.fresh && tail(r.beforeTab).stable && r.mode === "explorer-invoked");
      assert.ok(r.restore === "unconfirmed" && r.afterExplorer);
    }
  }
  assert.equal(repeat.initialExplorer, false);
  assert.equal(restore.restore.status, "already original");
  assert.ok(expand(restore).every(({ views: [v] }) => v.editor.welcomeSelected && !v.editor.explorerSelected));
});

test("rebind the selected tab after a second surface interrupts the third run", () => {
  assert.deepEqual(review(expand(first)), { count: 15, span: 12877, stable: true });
  const frames = expand(repeat);
  assert.deepEqual([frames[4].at, frames[4].surfaces, frames[4].views[0].key], [3504, 2, "w1"]);
  assert.deepEqual(review(frames), { count: 13, span: 9056, stable: true });
  assert.equal(review(frames.slice(0, 9)).stable, false);
  assert.equal(review(expand(restore)).stable, false);
});

test("a collapsed control cannot override a visible menu, and overlap cannot imply clickability", () => {
  assert.equal(menu.accountLabel.expanded, false);
  assert.ok(expand(menu).every(f => f.views[0].menus === 1));
  assert.equal(review(expand(menu)).count, 0);
  const frames = expand(first);
  assert.ok(frames.every(f => f.views[0].editor.welcomeClickable === false));
  frames.at(-1).views[0].overlaps[0].touches.push("welcome");
  assert.equal(review(frames).stable, false);
});

test("reject split labels, a second tab, missing evidence, or a detached document", () => {
  for (const change of [
    v => v.areas[1].direct.push("noFolder"), v => v.tree[0].tabCount[0]++,
    v => v.tree[1].welcome.push("new"), v => v.tree[0].documents.pop(),
    v => v.tree[0].emptyRecent = false, v => v.areas[0].visible = false,
    v => v.owned = false, v => v.editor.textCheckError = true,
  ]) {
    const frames = expand(repeat);
    change(frames.at(-1).views[0]);
    assert.equal(review(frames).count, 0);
  }
});

test("reordering preserves identity while a new tab ID or late gap restarts the interval", () => {
  const frames = expand(repeat);
  frames.at(-1).views[0].areas.reverse();
  frames.at(-1).views[0].tree.reverse();
  assert.ok(review(frames).stable);
  frames.at(-1).views[0].tree[1].welcome[0] = "replacement";
  assert.equal(review(frames).count, 1);
  const delayed = expand(first);
  delayed.at(-1).at = 14999;
  assert.equal(review(delayed).count, 1);
});
