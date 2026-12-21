# SPDX-License-Identifier: GPL-3.0-only
#
# check-install.ps1 - installs Boost voices 5.1 with its installer, checks
# what was installed, starts the installed window, then uninstalls and
# checks that nothing is left. Used by the continuous integration, on a
# Windows where Boost voices 5.1 is not installed.
#
# Usage: pwsh tools/check-install.ps1 -Installer dist\boost-voices-X.Y.Z-setup.exe
#
# Exit code 0 when every check passed; otherwise the failed check is
# printed.

param(
    [Parameter(Mandatory = $true)] [string] $Installer
)

$ErrorActionPreference = 'Stop'

$version = (Get-Content (Join-Path $PSScriptRoot '..\..\VERSION') -Raw).Trim()
$dir = Join-Path $env:LOCALAPPDATA 'Programs\BoostVoices51'
$uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\BoostVoices51'
$appKey = 'HKCU:\Software\Classes\Applications\BoostVoices.exe'
$openWithKey = 'HKCU:\Software\Classes\.mkv\OpenWithList\BoostVoices.exe'
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Boost voices 5.1.lnk'
$crashLog = Join-Path $env:TEMP 'boost-voices-app.log'

function Fail([string] $message) {
    Write-Host "FAILED: $message"
    exit 1
}

if (Test-Path $dir) { Fail "$dir already exists: run this on a machine without Boost voices 5.1" }
Remove-Item $crashLog -ErrorAction SilentlyContinue

# ------------------------------------------------------------- install
$run = Start-Process -FilePath (Resolve-Path $Installer).Path -ArgumentList '/S' -Wait -PassThru
if ($run.ExitCode -ne 0) { Fail "the installer ended with exit code $($run.ExitCode)" }

foreach ($file in 'BoostVoices.exe', 'BoostVoices.pri', 'Uninstall.exe',
                  'engine\boost-voices-engine.exe', 'engine\ffmpeg.exe', 'engine\ffprobe.exe',
                  'engine\ffplay.exe', 'engine\onnxruntime.dll', 'engine\DirectML.dll',
                  'engine\bandit.onnx', 'engine\bandit-fp16.onnx', 'engine\bandit-fp16-gru32.onnx', 'docs\boost-voices-manual.html',
                  'docs\boost-voices-manual.en.html', 'docs\boost-voices-manual.de.html',
                  'docs\boost-voices-manual.es.html') {
    if (-not (Test-Path (Join-Path $dir $file))) { Fail "not installed: $file" }
}
Write-Host "ok: the programs are in $dir"

$entry = Get-ItemProperty -LiteralPath $uninstallKey -ErrorAction SilentlyContinue
if ($null -eq $entry) { Fail 'no entry in Settings > Apps' }
if ($entry.DisplayVersion -ne $version) { Fail "Settings > Apps shows version '$($entry.DisplayVersion)', not $version" }
if ($entry.EstimatedSize -lt 1000) { Fail "implausible installed size: $($entry.EstimatedSize) KB" }
Write-Host "ok: Settings > Apps shows Boost voices 5.1 $version ($([int]($entry.EstimatedSize / 1024)) MB)"

$command = (Get-Item -LiteralPath "$appKey\shell\open\command").GetValue('')
if ($command -ne "`"$dir\BoostVoices.exe`" `"%1`"") { Fail "'Open with' runs '$command'" }
if (-not (Test-Path -LiteralPath $openWithKey)) { Fail "not offered in 'Open with' for .mkv" }
Write-Host "ok: 'Open with' > Boost voices 5.1 is registered"

if (-not (Test-Path $shortcut)) { Fail "no Start menu shortcut ($shortcut)" }
Write-Host 'ok: Start menu shortcut'

$engineVersion = & (Join-Path $dir 'engine\boost-voices-engine.exe') --version
if ($LASTEXITCODE -ne 0 -or "$engineVersion" -notmatch [regex]::Escape($version)) {
    Fail "the installed engine answers '$engineVersion'"
}
Write-Host "ok: the installed engine runs ($engineVersion)"

# The installed window, as the Start menu shortcut starts it.
$window = Start-Process -FilePath (Join-Path $dir 'BoostVoices.exe') -PassThru
Start-Sleep -Seconds 20
if ($window.HasExited) { Fail "the installed window stopped by itself (exit code $($window.ExitCode))" }
Stop-Process -Id $window.Id -Force
$window.WaitForExit()
if ((Test-Path $crashLog) -and (Get-Content $crashLog -Raw).Trim()) {
    Get-Content $crashLog
    Fail 'the installed window logged an unhandled error'
}
Write-Host 'ok: the installed window starts and stays up'

# ----------------------------------------------------------- uninstall
# The NSIS uninstaller copies itself to the temporary folder and returns at
# once: wait for the folder to go.
Start-Process -FilePath (Join-Path $dir 'Uninstall.exe') -ArgumentList '/S' -Wait | Out-Null
$deadline = (Get-Date).AddSeconds(120)
while ((Test-Path $dir) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 500 }
if (Test-Path $dir) { Fail "$dir is still there after uninstalling" }
if (Test-Path -LiteralPath $uninstallKey) { Fail 'the entry in Settings > Apps is still there' }
if (Test-Path -LiteralPath $appKey) { Fail "the 'Open with' entry is still registered" }
if (Test-Path -LiteralPath $openWithKey) { Fail "the .mkv 'Open with' entry is still there" }
if (Test-Path $shortcut) { Fail 'the Start menu shortcut is still there' }
Write-Host "ok: uninstalling removes the programs, 'Open with', the shortcut and the Settings entry"

Write-Host 'All checks passed.'
