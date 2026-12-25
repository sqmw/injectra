# Same-user QA suites only. Use the session number from the intended interactive desktop.
param(
    [Parameter(Mandatory)][ValidateSet('gecko','recipe')][string]$Suite,
    [Parameter(Mandatory)][ValidateRange(1,2147483647)][int]$SessionId
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'windows-env.ps1')
$paths = Get-InjectraWindowsPaths
$nonce = [guid]::NewGuid().ToString('N')
$run = Join-Path $paths.Cache ('desktop-runs\' + $Suite + '-' + $nonce)
New-Item -ItemType Directory -Force -Path $run | Out-Null
$taskName = 'Injectra-Validation-' + $nonce
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$request = @{schema=1; nonce=$nonce; suite=$Suite; sessionId=$SessionId; sid=$identity.User.Value;
             cache=$paths.Cache; target=$paths.Target}
$requestPath = Join-Path $run 'request.json'
[IO.File]::WriteAllText($requestPath, ($request | ConvertTo-Json), (New-Object Text.UTF8Encoding($false)))
$worker = Join-Path $PSScriptRoot 'windows-worker.mjs'
$action = New-ScheduledTaskAction -Execute $paths.Node -Argument ('"' + $worker + '" "' + $requestPath + '"') -WorkingDirectory $paths.Root
$principal = New-ScheduledTaskPrincipal -UserId $identity.Name -LogonType Interactive -RunLevel Limited
$settings = New-ScheduledTaskSettingsSet -ExecutionTimeLimit ([TimeSpan]::Zero) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -MultipleInstances IgnoreNew
$registered = $false
$started = Get-Date
Write-Output "Desktop validation evidence: $run"
try {
    Register-ScheduledTask -TaskName $taskName -Action $action -Principal $principal -Settings $settings | Out-Null
    $registered = $true
    Export-ScheduledTask -TaskName $taskName | Set-Content -LiteralPath (Join-Path $run 'task.xml') -Encoding UTF8
    Start-ScheduledTask -TaskName $taskName
    $resultPath = Join-Path $run 'worker-result.json'
    $deadline = $started.AddMinutes(20)
    while ($true) {
        if ((Get-Date) -gt $deadline) { throw "Desktop test timeout. Inspect $run before retrying" }
        $task = Get-ScheduledTask -TaskName $taskName -TaskPath '\'
        $info = Get-ScheduledTaskInfo -TaskName $taskName
        if ($task.State -notin @('Running','Queued') -and $info.LastRunTime -ge $started.AddSeconds(-5)) {
            $info | Select-Object -Property @('LastRunTime', 'LastTaskResult', 'NumberOfMissedRuns') |
                ConvertTo-Json | Set-Content -LiteralPath (Join-Path $run 'scheduler-result.json') -Encoding UTF8
            if (!(Test-Path -LiteralPath $resultPath)) { throw "No worker receipt, task result $($info.LastTaskResult)" }
            $result = Get-Content -LiteralPath $resultPath -Raw -Encoding UTF8 | ConvertFrom-Json
            if ($result.schema -ne 1 -or $result.nonce -cne $nonce -or $result.suite -cne $Suite -or
                $result.sessionId -ne $SessionId -or $result.sid -ne $identity.User.Value) {
                throw 'Desktop receipt identity mismatch'
            }
            if ($result.state -ne 'completed') { throw 'Incomplete worker receipt. Do not replay automatically' }
            if ($null -eq $result.code -or $result.code -ne 0 -or $info.LastTaskResult -ne 0) {
                throw "Desktop verification failed. Inspect $run"
            }
            break
        }
        Start-Sleep -Seconds 1
    }
} finally {
    if ($registered) {
        $state = (Get-ScheduledTask -TaskName $taskName -TaskPath '\').State
        if ($state -notin @('Running','Queued')) {
            Unregister-ScheduledTask -TaskName $taskName -TaskPath '\' -Confirm:$false
        }
        $left = @(Get-ScheduledTask -TaskPath '\' | Where-Object { $_.TaskName -eq $taskName })
        @{nonce=$nonce; state=$state; removed=($left.Count -eq 0)} | ConvertTo-Json |
            Set-Content -LiteralPath (Join-Path $run 'task-cleanup.json') -Encoding UTF8
        if ($left.Count -gt 0) { throw "Unresolved validation task $taskName. Inspect $run" }
    }
}
Write-Output "Desktop validation passed: $run"
