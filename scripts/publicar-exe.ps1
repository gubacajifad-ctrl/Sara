$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    if (Test-Path target/mingw64/bin/as.exe) { $env:Path="$PWD\target\mingw64\bin;$env:Path" }
    $files = @('sara-voz.exe','modelos/base-q8.bin','modelos/tiny-q5.bin','modelos/base.bin','LICENSE.txt')
    $env:SARA_PAYLOAD=($files | ForEach-Object {
        $file=Get-Item -LiteralPath "voz/$_"
        "$($file.Length):$((Get-FileHash $file).Hash.ToLowerInvariant())"
    }) -join ','
    cargo rustc --release --features portable --locked -- -C strip=symbols "--remap-path-prefix=$PWD=."
    if ($LASTEXITCODE) {throw 'Falha na compilação'}
    New-Item -ItemType Directory -Force dist | Out-Null
    $out="$PWD\dist\Sara.exe"
    Copy-Item target/release/sara.exe $out -Force
    $stream=[IO.File]::Open($out,'Append','Write')
    try {
        foreach ($file in $files) {
            $inputFile=[IO.File]::OpenRead("$PWD\voz\$file")
            try {$inputFile.CopyTo($stream)} finally {$inputFile.Dispose()}
        }
    } finally {$stream.Dispose()}
    $hash=(Get-FileHash $out).Hash.ToLowerInvariant()
    "$hash  Sara.exe" | Set-Content -Encoding ascii dist/SHA256SUMS.txt
    Write-Output "dist/Sara.exe SHA256 $hash"
} finally {
    Remove-Item Env:SARA_PAYLOAD -ErrorAction SilentlyContinue
    Pop-Location
}
