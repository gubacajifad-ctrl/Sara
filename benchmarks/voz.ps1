#requires -Version 7
param([switch]$Original, [string]$Wav="benchmarks/fala.wav")
$Models = if ($Original) { @("voz/modelos/base.bin") } else { @("voz/modelos/base-q8.bin","voz/modelos/tiny-q5.bin") }
$ErrorActionPreference="Stop"
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    if (!(Test-Path -LiteralPath $Wav)) { throw "Informe um WAV de teste com -Wav." }
    foreach ($model in $Models) {
        $config = [Diagnostics.ProcessStartInfo]::new((Resolve-Path voz/sara-voz.exe).Path)
        $config.UseShellExecute = $false
        $config.CreateNoWindow = $true
        $config.RedirectStandardOutput = $true
        $config.StandardOutputEncoding = [Text.Encoding]::UTF8
        $options = @('-m',$model,'-l','pt','-nt','-np','-sns','-t','3','-bs','1','-bo','1','-nf','-ac','640','-f',$Wav)
        if (!$Original) { $options += "-fa" }
        foreach ($arg in $options) {
            $config.ArgumentList.Add($arg)
        }
        $sw=[Diagnostics.Stopwatch]::StartNew()
        $proc=[Diagnostics.Process]::Start($config)
        $text=$proc.StandardOutput.ReadToEndAsync()
        $peak=0
        while (!$proc.WaitForExit(40)) {
            $proc.Refresh()
            if(!$proc.HasExited){$peak=[math]::Max($peak,$proc.PeakWorkingSet64)}
        }
        if ($proc.ExitCode -ne 0) {throw "Falha no Whisper com $model"}
        [pscustomobject]@{Modelo=$model;PicoMiB=[math]::Round($peak/1MB,2);Segundos=[math]::Round($sw.Elapsed.TotalSeconds,2);Texto=$text.Result.Trim()}
        $proc.Dispose()
    }
} finally {Pop-Location}


