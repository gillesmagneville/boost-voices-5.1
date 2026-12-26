# SPDX-License-Identifier: GPL-3.0-only
#
# check-lock.ps1 - processes a short film with settings of its own, then
# checks in the window that the film is opened with these settings, locked,
# and that closing the window offers to delete its work files and does so.
# Used by the continuous integration, on an English Windows.
#
# Usage: pwsh tools/check-lock.ps1 -App dist\boost-voices\BoostVoices.exe -Film film.mka -Screenshots FOLDER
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
# The films that have work files, as the engine lists them.
function Get-WorkFiles { (& $engine work-files | ConvertFrom-Json).films }

# Nothing left from another run.
foreach ($old in @(Get-WorkFiles)) { & $engine clean-work-files --dir $old.dir | Out-Null }
Check 'the work folder is clean' (@(Get-WorkFiles).Count -eq 0)

# The whole processing, on the processor, with a reduction of -7 dB and a
# rear right level of -5 dB.
$settings = Join-Path $Screenshots 'film.json'
Set-Content -Path $settings -Value '{"use_gpu": false, "overlap": 2, "duck_db": -7.0, "comp_ratio": 4.5, "final_db": [-3.0, -3.0, 0.0, 0.0, -3.0, -5.0]}'
$out = & $engine export $Film --track 1 --settings $settings
if ($LASTEXITCODE -ne 0) { $out | Select-Object -Last 10; Write-Host '::error::the export failed'; exit 1 }
$dir = @(Get-WorkFiles)[0].dir
Check 'the exported film is listed, ready for the clean-up' (@(Get-WorkFiles).Count -eq 1 -and @(Get-WorkFiles)[0].finished)

$process = Start-Process -FilePath $App -ArgumentList "`"$Film`"" -PassThru
try {
    for ($i = 0; $i -lt 120 -and $process.MainWindowHandle -eq 0; $i++) { Start-Sleep -Milliseconds 500; $process.Refresh() }
    if ($process.MainWindowHandle -eq 0) { throw 'the window did not open' }
    $window = $A::FromHandle($process.MainWindowHandle)
    Find $window 'Text' '*Settings locked: this film keeps*' | Out-Null
    Save-Screen 'lock-main'
    $duck = Find $window 'Slider' 'Reduction during dialogue'
    $rear = Find $window 'Slider' 'Rear right'
    Check 'the ducking of the film is shown' ((Get-Value $duck) -eq -7)
    Check 'the final level of the film is shown' ((Get-Value $rear) -eq -5)
    # The Centre is at 0 dB, the position a slider starts from.
    Check 'the value of every final level is written' (@($window.FindAll($descendants, (OfType 'Text')) | Where-Object { $_.Current.Name -match '^-24.0 dB$' }).Count -eq 0)
    foreach ($name in 'Reduction during dialogue', 'Rear right', 'Anti-clipping ceiling', 'Ambiance kept in the Centre') {
        Check "$name is locked" (-not (Find $window 'Slider' $name).Current.IsEnabled)
    }
    foreach ($name in 'Save as default', 'Reset') { Check "$name is locked" (-not (Find $window 'Button' $name).Current.IsEnabled) }
    foreach ($name in 'Start the export', 'Clean up', 'Listen to the excerpt', 'Export the excerpt') { Check "$name can be used" (Find $window 'Button' $name).Current.IsEnabled }

    Invoke-Button (Find $window 'Button' 'Advanced settings…')
    $ratio = Find $window 'Slider' 'Compression ratio'
    Start-Sleep -Seconds 1
    Save-Screen 'lock-advanced'
    Check 'the advanced settings of the film are shown, locked' ((Get-Value $ratio) -eq 4.5 -and -not $ratio.Current.IsEnabled)
    Check 'OK is locked' (-not (Find $window 'Button' 'OK').Current.IsEnabled)
    Invoke-Button (Find $window 'Button' 'Cancel')
    Start-Sleep -Seconds 1

    # The names of the tracks are not locked, and are kept by the window.
    function Open-TrackNames {
        Invoke-Button (Find $window 'Button' 'Track names…')
        $field = Find $window 'Edit' 'New track*'
        Start-Sleep -Seconds 1
        $field.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
    }
    $name = Open-TrackNames
    Check "the name of the new track is shown ($($name.Current.Value))" ($name.Current.Value -eq '5.1 boosted voices')
    $name.SetValue('My voices')
    Save-Screen 'lock-track-names'
    Invoke-Button (Find $window 'Button' 'OK')
    Start-Sleep -Seconds 1
    $name = Open-TrackNames
    Check "the new name is kept ($($name.Current.Value))" ($name.Current.Value -eq 'My voices')
    Invoke-Button (Find $window 'Button' 'Restore the original names')
    Start-Sleep -Milliseconds 500
    Check 'the original name comes back' ($name.Current.Value -eq '5.1 boosted voices')
    Invoke-Button (Find $window 'Button' 'Cancel')
    Start-Sleep -Seconds 1

    # The format of the file is not locked; MP3 is stereo and leaves no choice.
    $formats = Find $window 'ComboBox' 'File format'
    Check 'the format of the file is not locked' $formats.Current.IsEnabled
    $formats.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern).Expand()
    # The open list can be in a window of its own.
    $mp3 = try { Find $formats 'ListItem' 'MP3*' } catch { Find ([System.Windows.Automation.AutomationElement]::RootElement) 'ListItem' 'MP3*' }
    $mp3.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern).Select()
    Start-Sleep -Seconds 1
    Find $window 'Text' '*MP3 has two channels at most*' | Out-Null
    Save-Screen 'lock-format'
    $output = Find $window 'Edit' 'Output file'
    $name = $output.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value
    Check "the output file takes the format ($name)" ($name -like '*.mp3')
    Check 'the channels stay locked' (-not (Find $window 'ComboBox' 'Channels').Current.IsEnabled)

    # Closing: the clean-up is offered, the exported film already ticked.
    $process.CloseMainWindow() | Out-Null
    $box = Find $window 'CheckBox' 'film: *'
    Start-Sleep -Seconds 1
    Save-Screen 'lock-close'
    Write-Host "offered: $($box.Current.Name)"
    Check 'the exported film is ticked' ($box.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern).Current.ToggleState -eq 'On')
    Invoke-Button (Find $window 'Button' 'Cancel')
    Start-Sleep -Seconds 2
    Check 'Cancel keeps the window and the files' (-not $process.HasExited -and (Test-Path -LiteralPath $dir))

    $process.CloseMainWindow() | Out-Null
    Invoke-Button (Find $window 'Button' 'Clean up and quit')
    Check 'the window closes' ($process.WaitForExit(20000))
    Check 'the work files are deleted' (-not (Test-Path -LiteralPath $dir))
    # The settings of the film were not saved as those of the user.
    $saved = (& $engine info | ConvertFrom-Json).settings
    Check "the user's own settings are kept" ($saved.duck_db -ne -7 -and $saved.sound_format -eq 'Mp3' -and $saved.comp_ratio -ne 4.5)
}
catch {
    Save-Screen 'lock-failure'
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
