param([ValidateSet('all','firefox','thunderbird')][string]$HostName = 'all')
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'windows-env.ps1')
$paths = Get-InjectraWindowsPaths
$names = if ($HostName -eq 'all') { @('firefox','thunderbird') } else { @($HostName) }
foreach ($name in $names) {
    $pinPath = Join-Path $paths.Root ('tests\gecko\' + $name + '-win32.json')
    $pin = Get-Content -LiteralPath $pinPath -Raw -Encoding UTF8 | ConvertFrom-Json
    $archives = Join-Path $paths.Cache 'archives'
    New-Item -ItemType Directory -Force -Path $archives | Out-Null
    $archive = Join-Path $archives $pin.archive_name
    if (-not (Test-Path -LiteralPath $archive)) {
        & curl.exe --fail --location --silent --show-error --http1.1 --tlsv1.2 --tls-max 1.2 --max-time 600 --output $archive $pin.url
        if ($LASTEXITCODE -ne 0) { throw 'Official Gecko host download failed; retain partial archive for diagnosis' }
    }
    if ((Get-FileHash -LiteralPath $archive -Algorithm SHA512).Hash.ToLower() -ne $pin.sha512) { throw 'Gecko archive SHA512 mismatch' }
    $signature = Get-AuthenticodeSignature -LiteralPath $archive
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'Mozilla Corporation') { throw 'Gecko installer signature invalid' }
    $directory = Join-Path $paths.Cache ('gecko-tests\' + $name + '\' + $pin.version)
    $distribution = Join-Path $directory 'distribution'
    if (-not (Test-Path -LiteralPath $distribution)) {
        New-Item -ItemType Directory -Force -Path $distribution | Out-Null
        & (Join-Path $env:SystemRoot 'System32\tar.exe') -xf $archive -C $distribution
        if ($LASTEXITCODE -ne 0) { throw 'Gecko archive extraction failed' }
    }
    $executable = Join-Path $distribution ('core\' + $name + '.exe')
    $signature = Get-AuthenticodeSignature -LiteralPath $executable
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'Mozilla Corporation') { throw 'Gecko executable signature invalid' }
    if ((Get-Item -LiteralPath $executable).VersionInfo.ProductVersion -ne $pin.version) { throw 'Gecko executable version mismatch' }
    $receipt = @{version=$pin.version;platform=$pin.platform;sha512=$pin.sha512;executable=$executable;
        executableSha512=(Get-FileHash -LiteralPath $executable -Algorithm SHA512).Hash.ToLower();signature='Valid';
        archive=$archive;source=$pin.url;method='Official signed archive extracted by Windows tar; installer not executed'}
    [IO.File]::WriteAllText((Join-Path $directory 'verified.json'), ($receipt | ConvertTo-Json), (New-Object Text.UTF8Encoding($false)))
    Write-Output ("Verified Gecko host: " + $name + ' ' + $pin.version + ' ' + $executable)
}
