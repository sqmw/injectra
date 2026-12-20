// The cohort and channel ranking are immutable, independent of later launch results.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const read = file => readFileSync(new URL("../../docs/validation/t128/" + file, import.meta.url), "utf8");
function table(file) {
  const [header, ...rows] = read(file).trim().split(/\r?\n/).map(line => line.slice(1, -1).split('","'));
  for (const row of rows) assert.equal(row.length, header.length);
  return rows;
}
const pool = table("pool.csv");
const audience = table("audience.csv");

test("T-128 selects products once, independently of edition, install and runtime status", () => {
  assert.equal(pool.length, 85);
  assert.equal(new Set(pool.map(r => r[0])).size, pool.length);
  assert.equal(new Set(pool.map(r => r[1])).size, pool.length);
  assert.equal(new Set(pool.map(r => r[2])).size, 32);
  assert.equal(pool.filter(r => !r[6]).length, 50);
  const prior = pool.map(r => r[6]).filter(Boolean);
  assert.equal(new Set(prior).size, prior.length);
  const downloads = pool.filter(r => r[7] === "Homebrew Cask");
  assert.equal(downloads.length, 46);
  for (const [, , , , , , , , version, source, digest] of downloads) {
    assert.ok(version);
    assert.match(source, /^https:\/\/formulae\.brew\.sh\/cask\/[a-z0-9-]+$/);
    assert.match(digest, /^[a-f0-9]{64}$/);
  }
});

test("rank missingness is explicit and cannot be interpreted as zero installations", () => {
  assert.deepEqual(audience.map(r => r[0]), pool.map(r => r[0]));
  const available = audience.filter(r => r[2]);
  assert.equal(available.length, 75);
  assert.equal(new Set(available.map(r => r[1])).size, available.length);
  for (const [, token, rank, count, group] of audience) {
    if (group === "未匹配") {
      assert.equal(rank, "");
      assert.equal(count, "");
    } else {
      assert.ok(token && +rank > 0 && +count > 0);
      assert.equal(group, +rank <= 100 ? "前100" : +rank <= 500 ? "101–500" : +rank <= 1500 ? "501–1500" : "1500以后");
    }
  }
});
