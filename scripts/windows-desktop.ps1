Set-StrictMode -Version Latest
function Invoke-InjectraDesktopTest {
    param([hashtable]$Paths, [string]$Name, [string]$Executable, [string[]]$TestArguments)
    $nonce = [guid]::NewGuid().ToString('N')
    $run = Join-Path $Paths.Cache ('desktop-runs\' + $Name + '-' + $nonce)
    New-Item -ItemType Directory -Force -Path $run | Out-Null
    $taskName = 'Injectra-Validation-' + $nonce
    $environment = @{}
    foreach ($key in @('INJECTRA_CACHE_DIR','INJECTRA_FRIDA_PYTHON','CARGO_HOME','RUSTUP_HOME','CARGO_TARGET_DIR','CARGO_BUILD_JOBS','UV_PYTHON_INSTALL_DIR','UV_PROJECT_ENVIRONMENT','PYTHONIOENCODING','PATH')) {
        $value = [Environment]::GetEnvironmentVariable($key, 'Process')
        if ($null -ne $value) { $environment[$key] = $value }
    }
    $request = @{schema=1;nonce=$nonce;run=$run;source=$Paths.Root;executable=$Executable;arguments=@($TestArguments);environment=$environment}
    $requestPath = Join-Path $run 'request.json'
    [IO.File]::WriteAllText($requestPath, ($request | ConvertTo-Json -Depth 6), (New-Object Text.UTF8Encoding($false)))
    $worker = Join-Path $Paths.Root 'scripts\windows-worker.mjs'
    $quotedNode = "'" + $Paths.Node.Replace("'","''") + "'"
    $quotedWorker = "'" + $worker.Replace("'","''") + "'"
    $quotedRequest = "'" + $requestPath.Replace("'","''") + "'"
    $quotedBootstrap = "'" + (Join-Path $run 'bootstrap.log').Replace("'","''") + "'"
    $command = '$ErrorActionPreference="Stop"; try { [IO.File]::WriteAllText(' + $quotedBootstrap +
        ', "PowerShell bootstrap started" + [Environment]::NewLine); & ' + $quotedNode + ' ' +
        $quotedWorker + ' ' + $quotedRequest + ' *>> ' + $quotedBootstrap +
        '; exit $LASTEXITCODE } catch { $_ | Out-String | Add-Content -LiteralPath ' + $quotedBootstrap + '; exit 1 }'
    $encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($command))
    $powershell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
    $action = New-ScheduledTaskAction -Execute $powershell -Argument ('-NoProfile -NonInteractive -WindowStyle Hidden -EncodedCommand ' + $encoded) -WorkingDirectory $Paths.Root
    $principal = New-ScheduledTaskPrincipal -UserId ([Security.Principal.WindowsIdentity]::GetCurrent().Name) -LogonType Interactive -RunLevel Limited
    $settings = New-ScheduledTaskSettingsSet -ExecutionTimeLimit ([TimeSpan]::Zero) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -MultipleInstances IgnoreNew
    Register-ScheduledTask -TaskName $taskName -Action $action -Principal $principal -Settings $settings | Out-Null
    [IO.File]::WriteAllText((Join-Path $run 'task.json'), (@{task=$taskName;nonce=$nonce;run=$run} | ConvertTo-Json), (New-Object Text.UTF8Encoding($false)))
    Export-ScheduledTask -TaskName $taskName | Set-Content -LiteralPath (Join-Path $run 'task.xml') -Encoding UTF8
    $completed = $false
    try {
        Start-ScheduledTask -TaskName $taskName
        Write-Output "Desktop test started: $Name; evidence: $run"
        $started = Get-Date
        $deadline = $started.AddMinutes(20)
        $resultPath = Join-Path $run 'worker-result.json'
        while ((Get-Date) -lt $deadline) {
            if (Test-Path -LiteralPath $resultPath) {
                $result = $null
                try { $result = Get-Content -LiteralPath $resultPath -Raw -Encoding UTF8 | ConvertFrom-Json } catch {}
                if ($null -ne $result -and $result.state -eq 'completed') {
                    if ($result.nonce -ne $nonce -or $result.sessionId -eq 0) { throw 'Desktop receipt identity mismatch' }
                    $completed = $true
                    Get-Content -LiteralPath (Join-Path $run 'stdout.log') -Encoding UTF8
                    if ($result.code -ne 0) {
                        Get-Content -LiteralPath (Join-Path $run 'stderr.log') -Encoding UTF8
                        throw "Desktop test failed ($($result.code)); see $run"
                    }
                    return
                }
            }
            if ((Get-Date) -gt $started.AddSeconds(15)) {
                $task = Get-ScheduledTask -TaskName $taskName
                $info = Get-ScheduledTaskInfo -TaskName $taskName
                if ($task.State -ne 'Running' -and $info.LastRunTime -ge $started.AddSeconds(-5)) {
                    $info | Select-Object LastRunTime, LastTaskResult, NextRunTime, NumberOfMissedRuns |
                        ConvertTo-Json | Set-Content -LiteralPath (Join-Path $run 'scheduler-result.json') -Encoding UTF8
                    if (-not (Test-Path -LiteralPath $resultPath)) {
                        $completed = $true
                        throw "Desktop worker failed before its receipt; Task result $($info.LastTaskResult), evidence $run"
                    }
                    throw "Desktop worker exited without a completed receipt; do not replay. Inspect $run"
                }
            }
            Start-Sleep -Seconds 2
        }
        throw "Desktop test deadline; do not replay or force-unload callbacks. Inspect task $taskName and $run"
    } finally {
        if ($completed) { Unregister-ScheduledTask -TaskName $taskName -Confirm:$false }
    }
}
