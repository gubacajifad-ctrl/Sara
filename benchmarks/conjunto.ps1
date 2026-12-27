$ErrorActionPreference='Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $old = "target/release040/sara-voz.exe"
    if (!(Test-Path $old)) { throw "Copie o motor de voz da versão 0.4.0 para $old antes de comparar." }
    if ((Get-FileHash $old).Hash -eq (Get-FileHash voz/sara-voz.exe).Hash) {throw "Os motores são idênticos."}
    if (Test-Path target/mingw64/bin/as.exe) { $env:Path="$PWD\target\mingw64\bin;$env:Path" }
    cargo build --features bench-voice --release --locked
    if ($LASTEXITCODE) {throw 'Erro ao compilar'}
    $results=foreach ($round in 1..2) {
        $order=if ($round -eq 1){0..3}else{3..0}
        $extra=if ($round -eq 2){" --reverse"}else{""}
        foreach ($i in $order) {
            $proc=Start-Process -WindowStyle Hidden .\target\release\sara.exe -ArgumentList "--bench-voice $i$extra" -PassThru -Wait
            if ($proc.ExitCode) {throw "Erro na amostra $i"}
            $rows=Import-Csv "target/voz-$i.csv"
            if ($rows.Count -ne 2 -or $rows[0].texto -cne $rows[1].texto) {throw "Verifique a amostra $i"}
            $rows | Select-Object @{Name="rodada";Expression={$round}},*
        }
    }
    $results | Export-Csv target/voz.csv -NoTypeInformation
    if ($results | Where-Object { [long]$_.total_bytes -ge 68000000 }) {throw 'Pico acima do limite de 68 MB'}
    $results | Format-Table
} finally { Pop-Location }
