// Exercise the actual validation client against a fake page and a CLI call counter.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { root } from "../../scripts/test-env.mjs";

async function fixture() {
  const child = (await import("node:child_process")).default;
  const { syncBuiltinESMExports } = await import("node:module");
  const mode = process.env.CASE;
  const url = "file:///qa/fixture.html";
  const page = { type: "page", id: "A", url, webSocketDebuggerUrl: "ws://127.0.0.1:19999/devtools/page/A" };
  let calls = 0, frames = 0;
  process.argv = ["node", "--target", "A", "--port", "19999", "--expect-url", url, "--no-screenshot"];
  globalThis.fetch = async () => ({
    json: async () => mode === "duplicate" && frames > 0 ? [page, {...page, id: "B"}] : [page],
  });
  globalThis.WebSocket = class extends EventTarget {
    constructor() { super(); queueMicrotask(() => this.dispatchEvent(new Event("open"))); }
    send(payload) {
      const { id, method, params } = JSON.parse(payload);
      const response = method === "Page.getFrameTree"
        ? { frameTree: { frame: { id: "A", loaderId: mode === "reload" ? String(++frames) : String(frames = 1) } } }
        : { result: { value: params.expression === "location.href" ? url : { nodes: 0 } } };
      this.dispatchEvent(new MessageEvent("message", { data: JSON.stringify({ id, result: response }) }));
    }
    close() {}
  };
  child.spawnSync = () => { calls++; throw Error("Unexpected CLI call"); };
  syncBuiltinESMExports();
  try {
    await import("./scripts/verify-live.mjs");
    throw Error("Unexpected success");
  } catch (error) {
    console.log(JSON.stringify({ error: error.message, calls }));
  }
}

for (const mode of ["duplicate", "reload"]) {
  test("no CLI write, including cleanup, after preflight " + mode, () => {
    const dir = mkdtempSync(join(tmpdir(), "injectra-selection-"));
    try {
      const result = spawnSync(process.execPath, ["--input-type=module", "-e", "(" + fixture + ")()"], {
        cwd: root, encoding: "utf8", timeout: 10000,
        env: { ...process.env, INJECTRA_CACHE_DIR: dir, CASE: mode },
      });
      assert.equal(result.status, 0, result.stderr);
      const output = JSON.parse(result.stdout.trim().split("\n").at(-1));
      assert.equal(output.calls, 0);
      assert.match(output.error, mode === "duplicate" ? /ambiguous/ : /Document changed/);
    } finally {
      rmSync(dir, {recursive: true, force: true});
    }
  });
}
