$ErrorActionPreference = 'Stop'

# Locate ffmpeg
$ffmpeg = (Get-Command ffmpeg -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
if (-not $ffmpeg) {
    $cand = Join-Path $env:LOCALAPPDATA 'Microsoft\WinGet\Links\ffmpeg.exe'
    if (Test-Path $cand) { $ffmpeg = $cand }
}
if (-not $ffmpeg) {
    $found = Get-ChildItem -Path (Join-Path $env:LOCALAPPDATA 'Microsoft\WinGet\Packages') -Filter 'ffmpeg.exe' -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty FullName
    if ($found) { $ffmpeg = $found }
}
if (-not $ffmpeg) { throw "ffmpeg.exe not found" }
Write-Host "Using ffmpeg: $ffmpeg"

New-Item -ItemType Directory -Force -Path 'target\demos' | Out-Null

# Win32 helper to get exact window rectangle & bring to front
Add-Type @"
using System;
using System.Runtime.InteropServices;
public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }
public static class Win32Helper {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);
}
"@
[Win32Helper]::SetProcessDPIAware() | Out-Null

function Post-Ui($obj) {
    $json = $obj | ConvertTo-Json -Compress
    try {
        Invoke-RestMethod -Uri 'http://127.0.0.1:9455/api/v1/ui' -Method Post -ContentType 'application/json' -Body $json | Out-Null
    } catch {
        Write-Warning "UI POST failed: $_"
    }
}

$env:OPENSYNTH_AI_ROUTER = '127.0.0.1:9455'
$proc = Start-Process -FilePath (Resolve-Path 'target\release\opensynth-standalone.exe') -PassThru

try {
    # Wait for AI Router health endpoint
    $ready = $false
    for ($i = 0; $i -lt 50; $i++) {
        Start-Sleep -Milliseconds 200
        try {
            $h = Invoke-RestMethod -Uri 'http://127.0.0.1:9455/api/v1/health' -TimeoutSec 1
            if ($h.status -eq 'ok') { $ready = $true; break }
        } catch {}
    }
    if (-not $ready) { throw "opensynth-standalone AI Router did not become ready" }
    Write-Host "AI Router ready!"

    # Wait for window handle
    $hwnd = [IntPtr]::Zero
    for ($i = 0; $i -lt 30; $i++) {
        $proc.Refresh()
        if ($proc.MainWindowHandle -ne [IntPtr]::Zero) {
            $hwnd = $proc.MainWindowHandle
            break
        }
        Start-Sleep -Milliseconds 150
    }
    if ($hwnd -eq [IntPtr]::Zero) { throw "Could not find OpenSynth main window handle" }

    # Keep natural full window size (SWP_NOSIZE = 0x0001 | SWP_SHOWWINDOW = 0x0040) and bring topmost!
    [Win32Helper]::SetWindowPos($hwnd, [IntPtr](-1), 30, 20, 0, 0, 0x0041) | Out-Null
    [Win32Helper]::SetForegroundWindow($hwnd) | Out-Null
    Start-Sleep -Milliseconds 600

    $winTitle = $proc.MainWindowTitle
    if (-not $winTitle) { $winTitle = 'OpenSynth' }
    Write-Host "Capturing window by title: '$winTitle'"

    $skins = @(
        @{ id='01'; name='LiquidGlass'; preset=1; cutoffNode=8; cutoffParam=0 },
        @{ id='02'; name='Reason3dRack'; preset=0; cutoffNode=4; cutoffParam=0 },
        @{ id='03'; name='VitalSerumPrecision'; preset=2; cutoffNode=4; cutoffParam=0 },
        @{ id='04'; name='SwissMinimalist'; preset=3; cutoffNode=4; cutoffParam=0 },
        @{ id='05'; name='CyberBioluminescent'; preset=1; cutoffNode=7; cutoffParam=0 }
    )

    foreach ($s in $skins) {
        $outFile = "target\demos\demo_$($s.id)_$($s.name).mp4"
        Write-Host "Recording $($s.name) -> $outFile ..."

        Post-Ui @{ action='SetTheme'; theme=$s.name }
        Post-Ui @{ action='LoadFactoryPreset'; index=$s.preset }
        Start-Sleep -Milliseconds 350

        [Win32Helper]::SetForegroundWindow($hwnd) | Out-Null

        # Start 6-second H.264 30fps recording of the full OpenSynth window by title (DPI-safe!)
        $ffArgs = @(
            '-y', '-f', 'gdigrab', '-framerate', '30',
            '-t', '6', '-i', "title=$winTitle",
            '-vf', 'pad=ceil(iw/2)*2:ceil(ih/2)*2',
            '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '21',
            '-pix_fmt', 'yuv420p', '-movflags', '+faststart',
            $outFile
        )
        $ffProc = Start-Process -FilePath $ffmpeg -ArgumentList $ffArgs -NoNewWindow -PassThru

        # Drive live expressive touch + rotary knob sweeps + preset switch while recording!
        Start-Sleep -Milliseconds 300
        Post-Ui @{ action='TouchDown'; x=0.22; y=0.25; z=0.55 }
        for ($step = 0; $step -lt 18; $step++) {
            $t = $step / 17.0
            $x = 0.22 + $t * 0.56
            $y = 0.25 + [Math]::Sin($t * 3.14159) * 0.65
            $z = 0.45 + $t * 0.50
            $cutoff = 350.0 + $t * 4800.0
            Post-Ui @{ action='TouchMove'; x=$x; y=$y; z=$z }
            Post-Ui @{ action='SetParam'; node_id=$s.cutoffNode; param_id=$s.cutoffParam; value=$cutoff }
            Start-Sleep -Milliseconds 140
        }
        # Switch preset mid-demo to show cables & modules reconfiguring live!
        $nextPreset = ($s.preset + 1) % 4
        Post-Ui @{ action='LoadFactoryPreset'; index=$nextPreset }
        Start-Sleep -Milliseconds 250
        Post-Ui @{ action='TouchDown'; x=0.45; y=0.65; z=0.85 }
        for ($step = 0; $step -lt 10; $step++) {
            $t = $step / 9.0
            Post-Ui @{ action='TouchMove'; x=(0.45 + $t * 0.30); y=(0.65 - $t * 0.40); z=(0.85 - $t * 0.25) }
            Start-Sleep -Milliseconds 140
        }
        Post-Ui @{ action='TouchUp' }

        $ffProc.WaitForExit()
        if (-not (Test-Path $outFile) -or (Get-Item $outFile).Length -lt 5000) {
            throw "ffmpeg output missing/too small for $($s.name)"
        }
        # Extract 1 preview frame at t=2.0s for visual inspection (without PowerShell stderr-stop)
        $pngFile = "target\demos\preview_$($s.id)_$($s.name).png"
        Start-Process -FilePath $ffmpeg -ArgumentList @('-y', '-ss', '2.0', '-i', $outFile, '-frames:v', '1', $pngFile) -NoNewWindow -Wait
        Write-Host "Recorded $outFile ($([Math]::Round((Get-Item $outFile).Length / 1KB)) KB)"
    }
} finally {
    if ($proc -and -not $proc.HasExited) {
        $proc.Kill()
    }
}
Write-Host "ALL_5_DEMOS_RECORDED=OK"
