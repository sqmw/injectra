import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { observationQuality } from "./observation-quality.mjs";

const read = name => JSON.parse(readFileSync(new URL("../../docs/validation/t130/" + name + ".json", import.meta.url)));
const distribution = read("distribution");
const cmux = read("cmux");
const digest = /^[a-f0-9]{64}$/;
const ids = ["N130", "N131", "N132", "N133"];

test("signed installation, two non-executed images and a source test build are different cases", () => {
  assert.deepEqual(distribution.items.map(x => x.id), ids);
  const [release, inav, beta, board] = distribution.items;
  for (const app of [release, inav, beta]) {
    assert.equal(app.existing, false);
    assert.match(app.sha256, digest);
    assert.equal(app.observed, app.sha256);
    assert.ok(app.package.detached);
  }
  assert.ok(release.package.present && release.package.originalAbsent && release.package.notarized && release.package.accepted);
  assert.ok(inav.package.electron && !inav.package.nwjs);
  assert.ok(beta.package.nwjs && !beta.package.electron && beta.package.rejected);
  for (const { package: pkg } of [inav, beta]) {
    assert.ok(!pkg.signature && !pkg.accepted && !pkg.installed && !pkg.launched && !pkg.submitted);
  }
  assert.equal(board.commit, board.built.commit);
  assert.ok(board.built.unmodified && board.built.linksWebkit && !board.prefs && !board.existing);
  for (const file of ["A.js", "B.js", "list.js", "remove.js"]) assert.match(distribution.sdk.artifacts[file], digest);
});

test("all cmux attempts preserve their original stage and individual sampling windows", () => {
  assert.equal(cmux.formalCli, false);
  assert.deepEqual(cmux.runs.map(q => q.stoppedAt), ["initial", "list", "list", "B", "list", null]);
  const prior = cmux.runs[3];
  assert.ok(prior.rows.some(r => r.stage === "error" && r.value.phase === "B"));
  assert.ok(!prior.rows.some(r => r.stage === "done"));
  for (const attempt of cmux.runs) {
    assert.match(attempt.sha, digest);
    assert.ok(attempt.tabClosed && attempt.closed);
    for (const group of attempt.groups) {
      assert.deepEqual(group.ms, attempt.rows.filter(r => r.stage === group.stage).map(r => r.ms));
      assert.deepEqual(group.quality, observationQuality(group.ms));
    }
  }
  const end = cmux.exit.facts;
  assert.ok(end.cmuxAbsent && end.qaRunnerAbsent && end.linkedWebKit);
});

function checkExternal(run) {
  const { rows, groups } = run;
  const selected = stage => rows.filter(p => p.stage === stage).map(p => p.value);
  const expected = ["initial", "A0", "A1", "B0", "restore"];
  assert.deepEqual(groups.map(p => p.stage), expected);
  for (const { stage, ms } of groups) {
    if (stage !== "restore") assert.ok(ms.length >= 5 && ms.at(-1) - ms[0] >= 4000);
    const present = ["A0", "A1", "B0"].includes(stage);
    for (const state of selected(stage)) {
      assert.ok(state.owned && state.webkit && state.wk && !state.chrome);
      assert.equal(state.scripts, 0);
      assert.equal(state.buttons, +present);
      assert.equal(state.styles, +present);
      assert.equal(state.visible, present);
      assert.equal(state.original, !present);
      assert.equal(state.label, present ? stage : "");
      if (present) assert.equal(state.color, "rgb(76, 85, 213)");
    }
  }
  const actions = [...selected("A"), ...selected("B"), ...selected("remove")];
  assert.deepEqual(actions.map(s => s.status), ["applied", "updated", "removed", "absent"]);
  assert.ok(actions.every(a => a.id === "t130-owned-panel"));
  const registry = selected("list").filter(Boolean).map(r => r.bundles);
  assert.deepEqual(registry.map(s => s.length), [0, 1, 1, 1, 0, 0]);
  assert.ok(registry.flat().every(s => s.id === actions[0].id && s.nodes === 2 && s.cleanups === 1));
  assert.deepEqual(selected("error").map(s => s.phase), ["list"]);
  assert.ok(selected("reconcile")[0].original);
  assert.deepEqual(selected("done"), [true]);
}

test("cmux requires an initially script-free owned page, a real state transition and recovery", () => {
  const good = cmux.runs.at(-1);
  checkExternal(good);
  for (const [stage, field, value] of [
    ["initial", "scripts", 1], ["A0", "owned", false], ["A1", "label", "A0"],
    ["B0", "buttons", 2], ["B", "id", "other"], ["restore", "original", false],
  ]) {
    const copy = structuredClone(good);
    copy.rows.find(r => r.stage === stage).value[field] = value;
    assert.throws(() => checkExternal(copy), assert.AssertionError);
  }
});

test("bd board uses the unmodified upstream test binary and the same four Web SDK outputs", () => {
  const board = read("bd-board");
  assert.equal(board.releaseBuild, false);
  assert.equal(board.formalCli, false);
  assert.deepEqual(board.sdk, distribution.sdk.artifacts);
  assert.equal(board.binary, distribution.items.find(item => item.id === board.id).built.program);
  assert.equal(board.runs.length, 6);
  assert.equal(board.runs[0].identityPassed, false);
  assert.equal(board.runs[0].finalCheck.sessionOpened, false);
  for (const run of board.runs) {
    assert.match(run.sha, digest);
    assert.ok(run.finalCheck.pidGone && run.finalCheck.listenerGone);
    for (const { step, ms, quality } of run.groups) {
      assert.deepEqual(ms, run.samples.filter(p => p.step === step).map(p => Math.round(p.ms)));
      assert.deepEqual(quality, observationQuality(ms));
    }
  }
  assert.ok(board.runs.slice(0, -1).every(r => r.stoppedAt && !r.submitted && !r.actions));
  const r = board.runs.at(-1);
  assert.ok(r.submitted && r.binaryMatch && r.unoccupied && r.verifiedListener && r.identityPassed && r.mainOnly);
  assert.deepEqual(r.windowAfter, ["main"]);
  assert.equal(r.exit.exit, 0);
  assert.ok(r.input && r.actions.every(event => event.id === "t130-owned-panel"));
  assert.deepEqual(r.actions.map(event => event.status), ["applied", "updated", "removed", "absent"]);
  assert.deepEqual(r.lists.map(s => s.bundles.length), [0, 1, 0]);
  const states = { initial: null, mounted: "A0", clicked: "A1", updated: "B0", removed: null, restored: null };
  assert.deepEqual(r.groups.map(g => g.step), Object.keys(states));
  assert.equal(r.samples.length, 26);
  for (const { step, ms } of r.groups.slice(0, -1)) {
    assert.ok(ms.length === 5 && ms.at(-1) - ms[0] >= 4000, step);
  }
  for (const p of r.samples) {
    const present = states[p.step] !== null;
    assert.ok(p.home && p.start && p.routeRoot && p.samePage && p.webkit && p.wk);
    assert.equal(p.pageText, r.samples[0].pageText);
    assert.equal(p.core, r.samples[0].core);
    assert.equal(p.runtime, p.step !== "initial");
    assert.deepEqual([p.styles, p.buttons, p.roots], Array(3).fill(+present));
    assert.equal(p.text, states[p.step]);
    assert.equal(p.layout, present);
    if (present) assert.equal(p.bg, "rgb(76, 85, 213)");
  }
});

test("NW.js discovery is timed separately from endpoint selection and never authorizes a license page", () => {
  const p = read("pinegrow"), obs = p.initial.observations;
  const single = obs.filter(v => v.local && v.pages?.length === 1);
  assert.equal(obs.length, 12);
  assert.equal(single.length, 7);
  assert.ok(single.every(v => v.listener && v.chromium138 && v.pages[0].pinegrow && !v.pages[0].gate));
  assert.deepEqual(p.allDiscovery, observationQuality(obs.map(v => v.elapsed)));
  assert.deepEqual(p.oneCandidate, observationQuality(single.map(v => v.elapsed)));
  assert.equal(p.oneCandidate.overLimit, p.exit.discoveryOnly.above1500);
  assert.equal(p.oneCandidate.maxGapMs, p.exit.discoveryOnly.max);
  assert.equal(p.exit.stage, "eligibility");
  assert.ok(!p.initial.submitted && !p.exit.pageConnected && !p.exit.trialAction && !p.exit.cliSubmitted);
  assert.ok(p.exit.loadedNwjsFramework && p.exit.listenerOwnerExited && !p.runningAfter);
  assert.equal(p.exit.remainingBundleProcesses, 0);
  assert.equal(p.exit.independentSocketRecheck, false);
});

test("SDK controls, installer wrappers and consent checks remain distinct from actual submissions", () => {
  const { rows, synology, orion } = read("additional");
  for (const { selection, actual, shaVerified } of rows) {
    assert.equal(shaVerified, true);
    assert.match(selection.sha256, digest);
    if (selection.id !== "N134") assert.ok(actual.accepted && actual.signature && actual.detached);
  }
  const standalone = rows.find(row => row.id === "N134").actual;
  assert.ok(standalone.nwjs && !standalone.accepted && !standalone.launched);
  assert.ok(synology.launcherOnly && synology.authRoot && synology.hasScripts);
  assert.ok(!synology.clientInstalled && !synology.pkgExecuted && !synology.rootRequested);
  assert.ok(!orion.askUserIfNeeded && !orion.permissionRequested && !orion.submitted && orion.absent);
  assert.equal(orion.runningCheck, -1744);
});

test("external product counts reconcile without promoting either SDK run to the formal CLI", () => {
  const { totals, rows } = read("results");
  assert.equal(new Set(rows.map(r => r.id)).size, 8);
  assert.ok(!rows.some(r => r.id === "N134"));
  assert.deepEqual(rows.filter(r => r.submitted).map(r => r.id), ["N130", "N133", "N005"]);
  assert.deepEqual(rows.filter(r => r.cli !== "未提交").map(r => r.id), ["N005"]);
  assert.equal(rows.find(r => r.id === "N005").outcome, read("sigil").result);
  assert.equal(rows.find(r => r.id === "N135").observedMax, read("pinegrow").allDiscovery.maxGapMs);
  const n = pred => rows.filter(pred).length;
  assert.deepEqual(totals, {
    products: rows.length, added: n(r => r.comparison === "新增"), started: n(r => r.launched),
    external: n(r => r.submitted), cli: n(r => r.channel === "正式 CLI"),
    externalSDK: n(r => r.submitted && r.channel.includes("SDK")),
    complete: n(r => r.outcome === "完整通过"), partial: n(r => r.outcome === "部分通过"),
    notVerified: n(r => r.outcome === "未验证"),
  });
  const old = JSON.parse(readFileSync(new URL("../../docs/validation/t129/results.json", import.meta.url))).combined;
  assert.deepEqual([old.selected + totals.added, old.submitted + totals.externalSDK, old.complete], [97, 35, 29]);
  assert.deepEqual([old.launched + n(r => r.launched && r.comparison === "新增"),
    old.untested + n(r => r.outcome === "未验证" && r.comparison === "新增")], [50, 62]);
});

test("recovery covers the verified installation and the non-installed build separately", () => {
  const { cmux, board } = read("recovery");
  assert.ok(cmux.idle && cmux.installedForQA && !cmux.previouslyInstalled && cmux.noOtherCopy);
  assert.equal(cmux.match.observed, cmux.match.files);
  assert.ok(cmux.match.verified && cmux.match.unchangedInode && !cmux.match.differences && cmux.match.detached);
  assert.ok(cmux.complete && cmux.gone && cmux.notRunning && cmux.exit === 0);
  assert.equal(cmux.delta, cmux.after - cmux.before);
  assert.equal(cmux.appBytes, cmux.match.allocated);
  assert.ok(board.exited && !board.installed && board.packageOnly && board.gone && board.sourceUnchanged);
  assert.equal(board.executable, read("bd-board").binary);
  assert.equal(board.delta, board.after - board.before);
  assert.equal(board.removedBytes, board.targetBefore - board.targetAfter);
  const { presence, imagesAbsent } = read("end-state");
  assert.ok(imagesAbsent && presence.length === 8 && presence.every(r => !r.running));
  const present = presence.filter(r => r.packagePresent);
  assert.ok(present.every(r => r.matches));
  assert.deepEqual(present.map(r => r.id).sort(), ["N003", "N005", "N135", "N136"]);
});
