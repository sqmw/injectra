param([ValidateSet('all','firefox','thunderbird')][string]$HostName = 'all')
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'windows-env.ps1')
$paths = Get-InjectraWindowsPaths
if ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64') { throw 'Expected a Windows x64 validation host' }
$names = if ($HostName -eq 'all') { @('firefox','thunderbird') } else { @($HostName) }
foreach ($name in $names) {
    $pinPath = Join-Path $paths.Root ('tests\gecko\' + $name + '-win32.json')
    $pin = Get-Content -LiteralPath $pinPath -Raw -Encoding UTF8 | ConvertFrom-Json
    if ($pin.platform -ne 'win32-x64') { throw 'Gecko platform mismatch' }
    $archives = Join-Path $paths.Cache 'archives'
    New-Item -ItemType Directory -Force -Path $archives | Out-Null
    $archive = Join-Path $archives $pin.archive_name
    if (-not (Test-Path -LiteralPath $archive)) {
        & curl.exe --fail --location --silent --show-error --proto '=https' --proto-redir '=https' --max-time 600 --output $archive $pin.url
        if ($LASTEXITCODE -ne 0) { throw 'Official Gecko host download failed; retain partial archive for diagnosis' }
    }
    if ((Get-FileHash -LiteralPath $archive -Algorithm SHA512).Hash.ToLower() -ne $pin.sha512) { throw 'Gecko archive SHA512 mismatch' }
    $signature = Get-AuthenticodeSignature -LiteralPath $archive
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'Mozilla Corporation') { throw 'Gecko installer signature invalid' }
    $directory = Join-Path $paths.Cache ('gecko-tests\' + $name + '\' + $pin.version + '\' + $pin.platform)
    $distribution = Join-Path $directory 'distribution'
    $receiptPath = Join-Path $directory 'verified.json'
    $cached = Test-Path -LiteralPath $distribution
    if ($cached) {
        $old = Get-Content -LiteralPath $receiptPath -Raw -Encoding UTF8 | ConvertFrom-Json
        if ($old.sha512 -ne $pin.sha512 -or $old.version -ne $pin.version -or $old.platform -ne $pin.platform) {
            throw 'Cached Gecko distribution does not match its pin'
        }
    } else {
        New-Item -ItemType Directory -Force -Path $distribution | Out-Null
        & (Join-Path $env:SystemRoot 'System32\tar.exe') -xf $archive -C $distribution
        if ($LASTEXITCODE -ne 0) { throw 'Gecko archive extraction failed' }
    }
    $executable = Join-Path $distribution ('core\' + $name + '.exe')
    $digest = (Get-FileHash -LiteralPath $executable -Algorithm SHA512).Hash.ToLower()
    if ($cached -and ($old.executableSha512 -ne $digest -or $old.executable -ne $executable)) {
        throw 'Cached Gecko executable changed'
    }
    $signature = Get-AuthenticodeSignature -LiteralPath $executable
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'Mozilla Corporation') { throw 'Gecko executable signature invalid' }
    if ((Get-Item -LiteralPath $executable).VersionInfo.ProductVersion -ne $pin.version) { throw 'Gecko executable version mismatch' }
    $receipt = @{version=$pin.version;platform=$pin.platform;sha512=$pin.sha512;executable=$executable;
        executableSha512=$digest; signature='Valid';
        archive=$archive;source=$pin.url;method='Official signed archive extracted by Windows tar; installer not executed'}
    [IO.File]::WriteAllText($receiptPath, ($receipt | ConvertTo-Json), (New-Object Text.UTF8Encoding($false)))
    Write-Output ("Verified Gecko host: " + $name + ' ' + $pin.version + ' ' + $executable)
}
