# Makes the Windows release archive and SHA256SUMS that install.ps1 expects, for a local test
# (releases are built by .github/workflows/release.yml).
#   scripts\package.ps1 [-Exe target\release\tocapu.exe] [-Out target\dist]
param([string]$Exe = 'target\release\tocapu.exe', [string]$Out = 'target\dist')
$ErrorActionPreference = 'Stop'
$asset = 'tocapu-windows-x64.zip'
$stage = Join-Path $Out 'stage\tocapu'
Remove-Item (Join-Path $Out 'stage') -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item $Exe (Join-Path $stage 'tocapu.exe')
Remove-Item (Join-Path $Out $asset) -ErrorAction SilentlyContinue
Compress-Archive -Path $stage -DestinationPath (Join-Path $Out $asset)
Remove-Item (Join-Path $Out 'stage') -Recurse -Force
$hash = (Get-FileHash (Join-Path $Out $asset) -Algorithm SHA256).Hash.ToLower()
Set-Content (Join-Path $Out 'SHA256SUMS') "$hash  $asset" -Encoding ascii
Write-Host "$hash  $asset"
