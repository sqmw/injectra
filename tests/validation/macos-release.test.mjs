import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { observationQuality } from "./observation-quality.mjs";

const load = name => JSON.parse(readFileSync(new URL("../../docs/validation/" + name + ".json", import.meta.url)));
const get = name => load("t132/" + name);
const { start, deliveries } = get("installs");
const digest = /^[0-9a-f]{64}$/;

test("release audit starts from T-131 and preserves all four version and acquisition records", () => {
  assert.deepEqual(start.previous, load("t131/results").acrossBatches);
  assert.equal(start.cli, load("t128/proof").cli);
  assert.equal(start.qa, 33);
  assert.equal(new Set(start.check.map(r => r.bundle)).size, 33);
  assert.ok(start.check.every(r => r.matched && !r.busy));
  assert.deepEqual(deliveries.map(r => r.id), ["N142", "N143", "N144", "N145"]);
  for (const { id, locked, downloadSHA, matched, verified } of deliveries) {
    assert.ok(verified.originalAbsent && verified.present && verified.provenance);
    assert.ok(verified.original.signed && verified.original.accepted && verified.original.notarized);
    assert.ok(verified.signature && verified.accepted && verified.notarized);
    assert.match(downloadSHA, digest);
    if (id === "N143") {
      assert.equal(matched, null);
      assert.equal(verified.webVersion, "2.2.0-0");
      assert.equal(verified.version, "1.14.2");
    } else {
      assert.ok(matched);
      assert.equal(locked.sha256, downloadSHA);
    }
  }
});

function checkPage(run) {
  const r = run.record;
  assert.ok(r.owner && r.launched && r.submitted && r.restored && r.gone && r.closed && r.same && r.unchanged);
  assert.equal(r.cliHash, start.cli);
  assert.ok(r.cleaned && run.cli.cleaned && !r.after.view.panels);
  assert.match(run.sha, digest);
  assert.match(run.cli.sha, digest);
  assert.deepEqual(observationQuality(r.samples), run.quality);
  assert.deepEqual(run.phases.map(p => p.at), r.samples);
  assert.ok(r.samples.length >= 5 && r.samples.at(-1) - r.samples[0] >= 4000);
  assert.ok(run.phases.every(p => p.candidates === 1 && p.identity && p.identity === r.after.token &&
    p.view.complete && p.view.structure && p.view.visible && !p.view.panels && !p.view.blocked));
  assert.equal(r.checks.before.nodes, 0);
  assert.equal(r.checks.apply.status, "applied");
  assert.equal(r.checks.mounted.nodes, 2);
  assert.equal(r.checks.mounted.background, "rgb(76, 85, 213)");
}

function full(run) {
  checkPage(run);
  const r = run.record, c = r.checks;
  assert.ok(run.cli.passed && r.panelPassed);
  const ops = [c.apply, c.update, c.remove, c.again];
  assert.ok(ops.every(op => op.id && op.id === c.apply.id));
  assert.deepEqual(ops.map(op => op.status), ["applied", "updated", "removed", "absent"]);
  assert.deepEqual([c.before.nodes, c.mounted.nodes, c.updated.nodes, c.after.nodes], [0, 2, 2, 0]);
  assert.deepEqual([c.mounted.clicks, c.interaction.clicks, c.updated.clicks], ["0", "1", "0"]);
  assert.equal(c.interaction.background, c.mounted.background);
  assert.equal(c.updated.background, c.mounted.background);
}

test("OpenBoard has two independent complete application lifetimes in the embedded browser", () => {
  const { rounds } = get("openboard");
  assert.equal(rounds.length, 2);
  const [a, b] = rounds.map(run => run.record);
  assert.ok(a.end < b.start);
  assert.equal(a.exeHash, b.exeHash);
  assert.equal(a.version, b.version);
  assert.notEqual(a.instance, b.instance);
  assert.notEqual(a.fixture, b.fixture);
  assert.notEqual(a.checks.apply.id, b.checks.apply.id);
  assert.notEqual(a.after.token, b.after.token);
  for (const run of rounds) {
    full(run);
    const r = run.record;
    assert.ok(r.qt && r.served === 1 && r.siteClosed);
    assert.equal(r.qtVersion, "QtWebEngine/6.9.3");
    assert.ok(run.phases.every(p => p.pages === 2 && p.role === "built-in browser owned HTML"));
    for (const alter of [
      x => x.record.checks.again.status = "removed", x => x.record.checks.updated.nodes = 4,
      x => x.record.checks.interaction.clicks = "0", x => x.phases[0].identity = "other",
      x => x.record.closed = false,
    ]) {
      const copy = structuredClone(run);
      alter(copy);
      assert.throws(() => full(copy), assert.AssertionError);
    }
  }
});

test("PageEdit first attempt records successful paint but not interaction or an unobserved update", () => {
  const r = get("pageedit-first");
  checkPage(r);
  assert.ok(!r.cli.passed && r.outcome === "部分通过");
  assert.equal(r.record.checks.interaction.clicks, "0");
  assert.equal(r.record.checks.update, undefined);
  assert.ok(r.phases.every(p => p.view.editable && p.view.contentType === "application/xhtml+xml"));
});

test("PageEdit diagnostics retain the negative interaction and collect the missing cleanup", () => {
  const { review, after } = get("pageedit-review");
  checkPage(review);
  const p = review.record.checks;
  assert.ok(review.phases.every(t => t.view.none && !t.view.scripting && t.view.editable));
  assert.ok(p.interaction.connected && !p.interaction.disabled && p.interaction.centerHit);
  assert.ok(p.delayMs >= 700 && p.later.clicks === "0" && p.interaction.clicks === "0");
  assert.equal(p.later.label, p.mounted.label);
  assert.equal(p.update.status, "updated");
  assert.equal(p.apply.id, p.update.id);
  assert.equal(p.updated.nodes, 2);
  assert.equal(p.after.nodes, 0);
  assert.equal(p.again.status, "absent");
  assert.equal(after.record.firstSHA, get("pageedit-first").sha);
  assert.ok(after.record.signed && after.record.noInstance && after.record.fileSame);
  assert.throws(() => full(review), assert.AssertionError);
});

test("Brackets stops at different stages before the one explicit CLI parse failure", () => {
  const { runs } = get("brackets");
  assert.deepEqual(runs.map(r => r.round), ["first", "review", "serial", "foreground"]);
  assert.equal(runs[0].samples.length, 0);
  assert.equal(runs[1].cliStatus, 1);
  assert.equal(runs[1].actions, undefined);
  assert.ok(runs[1].control.descriptor && runs[1].control.match && runs[1].control.mismatchRejected);
  assert.ok(runs[2].samples.some(v => !v.visible));
  assert.deepEqual(runs[2].actions, [{ op: "targets", exit: 0 }]);
  for (const run of runs) {
    assert.ok(run.gone && run.listenerGone && run.documentSame);
    assert.equal(run.documentSHA, runs[0].documentSHA);
    assert.deepEqual(observationQuality(run.samples.map(p => p.time - run.samples[0].time)), run.quality);
  }
  const last = runs[3];
  assert.equal(last.cliSHA, start.cli);
  assert.ok(last.local && last.single && last.samePid && last.match === 1);
  assert.ok(last.samples.length >= 5 && last.samples.at(-1).time - last.samples[0].time >= 4000);
  assert.ok(last.samples.every(p => p.loaded && p.visible && p.workspace && p.nodes === 0 &&
    !p.own && p.chromium === "Chrome/51.0.2704.103"));
  assert.deepEqual(last.actions.map(a => [a.op, a.exit]), [["targets", 0], ["apply", 1]]);
  assert.equal(last.actions[1].message, "Uncaught SyntaxError: Unexpected token function");
  assert.equal(last.mounted.nodes, 0);
});

test("the PDF viewer has page evidence, two profiles and an unresolved style discrepancy", () => {
  const { runs, sameConfiguration } = get("pdf-viewer");
  assert.ok(!sameConfiguration && runs[0].profile !== runs[1].profile);
  for (const { record: r, quality } of runs) {
    assert.equal(r.sha, start.cli);
    assert.ok(r.submitted && r.owner && r.exactTarget && r.closed && r.exited);
    assert.equal(r.first, "applied");
    assert.ok(r.reads.every(s => s.marker && s.viewer && s.url && s.canvas && s.pages === 1));
    assert.ok(r.samples.length >= 5 && r.samples.at(-1) - r.samples[0] >= 4000);
    assert.deepEqual(quality, observationQuality(r.samples));
    assert.equal(r.reads[5].count, 2);
    assert.equal(r.reads[5].color, "rgb(43, 42, 51)");
    assert.ok(!r.passed);
  }
  assert.equal(runs[0].record.fallback, "removed");
  assert.equal(runs[0].record.update, undefined);
  const b = runs[1].record;
  assert.ok(b.cleaned && b.loopbackOnly && b.binaryMatched && !b.stylePass);
  assert.ok(b.styles.length === 4 && b.styles.every(v => v.source && v.node && !v.sheet && !v.correct));
  assert.deepEqual([b.click, b.update, b.remove, b.absent], ["1", "updated", "removed", "absent"]);
  assert.deepEqual(b.reads.slice(5).map(t => t.count), [2, 2, 2, 2, 2, 0, 0]);
  assert.deepEqual(b.reads.slice(5, 9).map(t => t.text), ["0", "0", "1", "0"]);
});

test("only Standard Notes has style rejection evidence, separate from Mattermost visibility", () => {
  const { prior, styles, sigil } = get("review");
  assert.ok(sigil.receiptsMatched && sigil.samples === 6 && sigil.allNone);
  const code = prior.find(r => r.id === "M008");
  assert.ok(code.trustedHTML && code.htmlMount && code.policy && code.cleaned);
  for (const { record: r, quality } of styles) {
    assert.equal(r.cliHash, start.cli);
    assert.ok(r.signatureAfter && r.noListener && r.noProcess && r.restored);
    assert.deepEqual(quality, observationQuality(r.probes?.map(p => p.at) ?? r.samples));
  }
  const [notes, initial, hidden, front] = styles;
  const { policy, updatePolicy, checks } = notes.cli;
  for (const p of [policy, updatePolicy]) assert.ok(p.blockedOwnNode && p.ownStyleHashInRejection);
  for (const v of [checks.mounted, checks.later, checks.updated, checks.updatedLater]) {
    assert.ok(v.style && !v.sheet && v.nodes === 2);
    assert.equal(v.background, "rgba(0, 0, 0, 0)");
  }
  assert.equal(checks.interaction.clicks, "1");
  assert.ok(notes.record.samePage && notes.record.absent && notes.record.actionsComplete);
  assert.equal(checks.again.status, "absent");
  assert.equal(checks.final.nodes, 0);
  assert.ok([initial, hidden, front].every(q => q.record.id === "M047" && !q.record.submitted));
  assert.equal(initial.record.samples.length, 4);
  assert.equal(hidden.quality.status, "missing");
  assert.deepEqual(front.record.probes.map(v => v.visible), [true, true, false]);
  assert.ok(front.record.probes.every(v => v.processMapped && v.listener && v.sameURL && v.ready && !v.blocked));
});

test("OpenBoard package drift is retained independently from two passing page lifecycles", () => {
  const { check, firstPanelPreparedAt, predatesPanel, removed } = get("openboard-audit");
  const { rounds } = get("openboard");
  assert.ok(!removed && predatesPanel && check.originalValid && !check.verified && check.detached);
  assert.ok(check.config.mtime >= rounds[0].record.start && check.config.mtime < firstPanelPreparedAt);
  assert.equal(Date.parse(firstPanelPreparedAt), Number(rounds[0].record.checks.apply.id.split(".").at(-1)));
  assert.equal(check.files, check.observed);
  assert.deepEqual(check.differences, ["/Contents/Resources/etc/OpenBoard.config"]);
  assert.ok(check.exeSame && check.config.before !== check.config.after);
  assert.equal(check.config.added.length, 12);
  assert.equal(check.exeSHA, rounds[0].record.exeHash);
  const r = get("recovery");
  assert.ok(r.noMount && r.intactCLI && r.qaFolderMatches);
  assert.equal(r.priorCount, start.qa);
  assert.equal(r.qaCount, start.qa + deliveries.length);
  assert.ok(r.retained.every(t => t.idle && t.versionSame && t.sameInode));
  assert.deepEqual(r.retained.filter(t => !t.signedNow).map(t => t.id), ["N144"]);
  assert.equal(r.removed.length, 0);
  assert.equal(r.reclaimBytes, 0);
});

test("release screens and product totals keep preflight and new scenarios out of the net gain", () => {
  const { checked, ids, cli } = get("screening");
  assert.equal(cli, start.cli);
  assert.equal(new Set(ids).size, 102);
  assert.equal(checked.length, 11);
  assert.ok(checked.every(s => s.same && s.tag === s.prior));
  const { zotero, edraw, synPackage } = get("preflight");
  assert.ok(zotero.record.inspectApp.routes[0].requiresIsolatedProfile && !zotero.record.launched);
  assert.ok(!edraw.record.launched && edraw.record.frameworks.length === 3);
  assert.ok(synPackage.record.detached && !synPackage.record.installed);
  assert.deepEqual(synPackage.record.frameworks, ["Electron Framework.framework"]);
  const { rows, baseline, totals } = get("results");
  const added = rows.filter(r => !ids.includes(r.id));
  assert.deepEqual(added.map(r => r.id).sort(), deliveries.map(r => r.id));
  assert.equal(rows.filter(r => r.submitted).length, 5);
  assert.equal(rows.filter(r => r.launched).length, 6);
  const counts = { ...baseline };
  for (const row of added) {
    counts.selected++;
    counts.launched += row.launched;
    counts.submitted += row.submitted;
    counts[{"完整通过":"passed", "部分通过":"partial", "明确失败":"failed", "未验证":"notVerified"}[row.cumulative]]++;
  }
  assert.deepEqual(totals, counts);
  assert.equal(totals.selected, totals.submitted + totals.notVerified);
  assert.equal(totals.submitted, totals.passed + totals.partial + totals.failed);
  assert.deepEqual(rows.filter(r => r.result === "完整通过").map(r => r.id), ["N144"]);
  assert.equal(rows.find(r => r.id === "M003").cumulative, "完整通过");
});
