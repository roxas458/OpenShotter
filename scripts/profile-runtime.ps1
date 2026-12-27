param(
    [ValidateRange(1, 86400)][int]$Seconds = 300,
    [string]$ProcessName = "openshotter"
)
$ErrorActionPreference = "Stop"
$p = Get-Process -Name $ProcessName -ErrorAction Stop | Select-Object -First 1
$cpuStart = $p.CPU
$wall = [Diagnostics.Stopwatch]::StartNew()
$peak = $p.WorkingSet64
$min = $peak
$max = $peak
while ($wall.Elapsed.TotalSeconds -lt $Seconds) {
    Start-Sleep -Milliseconds 500
    $p.Refresh()
    if ($p.HasExited) { throw "OpenShotter exited during profiling." }
    $ws = [int64]$p.WorkingSet64
    $min = [Math]::Min($min, $ws)
    $max = [Math]::Max($max, $ws)
}
$wall.Stop()
$p.Refresh()
$cpuSeconds = $p.CPU - $cpuStart
$cores = [Environment]::ProcessorCount
$cpuPercent = 100.0 * $cpuSeconds / $wall.Elapsed.TotalSeconds
[pscustomobject]@{
    Process = $p.ProcessName
    DurationSeconds = [Math]::Round($wall.Elapsed.TotalSeconds, 1)
    AverageCpuPercentOfOneCore = [Math]::Round($cpuPercent, 3)
    AverageCpuPercentOfSystem = [Math]::Round(($cpuPercent / $cores), 3)
    WorkingSetStartMB = [Math]::Round(($peak / 1MB), 1)
    WorkingSetMinMB = [Math]::Round(($min / 1MB), 1)
    WorkingSetMaxMB = [Math]::Round(($max / 1MB), 1)
} | Format-List
