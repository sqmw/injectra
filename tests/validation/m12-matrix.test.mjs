import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const root = resolve(fileURLToPath(new URL("../..", import.meta.url)));
const dir = resolve(root, "docs/validation/m12-commercial-matrix");

function parseCsvRows(text) {
  const lines = text.replace(/\r\n/g, "\n").split("\n").filter(Boolean);
  assert.ok(lines.length > 1, "results.csv must contain header and data rows");
  const parseLine = (line) => {
    const out = [];
    let cur = "";
    let quoted = false;
    for (let i = 0; i < line.length; i++) {
      const ch = line[i];
      if (quoted) {
        if (ch === '"' && line[i + 1] === '"') {
          cur += '"';
          i++;
        } else if (ch === '"') {
          quoted = false;
        } else {
          cur += ch;
        }
      } else if (ch === '"') {
        quoted = true;
      } else if (ch === ",") {
        out.push(cur);
        cur = "";
      } else {
        cur += ch;
      }
    }
    out.push(cur);
    return out;
  };
  const header = parseLine(lines[0]);
  return lines.slice(1).map((line) => {
    const cols = parseLine(line);
    assert.equal(cols.length, header.length, `column mismatch on line: ${line}`);
    return Object.fromEntries(header.map((k, i) => [k, cols[i]]));
  });
}

function collectSha256Fields(obj, path = "") {
  const hits = [];
  if (Array.isArray(obj)) {
    obj.forEach((v, i) => hits.push(...collectSha256Fields(v, `${path}[${i}]`)));
  } else if (obj && typeof obj === "object") {
    for (const [k, v] of Object.entries(obj)) {
      const next = path ? `${path}.${k}` : k;
      if (k.endsWith("_sha256")) {
        hits.push([next, v]);
      } else if (k !== "errata") {
        hits.push(...collectSha256Fields(v, next));
      }
    }
  }
  return hits;
}

const BACKEND_TRACK_MATCHERS = {
  cdp: (r) => r.track.includes("CDP"),
  "gecko-bidi": (r) => r.track.includes("GECKO-BIDI"),
  webview2: (r) => r.track.includes("WEBVIEW2"),
  webkit: (r) => r.track.includes("WEBKIT"),
  bootstrap: (r) => r.track.includes("PRE") || r.track.includes("BOOTSTRAP"),
  "electron-gadget": (r) => r.track.includes("GADGET"),
};

test("M-012 matrix.json hashes, row counts, and covered backends match results.csv", () => {
  const matrix = JSON.parse(readFileSync(resolve(dir, "matrix.json"), "utf8"));
  const rows = parseCsvRows(readFileSync(resolve(dir, "results.csv"), "utf8"));

  // 1. Every *_sha256 outside errata must be an exact 64-char lowercase hex SHA-256.
  const hashes = collectSha256Fields(matrix);
  assert.ok(hashes.length >= 5, "expected at least 5 SHA-256 fields in matrix.json");
  for (const [field, value] of hashes) {
    assert.match(String(value), /^[0-9a-f]{64}$/, `invalid SHA-256 at ${field}: ${value}`);
  }

  // 2. Wave A and Wave B CSV row counts must match matrix.json exactly.
  const waveA = rows.filter((r) => r.wave === "wave_a");
  const waveB = rows.filter((r) => r.wave === "wave_b");
  assert.equal(waveA.length + waveB.length, rows.length);
  assert.equal(waveA.length, matrix.wave_a.csv_rows.total);
  assert.equal(waveA.filter((r) => r.os === "macos-arm64").length, matrix.wave_a.csv_rows.macos);
  assert.equal(waveA.filter((r) => r.os === "windows-x64").length, matrix.wave_a.csv_rows.windows);
  assert.equal(
    waveB.filter((r) => r.os === "macos-arm64").length,
    matrix.wave_b.paired_retest_slots.macos,
  );
  assert.equal(
    waveB.filter((r) => r.os === "windows-x64").length,
    matrix.wave_b.paired_retest_slots.windows,
  );

  // 3. Every backend listed in backends_covered must have >=1 live row in results.csv,
  // and backends_not_tested_in_m12 must have 0 live rows and stay disjoint.
  for (const backend of matrix.wave_a.backends_covered) {
    const matcher = BACKEND_TRACK_MATCHERS[backend];
    assert.ok(matcher, `unknown backend in matrix.json: ${backend}`);
    assert.ok(
      rows.some(matcher),
      `backend "${backend}" claimed in matrix.json has 0 rows in results.csv`,
    );
  }
  for (const omitted of matrix.wave_a.backends_not_tested_in_m12) {
    assert.ok(!matrix.wave_a.backends_covered.includes(omitted));
    const matcher = BACKEND_TRACK_MATCHERS[omitted];
    assert.ok(matcher, `unknown omitted backend: ${omitted}`);
    assert.equal(rows.some(matcher), false, `omitted backend "${omitted}" unexpectedly present`);
  }
});
