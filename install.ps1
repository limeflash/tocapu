# Install or update tocapu on Windows:
#   irm https://raw.githubusercontent.com/limeflash/tocapu/main/install.ps1 | iex
# Downloads the latest release, checks it against SHA256SUMS and puts tocapu.exe in %USERPROFILE%\.local\bin.
# Running it again is the update: it works while agents are using the tool (docs/DESIGN.md 7.3).
#   $env:TOCAPU_VERSION      a release to install, for example 'v0.1.0'; default the latest
#   $env:TOCAPU_BIN_DIR      where tocapu.exe goes; default %USERPROFILE%\.local\bin
#   $env:TOCAPU_RELEASE_URL  another place to take the archives from: a URL or a local folder
$ErrorActionPreference = 'Stop'

$repo = 'limeflash/tocapu'
$base = if ($env:TOCAPU_RELEASE_URL) { $env:TOCAPU_RELEASE_URL }
    elseif ($env:TOCAPU_VERSION) { "https://github.com/$repo/releases/download/$($env:TOCAPU_VERSION)" }
    else { "https://github.com/$repo/releases/latest/download" }
$default = Join-Path $env:USERPROFILE '.local\bin'
$binDir = if ($env:TOCAPU_BIN_DIR) { $env:TOCAPU_BIN_DIR } else { $default }
$asset = 'tocapu-windows-x64.zip'
$sums = 'SHA256SUMS'

$tmp = Join-Path ([IO.Path]::GetTempPath()) ("tocapu-" + [guid]::NewGuid())
New-Item -ItemType Directory $tmp | Out-Null
try {
    foreach ($name in $asset, $sums) {
        if (Test-Path $base -PathType Container) { Copy-Item (Join-Path $base $name) "$tmp\$name" }
        else {
            & "$env:SystemRoot\System32\curl.exe" -fsSL "$base/$name" -o "$tmp\$name"
            if ($LASTEXITCODE -ne 0) { throw "Could not download $base/$name" }
        }
    }
    $line = Get-Content "$tmp\$sums" | Where-Object { $_ -match " \*?$([regex]::Escape($asset))$" }
    $expected = if ($line) { ($line -split ' ')[0].ToLower() } else { '' }
    $actual = (Get-FileHash "$tmp\$asset" -Algorithm SHA256).Hash.ToLower()
    if (-not $expected -or $expected -ne $actual) { throw "The download does not match $sums; nothing was installed." }
    Write-Host "SHA-256 matches: $actual"

    Expand-Archive "$tmp\$asset" -DestinationPath $tmp
    New-Item -ItemType Directory -Force $binDir | Out-Null
    $exe = Join-Path $binDir 'tocapu.exe'
    $stamp = Get-Date -Format 'yyyyMMdd-HHmmssfff'
    # The new file is complete in the same folder before anything is renamed. A running tocapu.exe cannot
    # be overwritten, but it can be renamed, so there is always a whole program at the path.
    Copy-Item "$tmp\tocapu\tocapu.exe" "$exe.new-$stamp"
    $updated = Test-Path $exe
    # The two renames are one statement so that the moment without a file at the path is as short as it can be.
    if ($updated) { [IO.File]::Move($exe, "$exe.old-$stamp"); [IO.File]::Move("$exe.new-$stamp", $exe) }
    else { [IO.File]::Move("$exe.new-$stamp", $exe) }
    if ($updated) {
        # The old daemon finishes the calls it has and leaves; the next call starts the new one.
        & $exe stop --retire | Out-Null
    }
    # Old copies still run inside open sessions; those that are free go now, the rest at the next run.
    foreach ($try in 1..5) {
        Get-ChildItem $binDir -Filter 'tocapu.exe.old-*' | ForEach-Object { Remove-Item $_.FullName -ErrorAction SilentlyContinue }
        if (-not (Get-ChildItem $binDir -Filter 'tocapu.exe.old-*')) { break }
        Start-Sleep -Milliseconds 200   # a daemon that has just retired needs a moment to leave
    }
    Write-Host "Installed $exe"
} finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

if ($binDir -eq $default) {
    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (($userPath -split ';') -notcontains $binDir) {
        [Environment]::SetEnvironmentVariable('Path', "$userPath;$binDir", 'User')
        Write-Host "Added $binDir to your PATH; open a new terminal to use it."
    }
}
Write-Host ''
Write-Host 'Next:'
Write-Host '  tocapu install    add the server to the agents found on this machine'
Write-Host '  tocapu doctor     show the language servers and the agents'' entries'
