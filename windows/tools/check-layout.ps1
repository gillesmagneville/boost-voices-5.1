# SPDX-License-Identifier: GPL-3.0-only
#
# check-layout.ps1 - checks that the main window shows every setting without
# scrolling when the screen is large enough, in every language, that none of
# its texts stayed in English, and that a narrow window moves the third column
# of settings below the other two.
# Used by the continuous integration (it changes the language saved in the
# settings, then puts them back).
#
# Usage: pwsh tools/check-layout.ps1 -App dist\boost-voices\BoostVoices.exe -Screenshots FOLDER
#
# Exit code 0 when every check passed; otherwise the failed checks are printed.

param(
    [Parameter(Mandatory = $true)] [string] $App,
    [Parameter(Mandatory = $true)] [string] $Screenshots
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms, System.Drawing
Add-Type @'
using System.Runtime.InteropServices;
public static class Mouse {
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint x, uint y, int data, nuint extra);
}
'@
New-Item -ItemType Directory -Force $Screenshots | Out-Null
$App = (Resolve-Path $App).Path
$engine = Join-Path (Split-Path $App) 'engine\boost-voices-engine.exe'

$A = [System.Windows.Automation.AutomationElement]
$descendants = [System.Windows.Automation.TreeScope]::Descendants
$problems = @()

function New-Condition($property, $value) { New-Object System.Windows.Automation.PropertyCondition($property, $value) }
function OfType([string] $name) { New-Condition $A::ControlTypeProperty ([System.Windows.Automation.ControlType]::$name) }
function Check([string] $what, [bool] $ok) {
    if ($ok) { Write-Host "ok: $what" } else { $script:problems += "failed: $what" }
}
function Save-Screen([string] $name) {
    $area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $image = New-Object System.Drawing.Bitmap $area.Width, $area.Height
    $graphics = [System.Drawing.Graphics]::FromImage($image)
    $graphics.CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
    $image.Save((Join-Path $Screenshots "$name.png"))
    $graphics.Dispose(); $image.Dispose()
}
# The settings form, once the window shows it.
function Get-Form($window) {
    for ($i = 0; $i -lt 60; $i++) {
        $form = $window.FindFirst($descendants, (New-Condition $A::AutomationIdProperty 'SettingsForm'))
        if ($form) { return $form }
        Start-Sleep -Milliseconds 250
    }
    throw 'the settings form was not found'
}
function Test-Scrolls($form) {
    $form.GetCurrentPattern([System.Windows.Automation.ScrollPattern]::Pattern).Current.VerticallyScrollable
}
# Where the elements of a kind are on the screen. Those scrolled out of sight
# have no place: they are left out.
function Get-Places($form, [string] $type) {
    $form.FindAll($descendants, (OfType $type)) | ForEach-Object { $_.Current.BoundingRectangle } |
        Where-Object { -not $_.IsEmpty -and $_.Width -gt 0 -and $_.Height -gt 0 }
}
# The third column ends with the quality of the separation, the last list of the
# form: right of every slider ('right'), or under them ('below').
function Get-ThirdColumn($window, $form) {
    if (Test-Scrolls $form) {
        $scroll = $form.GetCurrentPattern([System.Windows.Automation.ScrollPattern]::Pattern)
        $scroll.SetScrollPercent([System.Windows.Automation.ScrollPattern]::NoScroll, 100)
        Start-Sleep -Seconds 1
        Write-Host "scrolled to: $($scroll.Current.VerticalScrollPercent) %, in sight: $($scroll.Current.VerticalViewSize) %"
        if ($scroll.Current.VerticalScrollPercent -lt 99) {
            # As a user does, with the wheel, over the title of the first column.
            $place = $form.Current.BoundingRectangle
            [Mouse]::SetCursorPos([int]$place.Left + 60, [int]$place.Top + 182) | Out-Null
            for ($i = 0; $i -lt 15; $i++) { [Mouse]::mouse_event(0x0800, 0, 0, -120, 0); Start-Sleep -Milliseconds 100 }
            Start-Sleep -Seconds 1
            Write-Host "after the wheel: $($scroll.Current.VerticalScrollPercent) %"
        }
    }
    $last = @($form.FindAll($descendants, (OfType 'ComboBox')))[-1].Current.BoundingRectangle
    $sliders = @(Get-Places $form 'Slider')
    # The form counts what goes past the window: compared with the window.
    $area = $window.Current.BoundingRectangle
    Write-Host "quality list: $last; sliders in sight: $($sliders.Count); window: $area"
    if ($last.IsEmpty -or $last.Width -le 0) { return 'out of sight' }
    if ($last.Right -gt $area.Right - 24) { return 'cut' }
    if (-not $sliders) { return 'below' }
    if ($last.Left -gt ($sliders | Measure-Object -Property Right -Maximum).Maximum) { return 'right' }
    if ($last.Top -ge ($sliders | Measure-Object -Property Bottom -Maximum).Maximum) { return 'below' }
    'over the sliders'
}

# The texts the window shows: labels, buttons and boxes of the settings, every
# choice of the lists, and the texts around the settings. (The buttons of the
# title bar are named by Windows, in its own language.)
function Get-Texts($window, $form) {
    $elements = @($form.FindAll($descendants, [System.Windows.Automation.Condition]::TrueCondition))
    $elements += @($window.FindAll($descendants, (OfType 'Text')))
    foreach ($combo in $form.FindAll($descendants, (OfType 'ComboBox'))) {
        $elements += @($combo.GetCurrentPattern([System.Windows.Automation.SelectionPattern]::Pattern).Current.GetSelection())
        if (-not $combo.Current.IsEnabled) { continue }
        $list = $combo.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern)
        $list.Expand()
        Start-Sleep -Milliseconds 500
        $elements += @($combo.FindAll($descendants, (OfType 'ListItem')))
        $list.Collapse()
        Start-Sleep -Milliseconds 300
    }
    $elements | ForEach-Object { $_.Current.Name } | Where-Object { $_ } | Sort-Object -Unique -CaseSensitive
}

[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
Write-Host "screen: $($screen.Width) x $($screen.Height)"
$file = (& $engine info | ConvertFrom-Json).settings_file
$before = if (Test-Path $file) { Get-Content $file -Raw } else { $null }

# The first final level, a name that comes from the engine.
$frontLeft = @{ en = 'Front left'; fr = 'Avant gauche'; de = 'Vorne links'; es = 'Delantero izquierdo' }

foreach ($language in 'en', 'fr', 'de', 'es') {
    $settings = (& $engine info | ConvertFrom-Json).settings
    $settings.language = $language
    New-Item -ItemType Directory -Force (Split-Path $file) | Out-Null
    $settings | ConvertTo-Json -Depth 5 | Set-Content $file
    $process = Start-Process -FilePath $App -PassThru
    try {
        for ($i = 0; $i -lt 120 -and $process.MainWindowHandle -eq 0; $i++) { Start-Sleep -Milliseconds 500; $process.Refresh() }
        if ($process.MainWindowHandle -eq 0) { throw 'the window did not open' }
        $window = $A::FromHandle($process.MainWindowHandle)
        $form = Get-Form $window
        Start-Sleep -Seconds 2
        Save-Screen "layout-$language"
        Check "${language}: every setting is visible without scrolling" (-not (Test-Scrolls $form))
        Check "${language}: three columns" ((Get-ThirdColumn $window $form) -eq 'right')
        Check "${language}: the channels are named in this language" ($null -ne $form.FindFirst($descendants, (New-Condition $A::NameProperty $frontLeft[$language])))
        if ($language -ne 'en') {
            $table = (& $engine strings --language $language | ConvertFrom-Json -AsHashtable).strings
            $translations = [System.Collections.Generic.HashSet[string]]::new([string[]] $table.Values)
            $texts = @(Get-Texts $window $form)
            $english = @($texts | Where-Object { $table.ContainsKey($_) -and -not $translations.Contains($_) })
            Write-Host "${language}: $($texts.Count) texts read: $($texts -join ' | ')"
            Check "${language}: the texts of the window were read" ($texts.Count -gt 40)
            Check "${language}: no text left in English: $($english -join ' | ')" ($english.Count -eq 0)
        }

        $transform = $window.GetCurrentPattern([System.Windows.Automation.TransformPattern]::Pattern)
        $transform.Resize(1000, 700)
        Start-Sleep -Seconds 1
        Check "${language}: the settings scroll in a low window" (Test-Scrolls $form)
        Check "${language}: the third column is below in a narrow window" ((Get-ThirdColumn $window $form) -eq 'below')
        Save-Screen "layout-$language-narrow"
        $transform.Resize(1360, 900)
        Start-Sleep -Seconds 1
        Check "${language}: three columns again" ((Get-ThirdColumn $window $form) -eq 'right')
    }
    catch {
        Save-Screen "layout-$language-failure"
        $problems += "${language}: $_"
    }
    finally {
        Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
        $process.WaitForExit(10000) | Out-Null
    }
}
if ($null -eq $before) { Remove-Item $file -ErrorAction SilentlyContinue } else { Set-Content $file $before -NoNewline }

if ($problems) {
    $problems | ForEach-Object { Write-Host "::error::$_" }
    exit 1
}
Write-Host 'All checks passed.'
