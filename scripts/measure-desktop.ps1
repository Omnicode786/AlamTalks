param(
    [Parameter(Mandatory)][int]$ProcessId,
    [ValidateRange(5, 60)][int]$Seconds = 20,
    [Parameter(Mandatory)][string]$OutputPath
)
$ErrorActionPreference = 'Stop'
$initial = Get-Process -Id $ProcessId
if ($initial.ProcessName -ine 'AlamTalk') { throw 'Select the packaged AlamTalk process' }
$started = [Diagnostics.Stopwatch]::StartNew()
$initialCpu = $initial.TotalProcessorTime.TotalSeconds
$samples = @()
for ($sample = 0; $sample -lt $Seconds; $sample++) {
    Start-Sleep -Seconds 1
    $process = Get-Process -Id $ProcessId
    $samples += [ordered]@{
        elapsed_seconds = $started.Elapsed.TotalSeconds
        cpu_seconds = $process.TotalProcessorTime.TotalSeconds - $initialCpu
        working_set_mb = [Math]::Round($process.WorkingSet64 / 1MB, 2)
        private_mb = [Math]::Round($process.PrivateMemorySize64 / 1MB, 2)
        threads = $process.Threads.Count
        handles = $process.HandleCount
    }
}
$last = $samples[-1]
$report = [ordered]@{
    process_id = $ProcessId
    executable = $initial.Path
    duration_seconds = $last.elapsed_seconds
    logical_processors = [Environment]::ProcessorCount
    cpu_percent_one_core = [Math]::Round(100 * $last.cpu_seconds / $last.elapsed_seconds, 2)
    cpu_percent_machine = [Math]::Round(100 * $last.cpu_seconds / $last.elapsed_seconds / [Environment]::ProcessorCount, 2)
    peak_sampled_working_set_mb = ($samples | Measure-Object working_set_mb -Maximum).Maximum
    samples = $samples
    limitation = 'Process samples only; does not establish frame time, GPU utilization, power or call quality.'
}
$report | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $OutputPath -Encoding utf8
$report | Select-Object process_id, duration_seconds, cpu_percent_one_core, cpu_percent_machine, peak_sampled_working_set_mb
