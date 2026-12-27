param([string]$SourceRevision = $env:GITHUB_SHA)
$ErrorActionPreference = 'Stop'
$workspaceRoot = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$dist = [IO.Path]::GetFullPath((Join-Path $workspaceRoot 'dist'))
if (!$dist.StartsWith($workspaceRoot + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Packaging destination is outside this workspace'
}
if (Test-Path -LiteralPath $dist) { Remove-Item -LiteralPath $dist -Recurse -Force }
$runtime = Join-Path $dist 'runtime'
$portable = Join-Path $dist 'portable'
New-Item -ItemType Directory -Force $runtime, $portable | Out-Null
$sourceExe = Join-Path $workspaceRoot 'target/release/alamtalk.exe'
$binary = Get-Item -LiteralPath $sourceExe
if ($binary.VersionInfo.ProductName -ne 'Alam Talk' -or $binary.VersionInfo.OriginalFilename -ne 'AlamTalk.exe') {
    throw 'Executable product identity is incorrect'
}
$identityFile = Join-Path $dist 'identity-check.json'
$identityProcess = Start-Process -FilePath $sourceExe -ArgumentList '--build-info' -RedirectStandardOutput $identityFile -WindowStyle Hidden -Wait -PassThru
if ($identityProcess.ExitCode -ne 0) { throw 'Executable build identity command failed' }
$identity = Get-Content -LiteralPath $identityFile -Raw | ConvertFrom-Json
if ($identity.product -ne 'Alam Talk' -or $identity.revision -ne $SourceRevision -or $identity.profile_accessed) {
    throw 'Executable is stale or does not match the source revision'
}
Remove-Item -LiteralPath $identityFile
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$visualStudio = & $vswhere -latest -property installationPath
$crt = Get-ChildItem "$visualStudio/VC/Redist/MSVC/*/x64/Microsoft.VC*.CRT" -Directory | Sort-Object FullName -Descending | Select-Object -First 1
if (!$crt) { throw 'VC runtime directory was not found' }
Copy-Item "$($crt.FullName)/*.dll" $runtime
foreach ($required in 'vcruntime140.dll', 'vcruntime140_1.dll', 'msvcp140.dll') {
    if (!(Test-Path -LiteralPath (Join-Path $runtime $required))) { throw "Missing required VC runtime: $required" }
}
Copy-Item -LiteralPath $sourceExe -Destination (Join-Path $portable 'AlamTalk.exe')
Copy-Item "$runtime/*.dll" $portable
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'alamtalk-portable.txt') -Destination $portable
foreach ($name in 'LICENSE', 'THIRD-PARTY-NOTICES.md', 'README.md') {
    Copy-Item -LiteralPath (Join-Path $workspaceRoot $name) -Destination $portable
}
$manifest = [ordered]@{
    product = 'Alam Talk'
    version = $identity.version
    display_version = $identity.display_version
    revision = $SourceRevision
    architecture = 'windows-x64'
    executable = 'AlamTalk.exe'
    executable_sha256 = (Get-FileHash -LiteralPath $sourceExe -Algorithm SHA256).Hash.ToLowerInvariant()
    workflow_run = "$env:GITHUB_SERVER_URL/$env:GITHUB_REPOSITORY/actions/runs/$env:GITHUB_RUN_ID"
    runtime = @(Get-ChildItem -LiteralPath $runtime -File | ForEach-Object {
        @{name = $_.Name; sha256 = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}
    })
}
$manifestPath = Join-Path $dist 'build-info.json'
$manifest | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $manifestPath -Encoding utf8
Copy-Item -LiteralPath $manifestPath -Destination $portable
$iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
if (!(Test-Path -LiteralPath $iscc)) { throw 'Inno Setup is missing from the runner' }
& $iscc "/DVersion=$($identity.display_version)" "/DPackageVersion=$($identity.version)" (Join-Path $PSScriptRoot 'alamtalk.iss')
if ($LASTEXITCODE -ne 0) { throw 'Installer compilation failed' }
Compress-Archive -Path "$portable/*" -DestinationPath (Join-Path $dist 'AlamTalk-Portable-x64.zip')
$stem = "alamtalk-v$($identity.version)-x86_64-pc-windows-msvc"
Copy-Item -LiteralPath (Join-Path $dist 'AlamTalk-Setup-x64.exe') -Destination (Join-Path $dist "$stem-setup.exe")
# fastframe-update requires the versioned directory inside its portable archive.
$updateRoot = Join-Path $dist $stem
New-Item -ItemType Directory -Path $updateRoot | Out-Null
Copy-Item "$portable/*" $updateRoot
Compress-Archive -LiteralPath $updateRoot -DestinationPath (Join-Path $dist "$stem.zip")
@{ version = $identity.version; display_version = $identity.display_version; revision = $SourceRevision; application_id = 'com.alamtalk.desktop'; installer = "$stem-setup.exe"; portable = "$stem.zip"; manifest = 'checksums.txt'; signature = 'checksums.txt.sig'; strategy = 'signed-full-package'; data_directory = '%LOCALAPPDATA%/AlamTalk' } |
    ConvertTo-Json | Set-Content -LiteralPath (Join-Path $dist 'updates.json') -Encoding utf8
Get-ChildItem -LiteralPath $dist -File | Where-Object Extension -In '.exe', '.zip', '.json' | ForEach-Object {
    '{0}  {1}' -f (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant(), $_.Name
} | Set-Content -LiteralPath (Join-Path $dist 'checksums.sha256') -Encoding ascii
Write-Output "Packaged Alam Talk $($identity.version) from $SourceRevision"
