$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$local = Join-Path $PWD 'target\mingw64\bin'
if (Test-Path "$local\as.exe") { $env:Path = "$local;$env:Path" }
if ((rustc -vV | Select-String 'host: x86_64-pc-windows-gnu') -and
    (!(Get-Command dlltool.exe -ErrorAction SilentlyContinue) -or !(Get-Command as.exe -ErrorAction SilentlyContinue))) {
    throw 'Instale o pacote binutils do MinGW-w64 no PATH ou use Rust MSVC com Visual Studio Build Tools.'
}
cargo rustc --release --locked -- -C strip=symbols
if ($LASTEXITCODE -ne 0) { throw 'Falha na compilação' }
Copy-Item -LiteralPath target\release\sara.exe -Destination Sara.exe



