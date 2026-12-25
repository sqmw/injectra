// Test-host ownership only. Keep process-table data on the Windows machine.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { win32 } from "node:path";

const samePath = (a, b) => typeof a === "string" && a.length > 0 &&
  win32.normalize(a).toLowerCase() === win32.normalize(b).toLowerCase();

// The launcher can hand off through multiple processes. A PID by itself is not evidence.
export function verifyChain(owner, pid, rows) {
  const byPid = new Map(rows.map(row => [row.pid, row]));
  const chain = [];
  const target = byPid.get(pid);
  assert.ok(Number.isInteger(pid) && pid > 0 && target && samePath(target.exe, owner.exe), "Wrong executable");
  assert.ok(Number.isInteger(owner.sessionId) && owner.sessionId > 0, "Missing interactive session");
  let current = target;
  while (current) {
    assert.ok(chain.length < 64 && !chain.includes(current.pid), "Invalid process lineage");
    assert.equal(current.session, owner.sessionId, "Unexpected desktop session");
    assert.ok(Number.isSafeInteger(current.started) && current.started > 0, "Unknown process age");
    chain.push(current.pid);
    if (current.pid === owner.pid) {
      assert.ok(samePath(current.exe, owner.exe), "Wrong launcher path");
      assert.ok(Number.isSafeInteger(owner.startedMs) && current.started === owner.startedMs, "Stale launcher");
      return { pid, rootPid: owner.pid, chain, sessionId: owner.sessionId, startedMs: target.started };
    }
    const parent = byPid.get(current.parent);
    assert.ok(parent && parent.started <= current.started, "Missing or reused launcher ancestor");
    current = parent;
  }
  throw Error("Unconfirmed test process");
}

function query(source, values) {
  assert.equal(process.platform, "win32");
  const script = "$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);" + source;
  return JSON.parse(execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", script], {
    windowsHide: true, encoding: "utf8", timeout: 15000, env: { ...process.env, ...values },
  }).replace(/^\uFEFF/, ""));
}

function ownershipSnapshot(pid) {
  assert.ok(Number.isInteger(pid) && pid > 0);
  return query(`
    $items = @{}
    Get-CimInstance Win32_Process | ForEach-Object { $items[[int]$_.ProcessId] = $_ }
    $id = [int]$env:INJECTRA_TEST_OWNER
    $chain = @()
    while ($items.ContainsKey($id) -and $chain.Count -lt 64) {
      $p = $items[$id]
      $chain += @{pid=$id; parent=$p.ParentProcessId; exe=$p.ExecutablePath; session=$p.SessionId;
        started=([DateTimeOffset]$p.CreationDate).ToUnixTimeMilliseconds()}
      $items.Remove($id)
      $id = [int]$p.ParentProcessId
    }
    ConvertTo-Json -Compress -InputObject $chain
  `, { INJECTRA_TEST_OWNER: String(pid) });
}

export function verifyDesktopProcess(owner, pid) {
  return verifyChain(owner, pid, ownershipSnapshot(pid));
}

export function verifySpawnedGecko(child, pid, exe) {
  const rows = ownershipSnapshot(pid);
  const root = rows.find(p => p.pid === child.pid);
  assert.ok(root && child.exitCode === null && child.signalCode === null, "Launcher already exited");
  return verifyChain({ pid: child.pid, exe, startedMs: root.started, sessionId: root.session }, pid, rows);
}

// A path match is a reason to pause the isolated suite, never permission to kill.
export function remainingGeckoProcesses(executable) {
  return query(`
    $exe = $env:INJECTRA_TEST_EXE
    $remaining = @(Get-CimInstance Win32_Process | Where-Object {
      $_.Name -eq [IO.Path]::GetFileName($exe) -and (!$_.ExecutablePath -or $_.ExecutablePath -eq $exe)
    } | ForEach-Object { $_.ProcessId })
    ConvertTo-Json -Compress -InputObject $remaining
  `, { INJECTRA_TEST_EXE: executable });
}

export function closeOwnedWindow(identity, executable) {
  assert.ok(identity && identity.pid > 0, "No verified window owner");
  return query(`
    $p = Get-Process -Id ([int]$env:INJECTRA_TEST_OWNER) -ErrorAction SilentlyContinue
    if (!$p) { 'true'; return }
    if ($p.Path -ne $env:INJECTRA_TEST_EXE -or $p.SessionId -ne [int]$env:INJECTRA_TEST_SESSION -or
        ([DateTimeOffset]$p.StartTime).ToUnixTimeMilliseconds() -ne [long]$env:INJECTRA_TEST_START) {
      throw 'Window owner changed'
    }
    $p.CloseMainWindow() | ConvertTo-Json
  `, { INJECTRA_TEST_OWNER: String(identity.pid), INJECTRA_TEST_EXE: executable,
    INJECTRA_TEST_SESSION: String(identity.sessionId), INJECTRA_TEST_START: String(identity.startedMs) });
}
