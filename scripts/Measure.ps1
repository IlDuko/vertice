param([Parameter(Mandatory)][int]$ProcessId,[ValidateRange(5,300)][int]$Seconds=30)
$ErrorActionPreference = 'Stop'
function Read-VerticeGpu {
    $values = @{}
    $engines = Get-CimInstance -ClassName Win32_PerfRawData_GPUPerformanceCounters_GPUEngine -Filter "Name LIKE 'pid_$($ProcessId)_%'" -ErrorAction SilentlyContinue
    foreach ($engine in $engines) {
        $values[$engine.Name] = $engine
    }
    return $values
}
$process = Get-Process -Id $ProcessId
if ($process.ProcessName -notlike 'vertice*') { throw 'Indica el identificador de Vértice' }
$first = Read-VerticeGpu
$process.Refresh()
$cpuStart = $process.TotalProcessorTime.TotalSeconds
$watch = [Diagnostics.Stopwatch]::StartNew()
$memory = for ($sample = 0; $sample -lt $Seconds; $sample++) {
    Start-Sleep -Milliseconds 1000
    $process.Refresh()
    if ($process.HasExited) { throw 'La aplicación se cerró durante la medición' }
    $process.WorkingSet64 / 1MB
}
$used = $process.TotalProcessorTime.TotalSeconds - $cpuStart
$watch.Stop()
$last = Read-VerticeGpu
$busy = foreach ($id in $last.Keys) {
    if ($first.ContainsKey($id)) {
        $delta = [double]$last[$id].RunningTime - [double]$first[$id].RunningTime
        $elapsed = [double]$last[$id].Timestamp_Sys100NS - [double]$first[$id].Timestamp_Sys100NS
        if ($elapsed -gt 0 -and $delta -ge 0) {100 * $delta / $elapsed}
    }
}
$cpu = 100 * $used / $watch.Elapsed.TotalSeconds
$memoryStats = $memory | Measure-Object -Average -Minimum -Maximum
[PSCustomObject]@{
    DurationSeconds = [Math]::Round($watch.Elapsed.TotalSeconds,3)
    LogicalProcessors = [Environment]::ProcessorCount
    CPUPercent = [Math]::Round($cpu/[Environment]::ProcessorCount,4)
    CPUOneCorePercent = [Math]::Round($cpu,4)
    AverageMiB = [Math]::Round($memoryStats.Average,2)
    MinMiB = [Math]::Round($memoryStats.Minimum,2)
    MaxMiB = [Math]::Round($memoryStats.Maximum,2)
    PrivateMiB = [Math]::Round($process.PrivateMemorySize64/1MB,2)
    GPUEngines = @($busy).Count
    GPUBusiestPercent = if ($null -ne $busy) {[Math]::Round(($busy | Measure-Object -Maximum).Maximum,5)} else {$null}
    Handles = $process.HandleCount
}
