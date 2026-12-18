// The fixture reports its own PID and polls its own stop file. No PID is
// ever used to terminate a process, even on an assertion failure.
import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

function alive(pid) {
  try { process.kill(pid, 0); return true; }
  catch (err) { if (err.code === "ESRCH") return false; throw err; }
}

export function control(run, label, baseEnv) {
  const marker = resolve(run, label);
  const env = { ...baseEnv, INJECTRA_FIXTURE_CONTROL: marker,
    INJECTRA_FIXTURE_PROFILE: resolve(run, label + "-profile") };
  const pid = async () => {
    const value = Number(await readFile(marker + ".pid", "utf8"));
    assert.ok(Number.isSafeInteger(value) && value > 0);
    return value;
  };
  let finished = false;
  async function finish() {
    if (finished) return;
    await writeFile(marker + ".stop", "");
    const child = await pid().catch(err => { if (err.code !== "ENOENT") throw err; });
    if (!child) return;
    for (let i = 0; i < 100 && alive(child); i++) await delay(100);
    assert.equal(alive(child), false, "fixture did not exit: " + child);
    finished = true;
  }
  return { env, pid, finish };
}

export async function checkFailures({run, baseEnv, recipe, bindingMain, cliMachine}) {
  const absent = resolve(run, "absent.json");
  await writeFile(absent, JSON.stringify({
    schema_version: 1, binding_id: "missing", bundle_manifest: "main-bundle.json",
    selector: {title_exact:"missing-fixture-page"}, wait_ms: 2000, deliver: {mode:"apply"},
  }));
  const cases = [
    ["new-sandbox", "isolated-sandbox", false, 3, "exited"],
    ["new-user", "user-profile", false, 3, "retained"],
    ["partial", "isolated-sandbox", true, 4, "retained"],
  ];
  const results = [];
  for (const [label, mode, partial, code, disposition] of cases) {
    const own = control(run, label, baseEnv);
    const host = resolve(run, label + ".json");
    const config = structuredClone(recipe);
    config.acquire.data_policy = {mode};
    await writeFile(host, JSON.stringify(config));
    try {
      const args = ["recipe", "run", "--host", host];
      if (partial) args.push("--binding", bindingMain);
      const {error} = cliMachine([...args,"--binding",absent],code,own.env);
      assert.equal(error.kind,"TargetNotFound");
      assert.equal(error.certainty,partial ? "Executed" : "NotExecuted");
      const pid = await own.pid();
      assert.ok(error.message.includes("process=" + disposition + " pid=" + pid + " "),error.message);
      assert.ok(error.message.includes(partial ? "completed_bindings=1/2" : "completed_bindings=0/1"));
      const live = alive(pid);
      assert.equal(live,disposition==="retained");
      results.push({label,pid,code,liveAfterCommand:live,error});
    } finally {
      await own.finish();
    }
  }
  await writeFile(resolve(run,"failure-results.json"),JSON.stringify(results,null,2));
  return results;
}
