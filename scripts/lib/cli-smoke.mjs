import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";

// Shared CLI invocation helper for Node smoke & acceptance scripts.
export function createCliRunner({
  binary,
  timeout = 12000,
  defaultEnv,
  invoke,
  strictMachine = true,
}) {
  const exec = invoke ?? ((args, env) => spawnSync(binary, args, {
    encoding: "utf8",
    timeout,
    ...(env ? { env } : {}),
  }));

  function resolveEnv(envArg) {
    if (envArg === undefined) return defaultEnv;
    return envArg;
  }

  function cli(args, expected = 0, envArg) {
    const result = exec(args, resolveEnv(envArg));
    if (result.error) throw result.error;
    assert.equal(
      result.status,
      expected,
      `CLI ${args.join(" ")} exited ${result.status} (expected ${expected}):\nstdout=${result.stdout}\nstderr=${result.stderr}`,
    );
    return expected === 0 ? JSON.parse(result.stdout) : result.stderr;
  }

  function cliMachine(args, expected = 0, envArg) {
    const result = exec(["--machine", ...args], resolveEnv(envArg));
    if (result.error) throw result.error;
    assert.equal(
      result.status,
      expected,
      `CLI --machine ${args.join(" ")} exited ${result.status} (expected ${expected}):\nstdout=${result.stdout}\nstderr=${result.stderr}`,
    );
    const lines = result.stdout.trimEnd().split(/\r?\n/);
    if (strictMachine) {
      assert.equal(result.stderr, "", `expected empty stderr in --machine mode, got: ${result.stderr}`);
      assert.equal(lines.length, 1, `expected single-line JSON in --machine mode, got ${lines.length} lines`);
      return JSON.parse(lines[0]);
    }
    return JSON.parse(lines.at(-1));
  }

  return { cli, cliMachine };
}
