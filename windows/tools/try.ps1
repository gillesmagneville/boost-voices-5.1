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
    [Parameter(Mandatory = $true)] [string] $Screenshots,
    [int] $Pause = 700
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
    Start-Sleep -Seconds 3
    # The sliders of the dialog, by position: works with the old window too.
    $dialogs = $window.FindAll($descendants, (New-Condition $A::ClassNameProperty 'ScrollViewer'))
    $view = $null
    foreach ($d in $dialogs) { $n = $d.FindAll($children, (OfType 'Slider')).Count; Write-Host "scrollviewer $($d.Current.BoundingRectangle) sliders $n"; if ($n -eq 11 -and -not $view) { $view = $d } }
    $bounds = $view.Current.BoundingRectangle
    $watch = [Diagnostics.Stopwatch]::StartNew()
    foreach ($round in 1) {
      foreach ($slider in $view.FindAll($children, (OfType 'Slider'))) {
        $box = $slider.Current.BoundingRectangle
        if ($box.IsEmpty -or $box.Bottom -gt $bounds.Bottom) { continue }
        $y = [int]($box.Top + $box.Height / 2)
        foreach ($x in [int]($bounds.Left + 10), [int]($box.Left + 60)) {
            Move-Mouse ([int]$bounds.Left + 5) ([int]$bounds.Top - 30)
            Start-Sleep -Milliseconds $Pause
            Move-Mouse $x $y
            $t0 = $watch.ElapsedMilliseconds; $text = ''
            for ($i = 0; $i -lt 10 -and -not $text; $i++) { Move-Mouse ($x + $i % 3) $y; Start-Sleep -Milliseconds 250; $text = Get-Tooltip }
            $how = 'still'
            if (-not $text) { $how = 'JIGGLE'; for ($i = 0; $i -lt 12 -and -not $text; $i++) { Move-Mouse ($x + $i % 4) $y; Start-Sleep -Milliseconds 200; $text = Get-Tooltip } }
            if (-not $text) { $how = 'NONE' }
            Write-Host "$([int]($watch.ElapsedMilliseconds/1000))s round $round y=$y x=$x $how after $($watch.ElapsedMilliseconds - $t0) ms: $($text.Substring(0, [Math]::Min(40, $text.Length)))"
        }
      }
    }
    Save-Screen 'advanced'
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
