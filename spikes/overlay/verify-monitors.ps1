param([Parameter(Mandatory)][string]$Executable)

$ErrorActionPreference = 'Stop'
$exe = (Resolve-Path -LiteralPath $Executable).Path
Add-Type -AssemblyName System.Drawing
Add-Type -Path (Join-Path $PSScriptRoot 'MonitorCapture.cs') -ReferencedAssemblies System.Drawing

$green = [Drawing.Color]::FromArgb(32, 128, 80)
$blue = [Drawing.Color]::FromArgb(231, 242, 255)

function Test-Cyan([Drawing.Color]$color) {
    return $color.R -le 8 -and $color.G -ge 200 -and $color.B -ge 220
}

function Test-Outline($image) {
    $middleX = [int]($image.Width / 2)
    $middleY = [int]($image.Height / 2)
    $edges = @(
        @(1, 0, 1, $middleY), @(-1, 0, ($image.Width - 2), $middleY),
        @(0, 1, $middleX, 1), @(0, -1, $middleX, ($image.Height - 2))
    )
    foreach ($edge in $edges) {
        $dx, $dy, $x, $y = $edge
        if (Test-Cyan ($image.GetPixel($x - $dx, $y - $dy))) { return $false }
        if (@(0..2 | Where-Object {
            Test-Cyan ($image.GetPixel($x + $dx * $_, $y + $dy * $_))
        }).Count -eq 0) { return $false }
    }
    return $true
}

function Test-Capture($targets, $card, [bool]$excluded) {
    foreach ($target in $targets) {
        $x, $y, $width, $height = $target[2..5] | ForEach-Object { [int]$_ }
        $image = [MonitorCapture]::Capture($x - 2, $y - 2, $width + 4, $height + 4)
        try {
            if ($excluded) {
                if (-not [MonitorCapture]::IsSolid($image, $green)) { return $false }
            } elseif (-not (Test-Outline $image)) { return $false }
        } finally { $image.Dispose() }
    }
    $sample = [MonitorCapture]::Capture([int]$card[1], [int]$card[2], 1, 1)
    try {
        $expected = if ($excluded) { $green } else { $blue }
        return $sample.GetPixel(0, 0).ToArgb() -eq $expected.ToArgb()
    } finally { $sample.Dispose() }
}

function Read-Marker($process, [string]$marker) {
    do {
        $read = $process.StandardOutput.ReadLineAsync()
        if (-not $read.Wait(12000) -or $null -eq $read.Result) { throw "Нет отметки $marker" }
        Write-Output $read.Result
    } until ($read.Result -eq $marker)
}

function Confirm-Capture($targets, $card, [bool]$excluded) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        if (Test-Capture $targets $card $excluded) { return }
        Start-Sleep -Milliseconds 250
    } until ($timer.Elapsed.TotalSeconds -ge 12)
    throw "Снимок не совпал с эталоном. Исключение окон: $excluded"
}

$start = [Diagnostics.ProcessStartInfo]::new($exe, '--verify-monitors')
$start.UseShellExecute = $false
$start.CreateNoWindow = $true
$start.RedirectStandardInput = $true
$start.RedirectStandardOutput = $true
$process = [Diagnostics.Process]::Start($start)
try {
    $lines = @(Read-Marker $process 'ready')
    Write-Output $lines
    $targets = @($lines | Where-Object { $_ -like 'target *' } | ForEach-Object { ,($_.Split()) })
    $card = ($lines | Where-Object { $_ -like 'card *' } | Select-Object -Last 1) -split ' '
    if ($targets.Count -lt 2 -or $card.Count -ne 3) { throw 'Нужны два дисплея и карточка' }
    Confirm-Capture $targets $card $false
    Write-Output 'PASS контрольный снимок и границы обводки'
    $process.StandardInput.WriteLine('exclude')
    Read-Marker $process 'excluded'
    Confirm-Capture $targets $card $true
    Write-Output 'PASS те же области без окон подсказки'
} finally {
    if (-not $process.HasExited) { $process.Kill(); $process.WaitForExit() }
    $process.Dispose()
}
