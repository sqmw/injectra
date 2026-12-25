# Test-only paths. Match test-env.mjs without requiring a particular tool installation.
Set-StrictMode -Version Latest

function Get-InjectraWindowsPaths {
    if ($env:OS -ne 'Windows_NT') { throw 'Windows validation requires Windows' }
    $cache = $env:INJECTRA_CACHE_DIR
    if (!$cache) {
        $base = if ($env:XDG_CACHE_HOME) { $env:XDG_CACHE_HOME } else { Join-Path $HOME '.cache' }
        $cache = Join-Path $base 'injectra'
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
