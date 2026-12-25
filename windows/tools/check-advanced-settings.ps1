# SPDX-License-Identifier: GPL-3.0-only
#
# check-advanced-settings.ps1 - starts the window, opens the advanced
# settings and checks, with the mouse and UI Automation, that every setting
# shows its tooltip, that nothing is cut on the right, that the work folder
# and the model path cannot be typed, and that "Choose…" opens the dialog to
# choose a folder. Used by the continuous integration, on an English Windows.
#
# Usage: pwsh tools/check-advanced-settings.ps1 -App dist\boost-voices\BoostVoices.exe -Screenshots FOLDER
#
# Exit code 0 when every check passed; otherwise the failed checks are printed.

param(
    [Parameter(Mandatory = $true)] [string] $App,
    [Parameter(Mandatory = $true)] [string] $Screenshots
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms, System.Drawing
Add-Type -Namespace Native -Name Mouse -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(uint flags, int dx, int dy, uint data, System.UIntPtr extra);
[DllImport("user32.dll")] public static extern bool SetForegroundWindow(System.IntPtr window);
'@
[Native.Mouse]::SetProcessDPIAware() | Out-Null
New-Item -ItemType Directory -Force $Screenshots | Out-Null

$A = [System.Windows.Automation.AutomationElement]
$descendants = [System.Windows.Automation.TreeScope]::Descendants
$children = [System.Windows.Automation.TreeScope]::Children
$problems = @()

function New-Condition($property, $value) { New-Object System.Windows.Automation.PropertyCondition($property, $value) }
function OfType([string] $name) { New-Condition $A::ControlTypeProperty ([System.Windows.Automation.ControlType]::$name) }
function Find($root, [string] $type, [string] $name) {
    $both = New-Object System.Windows.Automation.AndCondition((OfType $type), (New-Condition $A::NameProperty $name))
    for ($i = 0; $i -lt 40; $i++) {
        $found = $root.FindFirst($descendants, $both)
        if ($found) { return $found }
        Start-Sleep -Milliseconds 250
    }
    throw "not found: $type '$name'"
}
function Invoke-Button($button) { $button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke() }
function Move-Mouse([int] $x, [int] $y) {
    [Native.Mouse]::SetCursorPos($x, $y) | Out-Null
    [Native.Mouse]::mouse_event(1, 1, 0, 0, [UIntPtr]::Zero)
}
function Save-Screen([string] $name) {
    $area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $image = New-Object System.Drawing.Bitmap $area.Width, $area.Height
    $graphics = [System.Drawing.Graphics]::FromImage($image)
    $graphics.CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
    $image.Save((Join-Path $Screenshots "$name.png"))
    $graphics.Dispose(); $image.Dispose()
}
# The text of the tooltip shown by the program, or "".
function Get-Tooltip {
    $ours = New-Condition $A::ProcessIdProperty $process.Id
    foreach ($top in $A::RootElement.FindAll($children, $ours)) {
        foreach ($tip in $top.FindAll($descendants, (OfType 'ToolTip'))) {
            if ($tip.Current.Name) { return $tip.Current.Name }
            $text = $tip.FindFirst($descendants, (OfType 'Text'))
            if ($text) { return $text.Current.Name }
        }
    }
    return ''
}

$process = Start-Process -FilePath (Resolve-Path $App).Path -PassThru
try {
    for ($i = 0; $i -lt 120 -and $process.MainWindowHandle -eq 0; $i++) { Start-Sleep -Milliseconds 500; $process.Refresh() }
    if ($process.MainWindowHandle -eq 0) { throw 'the window did not open' }
    [Native.Mouse]::SetForegroundWindow($process.MainWindowHandle) | Out-Null
    $window = $A::FromHandle($process.MainWindowHandle)
    Start-Sleep -Seconds 3
    Save-Screen 'main'
    Invoke-Button (Find $window 'Button' 'Advanced settings…')
    $first = Find $window 'Slider' 'Voice loudness before compression'
    Start-Sleep -Seconds 1
    Save-Screen 'advanced'

    # The scroll bar area of the dialog: what is inside is not cut.
    $view = [System.Windows.Automation.TreeWalker]::ControlViewWalker.GetParent($first)
    $scroll = $view.GetCurrentPattern([System.Windows.Automation.ScrollPattern]::Pattern)
    $bounds = $view.Current.BoundingRectangle
    Write-Host "settings area: $bounds"

    $settings = @(
        @('Slider', 'Voice loudness before compression'), @('Slider', 'Compressor threshold'), @('Slider', 'Compression ratio'),
        @('Slider', 'Attack'), @('Slider', 'Release'), @('Slider', 'Final voice loudness'), @('Slider', 'Voice limiter threshold'),
        @('Slider', 'Voice peak level'), @('Slider', 'Ducking: longest pause within dialogue'), @('Slider', 'Ducking: fade-down time'),
        @('Slider', 'Ducking: fade-up time'), @('Edit', 'Name of the new track'), @('Edit', 'Work folder'), @('Edit', 'Separation model'))
    $number = 0
    foreach ($setting in $settings) {
        $number++
        $element = Find $window $setting[0] $setting[1]
        $box = $element.Current.BoundingRectangle
        # Scrolls down until the setting is well inside the area.
        for ($i = 0; $i -lt 20 -and $scroll.Current.VerticallyScrollable -and ($box.IsEmpty -or $box.Bottom -gt $bounds.Bottom - 10) -and $scroll.Current.VerticalScrollPercent -lt 100; $i++) {
            $scroll.Scroll([System.Windows.Automation.ScrollAmount]::NoAmount, [System.Windows.Automation.ScrollAmount]::SmallIncrement)
            Start-Sleep -Milliseconds 300
            $box = $element.Current.BoundingRectangle
        }
        if ($box.Right -gt $bounds.Right) { $problems += "$($setting[1]): cut on the right" }
        $y = [int]($box.Top + $box.Height / 2)
        # Over the label, then over the control itself: its thumb for a slider.
        $x = $box.Left + $box.Width / 2
        if ($setting[0] -eq 'Slider') {
            $range = $element.GetCurrentPattern([System.Windows.Automation.RangeValuePattern]::Pattern).Current
            $x = $box.Left + 10 + ($box.Width - 20) * ($range.Value - $range.Minimum) / ($range.Maximum - $range.Minimum)
        }
        foreach ($place in @(@('label', [int]($bounds.Left + 30)), @('control', [int]$x))) {
            Move-Mouse ([int]$bounds.Left + 5) ([int]$bounds.Top - 40)
            Start-Sleep -Milliseconds 700
            # A few small moves, like a hand on the mouse: Windows sometimes
            # drops a single simulated one.
            $text = ''
            for ($i = 0; $i -lt 24 -and -not $text; $i++) {
                Move-Mouse ($place[1] + $i % 3) $y
                Start-Sleep -Milliseconds 250
                $text = Get-Tooltip
            }
            Write-Host "$($setting[1]) [$($place[0])]: $text"
            if (-not $text) { $problems += "$($setting[1]): no tooltip over the $($place[0])" }
            if ($place[0] -eq 'control') { Save-Screen ('tooltip-{0:00}' -f $number) }
        }
    }

    foreach ($name in 'Work folder', 'Separation model') {
        $value = (Find $window 'Edit' $name).GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current
        Write-Host "${name}: $($value.Value)"
        if (-not $value.IsReadOnly) { $problems += "${name}: can be typed" }
        if (-not $value.Value) { $problems += "${name}: empty" }
    }

    Invoke-Button (Find $window 'Button' 'Choose the work folder')
    $opened = $false
    for ($i = 0; $i -lt 40 -and -not $opened; $i++) {
        Start-Sleep -Milliseconds 500
        foreach ($top in $A::RootElement.FindAll([System.Windows.Automation.TreeScope]::Subtree -band 7, (New-Condition $A::ClassNameProperty '#32770'))) { $opened = $true }
    }
    Save-Screen 'folder'
    if ($opened) { Write-Host 'ok: the dialog to choose a folder opens' } else { $problems += 'the dialog to choose a folder did not open' }
}
catch {
    Save-Screen 'failure'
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
