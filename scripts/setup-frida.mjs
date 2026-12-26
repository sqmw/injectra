import { copyFile, mkdir } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { resolve } from "node:path";
import { cache, root } from "./test-env.mjs";

const fridaRoot = resolve(cache, "frida");
const venvDir = resolve(fridaRoot, "venv");
const helperDir = resolve(root, "crates/frida/helper");
await mkdir(fridaRoot, { recursive: true });

const uvArgs = [
  "sync",
  "--project",
  helperDir,
  "--python",
  "3.13",
  "--frozen",
  "--default-index",
  "https://pypi.org/simple",
];
const uvResult = spawnSync("uv", uvArgs, {
  stdio: "inherit",
  env: { ...process.env, UV_PROJECT_ENVIRONMENT: venvDir },
});
if (uvResult.error) {
  if (uvResult.error.code === "ENOENT") {
    console.error(
      "uv is required for locked Frida setup (Python 3.13 + frida==17.25.2). Install uv from https://docs.astral.sh/uv/ or prepare a Python 3.13 environment with frida==17.25.2 and set INJECTRA_FRIDA_PYTHON.",
    );
    process.exit(1);
  }
  throw uvResult.error;
}
if (uvResult.status !== 0) {
  process.exit(uvResult.status ?? 1);
}

// frida-objc-bridge is only loaded by the macOS WKWebView backend; Windows backends do not need npm.
if (process.platform === "darwin") {
  const npmDir = resolve(fridaRoot, "npm");
  await mkdir(npmDir, { recursive: true });
  for (const name of ["package.json", "package-lock.json"]) {
    await copyFile(resolve(helperDir, name), resolve(npmDir, name));
  }
  const npmResult = spawnSync(
    "npm",
    [
      "ci",
      "--ignore-scripts",
      "--no-audit",
      "--no-fund",
      "--registry=https://registry.npmjs.org",
    ],
    { stdio: "inherit", cwd: npmDir },
  );
  if (npmResult.error) throw npmResult.error;
  if (npmResult.status !== 0) process.exit(npmResult.status ?? 1);
}

const pythonPath =
  process.platform === "win32"
    ? resolve(venvDir, "Scripts", "python.exe")
    : resolve(venvDir, "bin", "python3");
console.log(`Optional Frida runtime ready (${pythonPath}); no target application was started.`);
