"""Confirm only resources created by the current Windows validation run."""
from windows_remote import quoted


# The desktop owns the original Process handle. A close request alone is not an exit.
WAIT_FOR_STOP = r"""
$tree = @{}
$tree[[int]$p.Id] = $stamp
$tracked = $false
$scanFailed = $false
for ($i = 0; $i -lt 180 -and !$p.HasExited; $i++) {
    try {
        $rows = @(Get-CimInstance Win32_Process -Filter "SessionId = $sessionId" -ErrorAction Stop)
        do {
            $size = $tree.Count
            foreach ($row in $rows) {
                $parent = [int]$row.ParentProcessId
                $child = [int]$row.ProcessId
                if (!$tree.ContainsKey($parent) -or $tree.ContainsKey($child)) { continue }
                $born = $row.CreationDate.ToUniversalTime().Ticks
                if ($born -ge $tree[$parent]) { $tree[$child] = $born }
            }
        } while ($tree.Count -gt $size)
        $tracked = $true
    } catch { $scanFailed = $true }
    if (Test-Path -LiteralPath ($dir+'\stop')) { break }
    Start-Sleep -Seconds 1
}
$already = $p.HasExited
$requested = $false
if (!$already) { $requested = $p.CloseMainWindow() }
$exited = $p.WaitForExit(8000)
$receipt = @{
    pid=$p.Id; started=$stamp; sessionId=$sessionId; runId=$runId
    tracked=($tracked -and !$scanFailed); observed=@($tree.Keys)
    closed_requested=$requested; exited_before_cleanup=$already; exited=$exited
    exit_code=$(if ($exited) { $p.ExitCode })
    exit_ticks=$(if ($exited) { $p.ExitTime.ToUniversalTime().Ticks })
}
[IO.File]::WriteAllText(($dir+'\cleanup.json'), ($receipt|ConvertTo-Json -Depth 3 -Compress))
"""


def confirm_cleanup(remote, root, task, port, marker):
    # Also reconcile a registration whose launch receipt never reached the caller.
    request = (
        f"$dir={quoted(root)};$name={quoted(task)};$marker={quoted(marker)};"
        f"$port={int(port)};"
    )
    return remote(request + r"""
$path = $dir+'\cleanup.json'
$entry = Get-ScheduledTask -TaskName $name -TaskPath '\' -ErrorAction SilentlyContinue
if ($entry -and (Test-Path -LiteralPath $dir)) {
    [IO.File]::WriteAllText(($dir+'\stop'), 'stop')
    for ($i=0; $i -lt 60; $i++) {
        $entry = Get-ScheduledTask -TaskName $name -TaskPath '\' -ErrorAction Stop
        if ($entry.State -notin @('Running','Queued')) { break }
        Start-Sleep -Milliseconds 250
    }
    if ($entry.State -notin @('Running','Queued')) {
        Unregister-ScheduledTask -TaskName $name -TaskPath '\' -Confirm:$false
    }
}
$receipt = @{}
if (Test-Path -LiteralPath $path) {
    $data = [IO.File]::ReadAllText($path) | ConvertFrom-Json
    foreach ($k in $data.PSObject.Properties) { $receipt[$k.Name] = $k.Value }
}
$receipt.task_removed = @(Get-ScheduledTask -TaskPath '\' -ErrorAction Stop |
    Where-Object { $_.TaskName -eq $name }).Count -eq 0
$receipt.listener_closed = @(Get-NetTCPConnection -ErrorAction Stop |
    Where-Object { $_.State -eq 'Listen' -and $_.LocalPort -eq $port }).Count -eq 0
if ($receipt.exited -and $receipt.tracked -and $receipt.runId -eq $marker) {
    $remaining = @(Get-CimInstance Win32_Process -ErrorAction Stop |
        Where-Object { $_.SessionId -eq $receipt.sessionId -and
            ($_.ProcessId -in $receipt.observed -or $_.ParentProcessId -in $receipt.observed -or
             $_.CommandLine -like ('*'+$marker+'*')) })
    $receipt.no_remaining = $remaining.Count -eq 0
}
$receipt.Remove('observed')
$receipt | ConvertTo-Json -Compress
""")


def finish_resources(report, tunnel, remote):
    report['tunnel_closed'] = tunnel is None
    if tunnel is not None:
        try:
            tunnel.terminate()
            tunnel.wait(timeout=5)
            report['tunnel_closed'] = True
        except Exception as error:
            report['cleanup_error'] = str(error)
    if report.get('task_requested'):
        try:
            report['cleanup'] = confirm_cleanup(
                remote, report['remote_root'], report['task'], report['port'], report['run_id'])
        except Exception as error:
            report['cleanup_error'] = ' / '.join(filter(None, [report.get('cleanup_error'), str(error)]))
