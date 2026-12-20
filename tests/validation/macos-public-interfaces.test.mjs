import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const read = path => readFileSync(new URL("../../docs/validation/" + path, import.meta.url), "utf8");
const load = name => JSON.parse(read("t137/" + name + ".json"));
const snapshot = batch => JSON.parse(read(batch + "/report.html").match(/id="snapshot">(.*?)<\/script>/s)[1]);
const { typora, safari, tauri, devon } = load("interfaces");
const { fileSha, runs } = load("typora");
const hash = /^[a-f0-9]{64}$/;

test("an app dictionary, a browser dictionary and an application marker give different evidence", () => {
  assert.equal(typora.check.scriptable, 1);
  assert.equal(typora.exportExit, 0);
  assert.equal(typora.commands.length, 13);
  assert.ok(!typora.commands.includes(safari.command) && !typora.pageCommandDeclared);
  assert.ok(typora.instanceBeforeDoc[2].emptyAfter && typora.instanceBeforeDoc[2].signatureAfter);
  assert.deepEqual(typora.guardedBeforeLaunch.map(x => x.bytes), [0, 0]);
  assert.equal(safari.parseExit, 0);
  assert.deepEqual(safari.target, ["document", "tab"]);
  assert.equal(safari.command, "do JavaScript");
  assert.ok(!typora.check.safariRunning && !typora.check.safariStartedByProbe && !safari.runningAfter);
  assert.deepEqual(tauri.map(x => x.id), ["M004", "M031"]);
  for (const app of tauri) {
    assert.equal(app.OSAScriptingDefinition, null);
    assert.equal(app.NSAppleScriptEnabled, null);
    assert.deepEqual(app.dictionaryFiles, []);
    assert.ok(app.codesignStrict && !app.launchedThisRound);
    assert.match(app.metadataSHA256, hash);
  }
});

test("DEVONthink 4.5 is a signed static control only, with the trial preserved", () => {
  assert.equal(devon.bundle.CFBundleShortVersionString, devon.source.version);
  assert.equal(devon.source.version, "4.5");
  assert.equal(devon.source.sha256, "b7c6990ce7cad9e69071a8c7e0c2f9d6c18348cc11b839049163d73adcc3add7");
  assert.match(devon.dictionarySha, hash);
  assert.ok(devon.signatureExit === 0 && devon.assessmentExit === 0 && devon.linkedWebKit);
  assert.equal(devon.contract.command, safari.command);
  assert.deepEqual(devon.contract.optionalIn, ["think window", "missing value"]);
  assert.deepEqual(devon.contract.result, ["text", "missing value"]);
  assert.equal(devon.contract.directDocumentOrTabArgument, false);
  assert.equal(devon.automationPermission, "unknown");
  assert.equal(devon.trial, "preserved");
  assert.ok(!devon.installed && !devon.launched && !devon.submitted);
});

test("empty observations break continuity even when the elapsed span exceeds four seconds", () => {
  const gap = times => times.length < 2 ? null : Math.round(Math.max(...times.slice(1).map((v, i) => v - times[i])));
  assert.deepEqual(runs.map(r => r.points.length), [8, 19, 24]);
  for (const r of runs) {
    assert.ok(r.emptyBefore && r.emptyAfter && r.normalQuit && r.signature && r.signatureAfter);
    assert.equal(r.attempted, false);
    assert.equal(r.sha256, fileSha);
    assert.equal(r.sha256After, fileSha);
    assert.match(r.observerSha, hash);
    assert.match(r.recordSha, hash);
    assert.match(r.file, /\.jsonl$/);
    const groups = [];
    let current;
    for (const p of r.points) {
      assert.ok(p.sameInstance);
      if (p.documentMatched && p.firstWindow && p.firstWeb && p.exactText === 1 && p.exactStatic === 1) {
        if (!current) { current = []; groups.push(current); }
        current.push(p.ms);
      } else current = undefined;
    }
    assert.deepEqual(r.segments, groups.map(g => ({ points: g.length, spanMs: Math.round(g.at(-1) - g[0]) })));
    assert.ok(r.segments.every(s => s.points < 5 || s.spanMs < 4000));
    assert.equal(r.sampleMaxGapMs, gap(r.points.map(p => p.ms)));
    assert.equal(r.markerMaxGapMs, gap(groups.flat()));
  }
  const [, detail, follow] = runs;
  assert.deepEqual(detail.segments.map(s => s.points), [3, 6]);
  assert.ok(detail.points.filter(p => p.exactText).every(p => p.rangeReadable && p.rangeWritable && p.windowCount === 2));
  assert.ok(follow.points.every(p => p.axCode === 0));
  assert.equal(follow.points.filter(p => p.state === "empty" && p.windowCount === 0).length, 22);
  assert.equal(follow.points.filter(p => p.exactText).length, 1);
});

test("the new control never changes historical CLI verdicts or increases the launch count", () => {
  const old = snapshot("t136"), current = snapshot("t137"), summary = load("results");
  const rows = read("t137/matrix.csv").trimEnd().split("\n").slice(1);
  assert.deepEqual(current.history, old.history);
  assert.deepEqual(current.products.map(p => p.id), [...old.products.map(p => p.id), "N146"]);
  assert.deepEqual(current.products.filter(p => p.target), summary.products);
  assert.equal(rows.length, 107);
  for (const [i, p] of current.products.entries()) {
    const prior = old.products[i];
    if (prior) {
      for (const k of ["launched", "submitted", "version", "engine", "verdict"]) assert.equal(p[k], prior[k]);
    } else {
      assert.ok(!p.launched && !p.submitted && p.verdict === "未验证");
    }
    assert.equal(p.prior, prior?.verdict ?? "新增");
    const fields = rows[i].slice(1, -1).split('","').map(s => s.replaceAll('""', '"'));
    assert.deepEqual(fields, [
      p.id, p.alias, p.name, p.version, p.category, p.cask, p.rank, p.tier, p.build, p.host,
      p.engine, p.layer, +p.launched, +p.submitted, p.first, p.verdict, p.group, p.note, p.other,
      p.trigger, p.kept, p.history, +p.historicalMatch, p.batch, p.prior, p.priority,
    ].map(v => String(v ?? "")));
  }
  const count = pred => current.products.filter(pred).length;
  assert.deepEqual(Object.values(summary.totals), [
    current.products.length, count(p => p.launched), count(p => p.submitted),
    ...["完整通过", "部分通过", "明确失败", "未验证"].map(k => count(p => p.verdict === k)),
  ]);
  assert.deepEqual(Object.values(summary.totals), [107, 59, 41, 35, 4, 2, 66]);
  for (const file of ["interfaces.json", "typora.json", "matrix.csv", "results.json", "report.html"])
    assert.doesNotMatch(read("t137/" + file), /<script\s+src=|\/Users\/|127\.0\.0\.1|localhost:|file:\/\/|"(?:pid|password|token|secret)"\s*:/i);
});
