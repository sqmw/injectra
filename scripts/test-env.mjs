import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

function nonEmpty(value) {
  return value && value.trim().length > 0 ? value : undefined;
}

function resolveCache() {
  const explicit = nonEmpty(process.env.INJECTRA_CACHE_DIR);
  if (explicit) return resolve(explicit);
  const xdg = nonEmpty(process.env.XDG_CACHE_HOME);
  if (xdg) return resolve(xdg, "injectra");
  if (process.platform === "win32") {
    const localAppData = nonEmpty(process.env.LOCALAPPDATA);
    if (localAppData) return resolve(localAppData, "injectra");
    const userProfile = nonEmpty(process.env.USERPROFILE);
    if (userProfile) return resolve(userProfile, ".cache", "injectra");
  }
  return resolve(homedir(), ".cache", "injectra");
}

export const root = fileURLToPath(new URL("../", import.meta.url));
export const cache = resolveCache();
export const dependencies = resolve(cache, "test-tools");
export const requireTool = createRequire(resolve(dependencies, "package.json"));
export const binary = resolve(process.env.CARGO_TARGET_DIR ?? resolve(cache, "cargo-target"), "debug", process.platform === "win32" ? "injectra.exe" : "injectra");
