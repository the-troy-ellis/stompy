# Stompy's launcher for Windows: "Play Stompy.bat" runs this (docs/testers.md).
# Each start it asks GitHub whether a newer build exists, downloads it if so, checks it, swaps
# it in whole and starts the game. Offline, or if anything fails, it starts the copy it has.
# Written for Windows PowerShell 5.1, which every Windows 10 and 11 has; nothing to install.
#
# The folder it looks after (the one the zip unpacks to):
#   Play Stompy.bat, HOW TO PLAY.txt
#   game\      stompy.exe, SDL2.dll, VERSION (which build this is)
#   launcher\  this script
# The release publishes Stompy-windows.zip and Stompy-windows.txt: "build <VERSION>" and
# "sha256 <the zip's checksum>". A different build there means a new one to fetch.
#
# STOMPY_UPDATE_URL: where the release files are (CI points it at a local copy to test this).
# STOMPY_NO_UPDATE: don't check. STOMPY_NO_START: update only, don't start the game (CI).
param([Parameter(ValueFromRemainingArguments = $true)] [string[]] $GameArgs)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue' # Windows PowerShell's progress bar slows downloads a lot
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Url = $env:STOMPY_UPDATE_URL
if (-not $Url) { $Url = 'https://github.com/the-troy-ellis/stompy/releases/download/windows-latest' }
$Root = Split-Path -Parent $PSScriptRoot
$Game = Join-Path $Root 'game'
$Exe = Join-Path $Game 'stompy.exe'

function Say([string] $Text) { Write-Host "Stompy: $Text" }

function Get-Have {
    $v = Join-Path $Game 'VERSION'
    if (Test-Path $v) { return (Get-Content $v -Raw).Trim() }
    return ''
}

function Update-Game {
    $temp = Join-Path $Root 'update.tmp' # next to the game, so the swap is a rename
    try {
        if (Test-Path $temp) { Remove-Item $temp -Recurse -Force }
        New-Item -ItemType Directory $temp | Out-Null
        try {
            Invoke-WebRequest "$Url/Stompy-windows.txt" -OutFile "$temp\latest.txt" -UseBasicParsing -TimeoutSec 8
        } catch {
            Say 'No update check (offline?). Playing the build you have.'
            return
        }
        $build = ''; $sum = ''
        foreach ($line in Get-Content "$temp\latest.txt") {
            if ($line -match '^build\s+(.+)$') { $build = $Matches[1].Trim() }
            if ($line -match '^sha256\s+([0-9a-fA-F]{64})\s*$') { $sum = $Matches[1].ToLower() }
        }
        if (-not $build -or -not $sum) { throw 'the release says nothing about its build' }
        if ($build -eq (Get-Have) -and (Test-Path $Exe)) {
            Say "Up to date (build $build)."
            return
        }
        Say "Getting the new build ($build)..."
        Invoke-WebRequest "$Url/Stompy-windows.zip" -OutFile "$temp\new.zip" -UseBasicParsing -TimeoutSec 300
        $got = (Get-FileHash "$temp\new.zip" -Algorithm SHA256).Hash.ToLower()
        if ($got -ne $sum) { throw 'the download is not what the release says (checksum differs)' }
        Expand-Archive "$temp\new.zip" -DestinationPath "$temp\x" -Force
        $new = Join-Path $temp 'x\Stompy'
        if (-not (Test-Path (Join-Path $new 'game\stompy.exe'))) { throw 'the download has no game in it' }
        # Swap the game folder in whole, so a half-copied one is never run; put the old one back
        # if the new one won't go in.
        $old = Join-Path $Root 'game.old'
        if (Test-Path $old) { Remove-Item $old -Recurse -Force }
        if (Test-Path $Game) { Rename-Item $Game 'game.old' }
        try {
            Move-Item (Join-Path $new 'game') $Game
        } catch {
            if ((-not (Test-Path $Game)) -and (Test-Path $old)) { Rename-Item $old 'game' }
            throw
        }
        Remove-Item $old -Recurse -Force -ErrorAction SilentlyContinue
        # The sheet and this script come along (PowerShell has already read this one in full). The
        # .bat stays as it is: Windows reads a running .bat as it goes.
        Copy-Item (Join-Path $new 'HOW TO PLAY.txt') $Root -Force -ErrorAction SilentlyContinue
        Copy-Item (Join-Path $new 'launcher\stompy-launch.ps1') $PSScriptRoot -Force -ErrorAction SilentlyContinue
        Say "Updated to build $build."
    } catch {
        Say "The update didn't work ($($_.Exception.Message)). Playing the build you have."
    } finally {
        Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue
    }
}

if (-not $env:STOMPY_NO_UPDATE) { Update-Game }
if (-not (Test-Path $Exe)) {
    Say 'There is no game here yet, and none could be downloaded.'
    if (-not $env:STOMPY_NO_START) { Read-Host 'Press Enter to close' | Out-Null }
    exit 1
}
if ($env:STOMPY_NO_START) { exit 0 }
if ($GameArgs) {
    Start-Process -FilePath $Exe -WorkingDirectory $Game -ArgumentList $GameArgs
} else {
    Start-Process -FilePath $Exe -WorkingDirectory $Game
}
