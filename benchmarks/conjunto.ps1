$ErrorActionPreference='Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    if (!(Test-Path target/old-engine/whisper-cli.exe)) {
        throw 'Para comparar com a versão anterior, coloque o whisper-cli.exe 1.7.6 original com suas DLLs em target/old-engine.'
    }
    if (Test-Path target/mingw64/bin/as.exe) { $env:Path="$PWD\target\mingw64\bin;$env:Path" }
    cargo build --features bench-voice --release --locked
    if ($LASTEXITCODE) {throw 'Erro ao compilar'}
    $results=foreach ($i in 0..3) {
        $proc=Start-Process .\target\release\sara.exe -ArgumentList "--bench-voice $i" -PassThru -Wait
        if ($proc.ExitCode) {throw "Erro na amostra $i"}
        $rows=Import-Csv "target/voz-$i.csv"
        if ($rows.Count -ne 2 -or $rows[0].texto -cne $rows[1].texto) {throw "Verifique a amostra $i"}
        $rows
    }
    $results | Export-Csv target/voz.csv -NoTypeInformation
    if ($results | Where-Object { [long]$_.total_bytes -ge 68000000 }) {throw 'Pico acima do limite de 68 MB'}
    $results | Format-Table
} finally { Pop-Location }
