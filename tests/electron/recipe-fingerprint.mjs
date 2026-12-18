// The only application modified here is the per-run copy. The fixture
// has already exited and will not be relaunched from this copy.
import assert from "node:assert/strict";
import { mkdir, readFile, readdir, stat, utimes, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

export async function checkFingerprint({ run, copy, recipe, host, cli, cliMachine }) {
  const verify = (path, ...options) => cli(["recipe", "verify", "--host", path, ...options]);
  const original = recipe.exe_digest;
  assert.ok(original.companions);
  const legacy = structuredClone(recipe);
  delete legacy.exe_digest.companions;
  const legacyFile = resolve(run, "legacy.json");
  const text = JSON.stringify(legacy);
  await writeFile(legacyFile, text, { flag: "wx" });
  const readOnly = verify(legacyFile);
  assert.equal(readOnly.status, "renewed");
  assert.equal(readOnly.scanned_full_host, true);
  assert.equal(await readFile(legacyFile, "utf8"), text);
  assert.equal(verify(legacyFile, "--write-renewed").wrote_renewed, true);
  const backups = (await readdir(run)).filter(name => /^legacy\.json\.legacy-\d+\.bak$/.test(name));
  assert.equal(backups.length, 1);
  assert.equal(await readFile(resolve(run, backups[0]), "utf8"), text);
  assert.equal(verify(legacyFile).status, "fast-hit");
  const results = { legacy: "renewed", backup: backups[0], repeated: "fast-hit" };

  if (process.platform === "darwin") {
    const framework = resolve(copy, "Contents/Frameworks/Electron Framework.framework/Electron Framework");
    const info = await stat(framework);
    await utimes(framework, info.atime, new Date(info.mtimeMs + 5000));
    const renewed = verify(host);
    assert.equal(renewed.status, "renewed");
    assert.equal(renewed.exe_digest.sha256, original.sha256);
    results.framework = renewed.status;
  }
  const resources = resolve(copy, process.platform === "darwin" ? "Contents/Resources" : "resources");
  const app = resolve(resources, "app");
  await mkdir(app);
  const manifest = resolve(app, "package.json");
  await writeFile(resolve(app, "main.js"), "// fixture");
  await writeFile(resolve(app, "main.jsc"), Buffer.from([0, 1]));
  const before = '{"main":"main.js" }';
  const after = '{"main":"main.jsc"}';
  assert.equal(before.length, after.length);
  await writeFile(manifest, before);
  const fixed = new Date("2023-11-14T22:13:20Z");
  await utimes(manifest, fixed, fixed);
  const updatedHost = resolve(run, "directory.json");
  const updated = cli(["recipe","compile","--app",recipe.app_path,"--route","cdp","--output",updatedHost]);
  assert.equal(updated.recipe.exe_digest.sha256, original.sha256);
  assert.equal(verify(updatedHost).status, "fast-hit");
  await writeFile(manifest, after);
  await utimes(manifest, fixed, fixed);
  const { error } = cliMachine(["recipe","verify","--host",updatedHost], 3);
  assert.equal(error.kind, "RecipeStale");
  assert.equal(error.certainty, "NotExecuted");
  assert.match(error.message, /package_entry_kind/);
  results.sameTimestampManifest = error.kind;
  return results;
}
