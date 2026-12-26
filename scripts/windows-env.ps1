# Test-only paths. Match test-env.mjs without requiring a particular tool installation.
Set-StrictMode -Version Latest

function Get-InjectraWindowsPaths {
    if ($env:OS -ne 'Windows_NT') { throw 'Windows validation requires Windows' }
    $cache = $env:INJECTRA_CACHE_DIR
    if (!$cache) {
        if ($env:XDG_CACHE_HOME) {
            $cache = Join-Path $env:XDG_CACHE_HOME 'injectra'
        } elseif ($env:LOCALAPPDATA) {
            $cache = Join-Path $env:LOCALAPPDATA 'injectra'
        } elseif ($env:USERPROFILE) {
            $cache = Join-Path (Join-Path $env:USERPROFILE '.cache') 'injectra'
        } else {
            $cache = Join-Path (Join-Path $HOME '.cache') 'injectra'
        }
    }
    $cache = [IO.Path]::GetFullPath($cache)
    $target = if ($env:CARGO_TARGET_DIR) { [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR) } else { Join-Path $cache 'cargo-target' }
    return @{
        Root = Split-Path -Parent $PSScriptRoot
        Node = (Get-Command node.exe -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
        Cache = $cache
        Target = $target
    }
}
