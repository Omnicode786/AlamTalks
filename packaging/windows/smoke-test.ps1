$ErrorActionPreference = 'Stop'
$workspaceRoot = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$dist = Join-Path $workspaceRoot 'dist'
$manifest = Get-Content -LiteralPath (Join-Path $dist 'build-info.json') -Raw | ConvertFrom-Json
$install = Join-Path $env:RUNNER_TEMP 'AlamTalk-install-test'
$fixture = Join-Path $env:LOCALAPPDATA 'AlamTalk/installer-fixture.txt'
New-Item -ItemType Directory -Force (Split-Path $fixture) | Out-Null
Set-Content -LiteralPath $fixture -Value 'preserve this synthetic fixture'
$setup = Start-Process -FilePath (Join-Path $dist 'AlamTalk-Setup-x64.exe') -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR=`"$install`"" -WindowStyle Hidden -Wait -PassThru
if ($setup.ExitCode -ne 0) { throw "Installer failed with $($setup.ExitCode)" }
$exe = Join-Path $install 'AlamTalk.exe'
if ((Get-FileHash -LiteralPath $exe).Hash.ToLowerInvariant() -ne $manifest.executable_sha256) { throw 'Installed binary differs from the packaged source' }
if ((Get-Item -LiteralPath $exe).VersionInfo.ProductName -ne 'Alam Talk') { throw 'Installed application has the wrong product identity' }
$identityFile = Join-Path $env:RUNNER_TEMP 'AlamTalk-installed-identity.json'
$check = Start-Process -FilePath $exe -ArgumentList '--build-info' -RedirectStandardOutput $identityFile -WindowStyle Hidden -Wait -PassThru
if ($check.ExitCode -ne 0) { throw 'Installed executable startup failed' }
$identity = Get-Content -LiteralPath $identityFile -Raw | ConvertFrom-Json
if ($identity.revision -ne $manifest.revision -or $identity.version -ne $manifest.version) { throw 'Installed build revision differs' }
foreach ($dll in $manifest.runtime) {
    if ((Get-FileHash -LiteralPath (Join-Path $install $dll.name)).Hash.ToLowerInvariant() -ne $dll.sha256) { throw "Runtime hash mismatch: $($dll.name)" }
}
$uninstall = Start-Process -FilePath (Join-Path $install 'unins000.exe') -ArgumentList '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART' -WindowStyle Hidden -Wait -PassThru
if ($uninstall.ExitCode -ne 0 -or (Test-Path -LiteralPath $exe)) { throw 'Uninstaller failed' }
if ((Get-Content -LiteralPath $fixture -Raw).Trim() -ne 'preserve this synthetic fixture') { throw 'Uninstaller changed user data' }
Write-Output 'Installer identity, binary hashes, runtime files, startup and data-preserving uninstallation passed.'
