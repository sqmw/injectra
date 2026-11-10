import { createRequire } from "node:module";
import { homedir } from "node:os";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const root = fileURLToPath(new URL("../", import.meta.url));
const defaultCache = process.platform === "win32"
  ? resolve(process.env.LOCALAPPDATA ?? resolve(homedir(), "AppData/Local"), "injectra")
  : resolve(process.env.XDG_CACHE_HOME ?? resolve(homedir(), ".cache"), "injectra");
export const cache = process.env.INJECTRA_CACHE_DIR ?? defaultCache;
export const dependencies = resolve(cache, "test-tools");
export const requireTool = createRequire(resolve(dependencies, "package.json"));
export const binary = resolve(process.env.CARGO_TARGET_DIR ?? resolve(cache, "cargo-target"), "debug", process.platform === "win32" ? "injectra.exe" : "injectra");

// Invoke npm through Node on Windows; do not depend on cmd.exe shell quoting.
export const npmInvocation = process.platform === "win32"
  ? { command: process.execPath, args: [resolve(dirname(process.execPath), "node_modules/npm/bin/npm-cli.js")] }
  : { command: "npm", args: [] };
