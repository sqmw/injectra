import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

export const VALIDATION_DOCS_ROOT = new URL("../../docs/validation/", import.meta.url);
export const SHA256_RE = /^[0-9a-f]{64}$/;

export function readValidationText(relPath) {
  return readFileSync(new URL(relPath, VALIDATION_DOCS_ROOT), "utf8");
}

export function loadValidationJson(relPath) {
  return JSON.parse(readValidationText(relPath));
}

export function readValidationCsv(relPath, { checkColumns = false, unescapeQuotes = false } = {}) {
  const text = readValidationText(relPath).trim();
  if (!text) return [];
  const [header, ...rows] = text.split(/\r?\n/).map(line => {
    const fields = line.slice(1, -1).split('","');
    return unescapeQuotes ? fields.map(v => v.replaceAll('""', '"')) : fields;
  });
  if (checkColumns) {
    for (const row of rows) assert.equal(row.length, header.length, row[0]);
  }
  return rows;
}

export function loadReportSnapshot(batch) {
  const html = readValidationText(`${batch}/report.html`);
  const match = html.match(/id="snapshot">(.*?)<\/script>/s);
  assert.ok(match, `missing snapshot script in ${batch}/report.html`);
  return JSON.parse(match[1]);
}
