param(
    [Parameter(Mandatory)][string]$Executable,
    [Parameter(Mandatory)][System.Collections.IDictionary]$Windows,
    [string]$OutputDirectory = (Join-Path $PSScriptRoot "observations/$(Get-Date -Format 'yyyyMMdd-HHmmssfff')")
)

$ErrorActionPreference = 'Stop'
$culture = [Globalization.CultureInfo]::InvariantCulture
$executablePath = (Resolve-Path -LiteralPath $Executable).Path
if ($Windows.Count -eq 0) { throw 'Укажите хотя бы одно окно' }
foreach ($scenario in $Windows.Keys) {
    if ($scenario -cnotmatch '^[a-z0-9][a-z0-9_-]*$' -or
        $Windows[$scenario] -notmatch '^[1-9][0-9]*$') {
        throw 'Сценарий должен содержать безопасную метку и десятичный HWND'
    }
}
$output = New-Item -ItemType Directory -Path $OutputDirectory

function Read-Observation([string]$scenario, [string]$handle, [string]$snapshot) {
    $start = [Diagnostics.ProcessStartInfo]::new($executablePath, ('{0} "{1}"' -f $handle, $snapshot))
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $process = [Diagnostics.Process]::Start($start)
    try {
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        if (-not $process.WaitForExit(30000)) {
            $process.Kill()
            $process.WaitForExit()
            throw "$scenario — провайдер UI Automation не ответил за 30 секунд"
        }
        if ($process.ExitCode -ne 0) { throw "$scenario — $($stderr.Result.Trim())" }
        return [long]$stdout.Result.Trim()
    } finally { $process.Dispose() }
}

$rows = foreach ($scenario in $Windows.Keys) {
    $snapshot = Join-Path $output.FullName "$scenario.json"
    $duration = Read-Observation $scenario $Windows[$scenario] $snapshot
    $observation = Get-Content -LiteralPath $snapshot -Encoding UTF8 -Raw | ConvertFrom-Json
    $count = @($observation.elements).Count
    $named = @($observation.elements | Where-Object { -not [string]::IsNullOrWhiteSpace($_.name) }).Count
    $percent = if ($count) { 100 * $named / $count } else { 0 }
    [pscustomobject]@{
        scenario = $scenario
        app = $observation.windows[0].app
        duration_ms = ($duration / 1000).ToString('0.###', $culture)
        elements = $count
        named = $named
        named_percent = $percent.ToString('0.#', $culture)
        tree_quality = $observation.quality
        documents = @($observation.elements | Where-Object role -eq 'document').Count
    }
}
$csv = Join-Path $output.FullName 'measurements.csv'
$rows | Export-Csv -LiteralPath $csv -Encoding UTF8 -NoTypeInformation
Get-Item -LiteralPath $csv
