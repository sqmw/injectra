import { mkdir, copyFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { resolve } from "node:path";
import { dependencies, root } from "./test-env.mjs";

async function install(source, destination) {
  await mkdir(destination, { recursive: true });
  for (const name of ["package.json", "package-lock.json"]) {
    await copyFile(resolve(root, source, name), resolve(destination, name));
  }
  // Keep the destination out of shell arguments, including on Windows.
  const args = ["ci", "--no-audit", "--no-fund"];
  const [cmd, ...argv] = process.platform === "win32"
    ? [process.env.ComSpec || "cmd.exe", "/d", "/c", "npm.cmd", ...args]
    : ["npm", ...args];
  const result = spawnSync(cmd, argv, { stdio: "inherit", cwd: destination });
  if (result.error) throw result.error;
  if (result.status !== 0) throw Error("npm ci failed for " + source);
}

const windowsTools = process.env.INJECTRA_WIN_TEST_TOOLS;
if (process.argv.includes("--with-windows")) {
  if (!windowsTools || resolve(windowsTools) !== resolve(dependencies, "../windows-test-tools")) {
    throw Error("Use the isolated windows-test-tools directory next to test-tools");
  }
}
await install("tests", dependencies);
if (process.argv.includes("--with-windows")) {
  await install("crates/preparation/tools", resolve(windowsTools));
}
