# SPDX-License-Identifier: GPL-3.0-only
#
# check-logs.ps1 - processes a short film in the window, then checks that the
# window offers to save its log, that the saved log holds the settings, that
# the window of the saved logs shows it, and that it can be deleted there.
# Used by the continuous integration, on an English Windows.
#
# Usage: pwsh tools/check-logs.ps1 -App dist\boost-voices\BoostVoices.exe -Film film.mka -Screenshots FOLDER
#
# Exit code 0 when every check passed; otherwise the failed checks are printed.

param(
    [Parameter(Mandatory = $true)] [string] $App,
    [Parameter(Mandatory = $true)] [string] $Film,
    [Parameter(Mandatory = $true)] [string] $Screenshots
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms, System.Drawing
New-Item -ItemType Directory -Force $Screenshots | Out-Null
$App = (Resolve-Path $App).Path
$Film = (Resolve-Path $Film).Path
$engine = Join-Path (Split-Path $App) 'engine\boost-voices-engine.exe'

$A = [System.Windows.Automation.AutomationElement]
$descendants = [System.Windows.Automation.TreeScope]::Descendants
$problems = @()

function New-Condition($property, $value) { New-Object System.Windows.Automation.PropertyCondition($property, $value) }
function OfType([string] $name) { New-Condition $A::ControlTypeProperty ([System.Windows.Automation.ControlType]::$name) }
# The first element of this type whose name matches, or an error after 15 s.
function Find($root, [string] $type, [string] $like) {
    for ($i = 0; $i -lt 60; $i++) {
        foreach ($found in $root.FindAll($descendants, (OfType $type))) {
            if ($found.Current.Name -like $like) { return $found }
        }
        Start-Sleep -Milliseconds 250
    }
    throw "not found: $type '$like'"
}
function Invoke-Button($button) { $button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke() }
function Get-Value($slider) { $slider.GetCurrentPattern([System.Windows.Automation.RangeValuePattern]::Pattern).Current.Value }
function Save-Screen([string] $name) {
    $area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $image = New-Object System.Drawing.Bitmap $area.Width, $area.Height
    $graphics = [System.Drawing.Graphics]::FromImage($image)
    $graphics.CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
    $image.Save((Join-Path $Screenshots "$name.png"))
    $graphics.Dispose(); $image.Dispose()
}
function Check([string] $what, [bool] $ok) {
    if ($ok) { Write-Host "ok: $what" } else { $script:problems += "failed: $what" }
}
$logs = (& $engine info | ConvertFrom-Json).logs_folder
function Get-Logs { @(Get-ChildItem -LiteralPath $logs -Filter *.txt -ErrorAction SilentlyContinue) }
Check 'no log is saved yet' ((Get-Logs).Count -eq 0)

# The separation is the longest part: a film already exported is exported
# again at once.
$settings = Join-Path $Screenshots 'logs.json'
Set-Content -Path $settings -Value '{"use_gpu": false, "overlap": 2, "duck_db": -7.0}'
& $engine export $Film --track 1 --settings $settings | Out-Null
if ($LASTEXITCODE -ne 0) { Write-Host '::error::the export failed'; exit 1 }

$process = Start-Process -FilePath $App -ArgumentList "`"$Film`"" -PassThru
try {
    for ($i = 0; $i -lt 120 -and $process.MainWindowHandle -eq 0; $i++) { Start-Sleep -Milliseconds 500; $process.Refresh() }
    if ($process.MainWindowHandle -eq 0) { throw 'the window did not open' }
    $window = $A::FromHandle($process.MainWindowHandle)
    Find $window 'Text' '*Settings locked: this film keeps*' | Out-Null
    Check 'no log to save before a processing' (-not (Find $window 'Button' 'Save the log').Current.IsEnabled)

    # Refused: nothing is written.
    Invoke-Button (Find $window 'Button' 'Start the export')
    $no = Find $window 'Button' 'Do not save'
    Start-Sleep -Seconds 1
    Save-Screen 'logs-question'
    Invoke-Button $no
    Start-Sleep -Seconds 2
    Check 'nothing is saved without agreement' ((Get-Logs).Count -eq 0)

    # Accepted: one file, with both processings of the film.
    Invoke-Button (Find $window 'Button' 'Start the export')
    Find $window 'Button' 'Do not save' | Out-Null
    Start-Sleep -Seconds 1
    Invoke-Button (Find $window 'Button' 'Save')
    Start-Sleep -Seconds 2
    Check 'one log is saved' ((Get-Logs).Count -eq 1)
    $text = Get-Content -Raw -LiteralPath (Get-Logs)[0].FullName
    Write-Host $text
    Check 'the log holds the settings used' ($text -like '*Reduction during dialogue: -7 dB (original value: -12 dB)*')
    Check 'the log shows the date and the time' ($text -match '(?m)^\d{4}-\d\d-\d\d \d\d:\d\d:\d\d  ')
    Check 'the log names the output file' ($text -like '*Output file:*')
    Check 'the log goes on for the same film' (([regex]::Matches($text, 'Settings used:')).Count -eq 2)

    # The window of the saved logs.
    Invoke-Button (Find $window 'Button' 'Saved logs…')
    $saved = $null
    for ($i = 0; $i -lt 60 -and -not $saved; $i++) {
        Start-Sleep -Milliseconds 250
        $saved = $A::RootElement.FindFirst([System.Windows.Automation.TreeScope]::Children, (New-Condition $A::NameProperty 'Saved logs'))
    }
    if (-not $saved) { throw 'the window of the saved logs did not open' }
    Find $saved 'Text' '*Settings used:*' | Out-Null
    $box = Find $saved 'CheckBox' 'film, *'
    $delete = Find $saved 'Button' 'Delete the ticked logs'
    Check 'nothing to delete before a log is ticked' (-not $delete.Current.IsEnabled)
    $box.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern).Toggle()
    Start-Sleep -Seconds 1
    Save-Screen 'logs-saved'
    Invoke-Button $delete
    Invoke-Button (Find $saved 'Button' 'Delete')
    Start-Sleep -Seconds 2
    Check 'the ticked log is deleted' ((Get-Logs).Count -eq 0)
    Find $saved 'Text' 'No saved log.' | Out-Null
    # Not the button of the title bar, which has the same name.
    $close = $saved.FindAll($descendants, (OfType 'Button')) | Where-Object { $_.Current.Name -eq 'Close' -and $_.Current.ClassName -eq 'Button' } | Select-Object -First 1
    Invoke-Button $close
    Start-Sleep -Seconds 2
    $still = $A::RootElement.FindFirst([System.Windows.Automation.TreeScope]::Children, (New-Condition $A::NameProperty 'Saved logs'))
    Check 'the window of the saved logs closes alone' (-not $still -and -not $process.HasExited)

    # Nothing new in the log: closing only offers the clean-up.
    $process.CloseMainWindow() | Out-Null
    Invoke-Button (Find $window 'Button' 'Clean up and quit')
    Check 'the window closes' ($process.WaitForExit(20000))
}
catch {
    Save-Screen 'logs-failure'
    $problems += "$_"
}
finally {
    Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
}

if ($problems) {
    $problems | ForEach-Object { Write-Host "::error::$_" }
    exit 1
}
Write-Host 'All checks passed.'
