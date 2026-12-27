$ErrorActionPreference = 'Stop'
$workspaceRoot = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$dist = Join-Path $workspaceRoot 'dist'
$manifest = Get-Content -LiteralPath (Join-Path $dist 'build-info.json') -Raw | ConvertFrom-Json
# Verify both distributables, including the ZIP's actual executable and DLLs.
foreach ($line in Get-Content -LiteralPath (Join-Path $dist 'checksums.sha256')) {
    $expected, $name = $line -split '\s+', 2
    $file = Join-Path $dist $name.Trim()
    if ((Get-FileHash -LiteralPath $file).Hash.ToLowerInvariant() -ne $expected) { throw "Package checksum mismatch: $name" }
}
foreach ($name in 'AlamTalk-Setup-x64.exe', 'AlamTalk-Portable-x64.zip') {
    if ((Get-Item -LiteralPath (Join-Path $dist $name)).Length -eq 0) { throw "Empty package: $name" }
}
$portable = Join-Path $env:RUNNER_TEMP 'AlamTalk-portable-test'
if (Test-Path -LiteralPath $portable) { throw 'Portable smoke destination must be fresh' }
Expand-Archive -LiteralPath (Join-Path $dist 'AlamTalk-Portable-x64.zip') -DestinationPath $portable
$portableExe = Join-Path $portable 'AlamTalk.exe'
if ((Get-FileHash -LiteralPath $portableExe).Hash.ToLowerInvariant() -ne $manifest.executable_sha256) { throw 'Portable binary differs from manifest' }
foreach ($dll in $manifest.runtime) {
    if ((Get-FileHash -LiteralPath (Join-Path $portable $dll.name)).Hash.ToLowerInvariant() -ne $dll.sha256) { throw "Portable runtime mismatch: $($dll.name)" }
}
$portableIdentity = Join-Path $env:RUNNER_TEMP 'AlamTalk-portable-identity.json'
$portableCheck = Start-Process -FilePath $portableExe -ArgumentList '--build-info' -RedirectStandardOutput $portableIdentity -WindowStyle Hidden -Wait -PassThru
if ($portableCheck.ExitCode -ne 0) { throw 'Portable executable startup failed' }
$portableInfo = Get-Content -LiteralPath $portableIdentity -Raw | ConvertFrom-Json
if ($portableInfo.product -ne $manifest.product -or $portableInfo.revision -ne $manifest.revision -or $portableInfo.version -ne $manifest.version -or $portableInfo.profile_accessed) { throw 'Portable build identity differs' }
$install = Join-Path $env:RUNNER_TEMP 'AlamTalk-install-test'
$fixture = Join-Path $env:LOCALAPPDATA 'AlamTalk/installer-fixture.txt'
New-Item -ItemType Directory -Force (Split-Path $fixture) | Out-Null
Set-Content -LiteralPath $fixture -Value 'preserve this synthetic fixture'
$setup = Start-Process -FilePath (Join-Path $dist 'AlamTalk-Setup-x64.exe') -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR=`"$install`"" -WindowStyle Hidden -Wait -PassThru
if ($setup.ExitCode -ne 0) { throw "Installer failed with $($setup.ExitCode)" }
$exe = Join-Path $install 'AlamTalk.exe'
if ((Get-FileHash -LiteralPath $exe).Hash.ToLowerInvariant() -ne $manifest.executable_sha256) { throw 'Installed binary differs from the packaged source' }
if ((Get-Item -LiteralPath $exe).VersionInfo.ProductName -ne 'Alam Talk') { throw 'Installed application has the wrong product identity' }
if ((Get-Item -LiteralPath $exe).VersionInfo.ProductVersion -ne $manifest.display_version) { throw 'Installed application does not show the requested release number' }
$identityFile = Join-Path $env:RUNNER_TEMP 'AlamTalk-installed-identity.json'
$check = Start-Process -FilePath $exe -ArgumentList '--build-info' -RedirectStandardOutput $identityFile -WindowStyle Hidden -Wait -PassThru
if ($check.ExitCode -ne 0) { throw 'Installed executable startup failed' }
$identity = Get-Content -LiteralPath $identityFile -Raw | ConvertFrom-Json
if ($identity.revision -ne $manifest.revision -or $identity.version -ne $manifest.version) { throw 'Installed build revision differs' }
foreach ($dll in $manifest.runtime) {
    if ((Get-FileHash -LiteralPath (Join-Path $install $dll.name)).Hash.ToLowerInvariant() -ne $dll.sha256) { throw "Runtime hash mismatch: $($dll.name)" }
}
$uninstall = Start-Process -FilePath (Join-Path $install 'unins000.exe') -ArgumentList '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART' -WindowStyle Hidden -Wait -PassThru
if ($uninstall.ExitCode -ne 0) { throw 'Uninstaller failed' }
$deadline = [DateTime]::UtcNow.AddSeconds(30)
while ((Test-Path -LiteralPath $exe) -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Milliseconds 250 }
if (Test-Path -LiteralPath $exe) { throw 'Uninstaller did not remove the installed executable' }
if ((Get-Content -LiteralPath $fixture -Raw).Trim() -ne 'preserve this synthetic fixture') { throw 'Uninstaller changed user data' }
Write-Output 'Installer and portable checksums, identities, runtime files, startup and data-preserving uninstallation passed.'
