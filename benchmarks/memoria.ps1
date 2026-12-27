param([int]$ProcessId, [ValidateRange(1,600)][int]$Seconds = 10)
$ErrorActionPreference = 'Stop'
if ($ProcessId) { $app = Get-Process -Id $ProcessId }
else {
    $app = Get-Process -Name Sara
    if (@($app).Count -ne 1) { throw 'Especifique -ProcessId.' }
}
$cpu = $app.CPU
$samples = for ($i=0; $i -lt 5*$Seconds; $i++) {
    Start-Sleep -Milliseconds 200
    $app.Refresh()
    if ($app.HasExited) { throw 'A Sara foi fechada.' }
    $app.WorkingSet64
}
$stats = $samples | Measure-Object -Average -Maximum
[pscustomobject]@{
    Id=$app.Id
    MediaMiB=[math]::Round($stats.Average/1MB,2)
    MaximoAmostradoMiB=[math]::Round($stats.Maximum/1MB,2)
    PrivadoFinalMiB=[math]::Round($app.PrivateMemorySize64/1MB,2)
    CPUsegundos=[math]::Round(($app.CPU-$cpu),4)
}
