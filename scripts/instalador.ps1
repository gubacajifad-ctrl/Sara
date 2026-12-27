#requires -Version 7
param([string]$Compiler)
$ErrorActionPreference='Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    if (!$Compiler) {
        $Compiler = @(
            (Get-Command ISCC.exe -ErrorAction Ignore).Source
            "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
            ([Environment]::GetFolderPath('ProgramFilesX86') + '\Inno Setup 6\ISCC.exe')
        ) | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
    }
    if (!$Compiler) { throw 'Instale o Inno Setup 6 com o idioma Português Brasileiro ou informe -Compiler.' }
    if (Test-Path target/mingw64/bin/as.exe) { $env:Path="$PWD\target\mingw64\bin;$env:Path" }
    $version=(Get-Content Cargo.toml | Select-String '^version = "([\d.]+)"').Matches[0].Groups[1].Value
    New-Item -ItemType Directory -Force target/setup,dist | Out-Null
    cargo rustc --release --locked -- -C strip=symbols "--remap-path-prefix=$PWD=."
    if($LASTEXITCODE){throw 'Falha na compilação do aplicativo'}
    Copy-Item -LiteralPath target/release/sara.exe -Destination target/setup/Sara.exe -Force
    & $Compiler /Q "/DVersion=$version" "/O$PWD\dist" packaging/Sara.iss
    if($LASTEXITCODE){throw 'Falha na compilação do instalador'}
    $hash=(Get-FileHash dist/Sara-Setup.exe).Hash.ToLowerInvariant()
    "$hash  Sara-Setup.exe" | Set-Content -Encoding ascii dist/Sara-Setup.sha256
    Get-Item dist/Sara-Setup.exe | Select-Object FullName,Length
} finally { Pop-Location }
