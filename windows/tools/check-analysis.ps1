# SPDX-License-Identifier: GPL-3.0-only
#
# check-analysis.ps1 - analyses a short file with the engine, then checks in
# the window that "Analyse and adjust" shows what was found, changes nothing
# when the user keeps their settings, and puts the suggested ones in place
# when they accept them.
# Used by the continuous integration, on an English Windows.
#
# Usage: pwsh tools/check-analysis.ps1 -App dist\boost-voices\BoostVoices.exe -Film film.mka -Screenshots FOLDER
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

# A file of its own: the others may have locked settings.
$copy = Join-Path ([System.IO.Path]::GetTempPath()) 'check-analysis.mka'
Copy-Item -LiteralPath $Film -Destination $copy
$settings = Join-Path $Screenshots 'analysis.json'
Set-Content -Path $settings -Value '{"use_gpu": false}'
function Invoke-Analysis {
    $out = & $engine analyse $copy --track 1 --settings $settings
    if ($LASTEXITCODE -ne 0) { $out | Select-Object -Last 10 | Write-Host; throw 'the analysis failed' }
    $out | Select-Object -Last 1 | ConvertFrom-Json
}

# The real analysis, with the model. This file has no dialogue.
$found = Invoke-Analysis
Write-Host $found.text
Check 'the engine answers with an analysis' ($found.event -eq 'analysis' -and $found.text.Length -gt 0)
Check 'nothing is suggested without dialogue' ($null -eq $found.settings)

# Measurements of a file with dialogue, in place of these.
$dir = @((& $engine work-files | ConvertFrom-Json).films | Where-Object { (Split-Path $_.dir -Leaf) -like 'check-analysis*' })[0].dir
$lines = 0..9 | ForEach-Object {
    @{ line = @{ start = 4.0 * $_; end = 4.0 * $_ + 3.0; level = $(if ($_ % 5 -eq 0) { -42.0 } else { -27.0 }) }; centre = -34.0; around = -22.0; original = -21.7 }
}
@{ version = 1; channels = 6; listened = 40.0; lines = $lines; silent = @(, @(-34.0, -22.0)); tone = 14.0 } |
    ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $dir 'analyse.json') -Encoding utf8NoBOM
$suggested = (Invoke-Analysis).settings
if ($null -eq $suggested) { throw 'nothing was suggested' }
Write-Host "suggested reduction: $($suggested.duck_db) dB, quiet voices: $($suggested.raise_quiet) %"

$process = Start-Process -FilePath $App -ArgumentList "`"$copy`"" -PassThru
try {
    for ($i = 0; $i -lt 120 -and $process.MainWindowHandle -eq 0; $i++) { Start-Sleep -Milliseconds 500; $process.Refresh() }
    if ($process.MainWindowHandle -eq 0) { throw 'the window did not open' }
    $window = $A::FromHandle($process.MainWindowHandle)
    $analyse = Find $window 'Button' 'Analyse and adjust'
    for ($i = 0; $i -lt 60 -and -not $analyse.Current.IsEnabled; $i++) { Start-Sleep -Milliseconds 250 }
    $before = Get-Value (Find $window 'Slider' 'Reduction during dialogue')
    Check 'the suggestion differs from the settings in place' ($before -ne $suggested.duck_db)

    Invoke-Button $analyse
    $keep = Find $window 'Button' 'Keep my settings'
    Start-Sleep -Seconds 1
    Save-Screen 'analysis'
    Invoke-Button $keep
    Start-Sleep -Seconds 1
    Check 'the settings of the user are kept' ((Get-Value (Find $window 'Slider' 'Reduction during dialogue')) -eq $before)

    Invoke-Button (Find $window 'Button' 'Analyse and adjust')
    $use = Find $window 'Button' 'Use these settings'
    Start-Sleep -Seconds 1
    Invoke-Button $use
    Start-Sleep -Seconds 1
    Save-Screen 'analysis-used'
    Check 'the suggested reduction is in place' ((Get-Value (Find $window 'Slider' 'Reduction during dialogue')) -eq $suggested.duck_db)
    Check 'the quiet voices are raised as suggested' ((Get-Value (Find $window 'Slider' 'Raise the quiet voices')) -eq $suggested.raise_quiet)
    Check 'the settings are not locked' (Find $window 'Slider' 'Reduction during dialogue').Current.IsEnabled
}
catch {
    Save-Screen 'analysis-failure'
    $problems += "$_"
}
finally {
    Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
}
# Nothing left for the other checks: the window saved these settings.
Remove-Item -LiteralPath (& $engine info | ConvertFrom-Json).settings_file -ErrorAction SilentlyContinue
& $engine clean-work-files --dir $dir | Out-Null

if ($problems) {
    $problems | ForEach-Object { Write-Host "::error::$_" }
    exit 1
}
Write-Host 'All checks passed.'
