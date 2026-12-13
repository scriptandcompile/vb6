<#
Captures a Windows-VM application window's client area and saves it as a PNG.

Usage:
  powershell -NoProfile -ExecutionPolicy Bypass -File capture-client.ps1 -Exe basic_label.exe -Png basic_label.png

The VB6 form window is found by enumerating the launched process's top-level
windows: the form's class is ThunderRT6FormDC, and its client area is the form's
size, which is what the visual harness compares the host captures against.

The client area is read two ways: PrintWindow(PW_CLIENTONLY | PW_RENDERFULLCONTENT)
renders the window into an off-screen bitmap, and BitBlt from the window's client
DC reads what the desktop has already painted. PrintWindow is preferred; if that
capture comes back blank (the window never painted), the BitBlt copy is used.
#>
param(
    [Parameter(Mandatory = $true)] [string] $Exe,
    [Parameter(Mandatory = $true)] [string] $Png,
    [int] $ShowWaitMs = 12000,
    [ValidateSet('auto', 'print', 'bitblt')] [string] $Method = 'auto'
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$native = @'
namespace WinCapture {
    using System;
    using System.Text;
    using System.Runtime.InteropServices;

    public struct Rect { public int Left, Top, Right, Bottom; }

    public static class Native {
        public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr ctx);
        [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc cb, IntPtr ctx);
        [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
        [DllImport("user32.dll", CharSet=CharSet.Auto)] public static extern int GetClassName(IntPtr hWnd, StringBuilder text, int max);
        [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hWnd, out Rect r);
        [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
        [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
        [DllImport("user32.dll")] public static extern IntPtr GetDC(IntPtr hwnd);
        [DllImport("user32.dll")] public static extern int ReleaseDC(IntPtr hwnd, IntPtr hdc);
        [DllImport("gdi32.dll")] public static extern IntPtr CreateCompatibleDC(IntPtr hdc);
        [DllImport("gdi32.dll")] public static extern IntPtr CreateCompatibleBitmap(IntPtr hdc, int w, int h);
        [DllImport("gdi32.dll")] public static extern IntPtr SelectObject(IntPtr hdc, IntPtr obj);
        [DllImport("gdi32.dll")] public static extern bool DeleteDC(IntPtr hdc);
        [DllImport("gdi32.dll")] public static extern bool DeleteObject(IntPtr obj);
        [DllImport("gdi32.dll")] public static extern bool BitBlt(IntPtr hdc, int x, int y, int cx, int cy, IntPtr src, int sx, int sy, uint rop);
    }
}
'@
Add-Type -TypeDefinition $native

$script:target = 0
$script:windows = New-Object System.Collections.ArrayList
$callback = [WinCapture.Native+EnumWindowsProc] {
    param([IntPtr] $hWnd, [IntPtr] $ctx)
    $procId = [uint32] 0
    [void] [WinCapture.Native]::GetWindowThreadProcessId($hWnd, [ref] $procId)
    if ($procId -eq $script:target) {
        $class = New-Object System.Text.StringBuilder 256
        [void] [WinCapture.Native]::GetClassName($hWnd, $class, 256)
        $rect = New-Object WinCapture.Rect
        [void] [WinCapture.Native]::GetClientRect($hWnd, [ref] $rect)
        [void] $script:windows.Add([pscustomobject]@{
            Handle = $hWnd
            Class  = $class.ToString()
            Width  = $rect.Right
            Height = $rect.Bottom
        })
    }
    return $true
}

function Capture-Bitmap([IntPtr] $hwnd, [int] $width, [int] $height, [bool] $viaPrint) {
    $reference = [WinCapture.Native]::GetDC([IntPtr]::Zero)
    $memory = [WinCapture.Native]::CreateCompatibleDC($reference)
    $bitmap = [WinCapture.Native]::CreateCompatibleBitmap($reference, $width, $height)
    $original = [WinCapture.Native]::SelectObject($memory, $bitmap)
    if ($viaPrint) {
        # PW_CLIENTONLY (1) | PW_RENDERFULLCONTENT (2): client area, DWM-composited.
        [void] [WinCapture.Native]::PrintWindow($hwnd, $memory, 3)
    } else {
        $client = [WinCapture.Native]::GetDC($hwnd)
        # SRCCOPY
        [void] [WinCapture.Native]::BitBlt($memory, 0, 0, $width, $height, $client, 0, 0, 0x00CC0020)
        [void] [WinCapture.Native]::ReleaseDC($hwnd, $client)
    }
    [void] [WinCapture.Native]::SelectObject($memory, $original)
    [void] [WinCapture.Native]::DeleteDC($memory)
    [void] [WinCapture.Native]::ReleaseDC([IntPtr]::Zero, $reference)
    return [System.Drawing.Bitmap]::FromHbitmap($bitmap)
}

function Test-Blank([System.Drawing.Bitmap] $bitmap) {
    # A capture that never painted stays a uniform field.
    $first = $bitmap.GetPixel(0, 0).ToArgb()
    for ($y = 0; $y -lt $bitmap.Height; $y += 3) {
        for ($x = 0; $x -lt $bitmap.Width; $x += 3) {
            if ($bitmap.GetPixel($x, $y).ToArgb() -ne $first) { return $false }
        }
    }
    return $true
}

$exePath = if ([IO.Path]::IsPathRooted($Exe)) { $Exe } else { Join-Path (Get-Location) $Exe }
$pngPath = if ([IO.Path]::IsPathRooted($Png)) { $Png } else { Join-Path (Get-Location) $Png }
$exePath = [IO.Path]::GetFullPath($exePath)
$pngPath = [IO.Path]::GetFullPath($pngPath)

$proc = Start-Process -FilePath $exePath -PassThru
try {
    $form = $null
    $deadline = (Get-Date).AddMilliseconds($ShowWaitMs)
    while ((Get-Date) -lt $deadline -and $null -eq $form) {
        $script:target = [uint32] $proc.Id
        $script:windows.Clear()
        [void] [WinCapture.Native]::EnumWindows($callback, [IntPtr]::Zero)
        $form = $script:windows | Where-Object { $_.Width -gt 0 -and $_.Height -gt 0 } |
            Sort-Object { $_.Width * $_.Height } -Descending | Select-Object -First 1
        if ($null -eq $form) { Start-Sleep -Milliseconds 150 }
    }
    if ($null -eq $form) { throw "no form window for $exePath" }

    # HWND_TOPMOST (-1), SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE (0x33): the BitBlt
    # path reads a painted surface, so keep the form above its siblings.
    [void] [WinCapture.Native]::SetWindowPos($form.Handle, [IntPtr] (-1), 0, 0, 0, 0, 0x33)
    Start-Sleep -Milliseconds 250

    $used = 'print'
    $bitmap = Capture-Bitmap $form.Handle $form.Width $form.Height ($Method -ne 'bitblt')
    if ($Method -eq 'auto' -and (Test-Blank $bitmap)) {
        $bitmap.Dispose()
        $used = 'bitblt'
        $bitmap = Capture-Bitmap $form.Handle $form.Width $form.Height $false
    }
    $blank = Test-Blank $bitmap
    $bitmap.Save($pngPath, [System.Drawing.Imaging.ImageFormat]::Png)
    $bitmap.Dispose()
    Write-Output ('captured {0} {1}x{2} method={3} blank={4} -> {5}' -f `
        $form.Class, $form.Width, $form.Height, $used, $blank, $pngPath)
} finally {
    if (-not $proc.HasExited) { $proc.Kill() }
    $proc.WaitForExit(1000) | Out-Null
}
