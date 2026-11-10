Set-StrictMode -Version Latest

function Get-InjectraWindowsPaths {
    $cacheRoot = if ($env:INJECTRA_CACHE_DIR) { $env:INJECTRA_CACHE_DIR } else { Join-Path $env:LOCALAPPDATA 'injectra' }
    $cacheRoot = [IO.Path]::GetFullPath($cacheRoot)
    $sourceRoot = Split-Path -Parent $PSScriptRoot
    return @{
        Root = $sourceRoot
        Cache = $cacheRoot
        Node = Join-Path $cacheRoot 'tools\node\node-v24.6.0-win-x64\node.exe'
        Cargo = Join-Path $cacheRoot 'tools\cargo\bin\cargo.exe'
        Uv = Join-Path $cacheRoot 'tools\uv\0.10.0\uv.exe'
        Python = Join-Path $cacheRoot 'frida\venv\Scripts\python.exe'
        Binary = Join-Path $cacheRoot 'cargo-target\debug\injectra.exe'
    }
}

function Set-InjectraWindowsEnvironment {
    param([hashtable]$Paths)
    $env:INJECTRA_CACHE_DIR = $Paths.Cache
    $env:CARGO_HOME = Join-Path $Paths.Cache 'tools\cargo'
    $env:RUSTUP_HOME = Join-Path $Paths.Cache 'tools\rustup'
    $env:CARGO_TARGET_DIR = Join-Path $Paths.Cache 'cargo-target'
    $env:CARGO_BUILD_JOBS = '2'
    $env:UV_PYTHON_INSTALL_DIR = Join-Path $Paths.Cache 'tools\python'
    $env:UV_PROJECT_ENVIRONMENT = Join-Path $Paths.Cache 'frida\venv'
    $env:INJECTRA_FRIDA_PYTHON = $Paths.Python
    $env:npm_config_cache = Join-Path $Paths.Cache 'npm-cache'
    $env:PYTHONIOENCODING = 'utf-8'
    $env:PATH = (Split-Path $Paths.Node) + ';' + (Split-Path $Paths.Cargo) + ';' + (Split-Path $Paths.Uv) + ';' + $env:PATH
    [Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)
}

function Invoke-InjectraTool {
    param([string]$Executable, [string[]]$ToolArguments)
    if (-not (Test-Path -LiteralPath $Executable -PathType Leaf)) { throw "Required tool missing: $Executable" }
    & $Executable @ToolArguments
    if ($LASTEXITCODE -ne 0) { throw "Tool failed ($LASTEXITCODE): $Executable" }
}

function Invoke-InjectraCargo {
    param([hashtable]$Paths, [string[]]$CargoArguments)
    $vswhere = Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path -LiteralPath $vswhere)) { throw 'Approved MSVC Build Tools installation is required' }
    $installation = ([string](& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath)).Trim()
    if (-not $installation) { throw 'Complete MSVC x64 toolchain not found' }
    $devcmd = Join-Path $installation 'Common7\Tools\VsDevCmd.bat'
    $commands = Join-Path $Paths.Cache 'commands'
    New-Item -ItemType Directory -Force -Path $commands | Out-Null
    $batch = Join-Path $commands (([guid]::NewGuid().ToString('N')) + '.cmd')
    $quoted = @($CargoArguments | ForEach-Object {
        if ($_ -match '["\r\n%]') { throw 'Unexpected character in fixed Cargo arguments' }
        '"' + $_ + '"'
    }) -join ' '
    $lines = @('@echo off', ('call "' + $devcmd + '" -arch=x64 -host_arch=x64 >nul'),
        'if errorlevel 1 exit /b %ERRORLEVEL%', ('"' + $Paths.Cargo + '" ' + $quoted), 'exit /b %ERRORLEVEL%')
    [IO.File]::WriteAllLines($batch, $lines, (New-Object Text.UTF8Encoding($false)))
    Push-Location -LiteralPath $Paths.Root
    try {
        & $env:ComSpec /d /c $batch
        if ($LASTEXITCODE -ne 0) { throw "Cargo command failed ($LASTEXITCODE); command record: $batch" }
    } finally { Pop-Location }
}
