param(
    [ValidateSet('setup','check','build','verify')][string]$Action = 'check',
    [ValidateSet('all','chromium','webkit','gecko','hooks')][string]$Suite = 'all'
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'windows-env.ps1')
. (Join-Path $PSScriptRoot 'windows-desktop.ps1')
$paths = Get-InjectraWindowsPaths
Set-InjectraWindowsEnvironment $paths
Push-Location -LiteralPath $paths.Root
try {
    switch ($Action) {
        'setup' {
            Invoke-InjectraTool $paths.Node @('scripts/setup-tests.mjs')
            Invoke-InjectraTool $paths.Node @('scripts/setup-gadget-tests.mjs')
            Invoke-InjectraTool $paths.Uv @('sync','--project','crates/frida/helper','--python','3.13.12','--frozen','--default-index','https://pypi.org/simple')
        }
        'build' {
            Invoke-InjectraCargo $paths @('build','--workspace','--locked')
        }
        'check' {
            Invoke-InjectraTool $paths.Node @('scripts/check-docs.mjs')
            Invoke-InjectraTool $paths.Node @('scripts/check-architecture.mjs')
            Invoke-InjectraCargo $paths @('fmt','--all','--','--check')
            Invoke-InjectraCargo $paths @('clippy','--workspace','--all-targets','--locked','--','-D','warnings')
            Invoke-InjectraCargo $paths @('test','--workspace','--locked')
            Invoke-InjectraTool $paths.Node @('--test','tests/runtime.test.mjs','tests/webkit/host-contract.test.mjs','tests/gecko/parsed-html.test.mjs')
        }
        'verify' {
            # Suite dispatchers contain the complete required case list; missing cases must fail.
            $suites = if ($Suite -eq 'all') { @('chromium','webkit','gecko','hooks') } else { @($Suite) }
            foreach ($name in $suites) {
                $script = Join-Path $paths.Root ('scripts/windows-' + $name + '.mjs')
                if (-not (Test-Path -LiteralPath $script)) { throw "Windows suite not implemented: $name" }
                Invoke-InjectraDesktopTest $paths $name $paths.Node @($script)
            }
        }
    }
} finally { Pop-Location }
