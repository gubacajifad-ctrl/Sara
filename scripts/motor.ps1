#requires -Version 7
$ErrorActionPreference='Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $native='target/whisper.cpp-1.7.6'
    $archive='target/wsrc.tar.gz'
    New-Item -ItemType Directory -Force target,voz,voz/modelos | Out-Null
    if (!(Test-Path $archive)) {
        Invoke-WebRequest https://codeload.github.com/ggml-org/whisper.cpp/tar.gz/refs/tags/v1.7.6 -OutFile $archive
    }
    if ((Get-FileHash $archive).Hash -ne '166140E9A6D8A36F787A2BD77F8F44DD64874F12DD8359FF7C1F4F9ACB86202E') {
        throw 'Arquivo do whisper.cpp inesperado'
    }
    tar -xf $archive -C target
    if ($LASTEXITCODE) {throw 'Falha ao extrair o whisper.cpp'}
    git apply --directory=$native scripts/whisper.patch
    if ($LASTEXITCODE) {throw 'Falha ao aplicar o patch do motor'}
    cmake -S $native -B target/asr -G Ninja -DCMAKE_C_COMPILER=clang -DCMAKE_CXX_COMPILER=clang++ -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DGGML_NATIVE=OFF -DGGML_LLAMAFILE=ON -DGGML_OPENMP=OFF -DWHISPER_BUILD_TESTS=OFF -DWHISPER_BUILD_SERVER=OFF -DCMAKE_EXE_LINKER_FLAGS=-static '-DCMAKE_C_FLAGS_RELEASE=-O3 -DNDEBUG' '-DCMAKE_CXX_FLAGS_RELEASE=-O3 -DNDEBUG'
    if ($LASTEXITCODE) {throw 'Falha no CMake'}
    cmake --build target/asr --target whisper-cli quantize -j 4
    if ($LASTEXITCODE) {throw 'Falha ao compilar o motor'}
    Copy-Item target/asr/bin/whisper-cli.exe voz/sara-voz.exe
    Copy-Item docs/LICENCAS-VOZ.txt voz/LICENSE.txt
    foreach ($name in 'base','tiny') {
        $path = if ($name -eq 'base') {'voz/modelos/base.bin'} else {'target/tiny.bin'}
        if (!(Test-Path $path)) {
            Invoke-WebRequest "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-$name.bin" -OutFile $path
        }
        $bits = if ($name -eq 'base') {'q8_0'} else {'q5_1'}
        $out="voz/modelos/$name-$($bits.Substring(0,2)).bin"
        & ./target/asr/bin/quantize.exe $path $out $bits
        if ($LASTEXITCODE) {throw "Erro na conversão de $name"}
    }
} finally {Pop-Location}
