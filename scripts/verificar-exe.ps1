#requires -Version 7
$ErrorActionPreference='Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $exe=(Resolve-Path dist/Sara.exe).Path
    if ((Get-FileHash $exe).Hash -ne ((Get-Content dist/SHA256SUMS.txt) -split ' ')[0]) {throw 'SHA256 inválido'}
    $folder=New-Item -ItemType Directory -Path "target/teste-portatil-$([guid]::NewGuid())"
    $cfg=[Diagnostics.ProcessStartInfo]::new($exe)
    $cfg.UseShellExecute=$false
    $cfg.Environment['LOCALAPPDATA']=$folder.FullName
    $cfg.WorkingDirectory=$folder.FullName
    $cfg.Arguments='--verificar-voz'
    $process=[Diagnostics.Process]::Start($cfg)
    $process.WaitForExit()
    if($process.ExitCode -ne 0){throw 'Falha na extração'}
    $dir=(Get-ChildItem -Directory "$folder/SaraRust/voz" | Select-Object -First 1).FullName
    foreach ($file in 'sara-voz.exe','modelos/base-q8.bin','modelos/base.bin','modelos/tiny-q5.bin','LICENSE.txt'){
        if((Get-FileHash "$dir/$file").Hash -ne (Get-FileHash "voz/$file").Hash){throw "Conteúdo incorreto em $file"}
    }
    $voice=[Diagnostics.ProcessStartInfo]::new("$dir/sara-voz.exe")
    $voice.UseShellExecute=$false
    $voice.CreateNoWindow=$true
    $voice.WorkingDirectory=$dir
    $voice.RedirectStandardOutput=$true
    $voice.StandardOutputEncoding=[Text.Encoding]::UTF8
    $voice.Arguments='-m modelos/base-q8.bin -l pt -nt -np -sns -t 3 -bs 1 -bo 1 -nf -fa -ac 576 -f "' + (Resolve-Path benchmarks/fala.wav).Path + '"'
    $proc=[Diagnostics.Process]::Start($voice)
    $text=$proc.StandardOutput.ReadToEnd().Trim()
    $proc.WaitForExit()
    if ($proc.ExitCode -or $text -ne 'Olá, como você está? Hoje é um ótimo dia para conversar.') {throw "Falha ao testar o motor extraído. $text"}
    $cfg.Arguments=''
    $app=[Diagnostics.Process]::Start($cfg)
    try {
        if(!$app.WaitForInputIdle(60000)){throw 'A interface não iniciou'}
        Start-Sleep -Seconds 3
        $app.Refresh()
        if ($app.HasExited -or $app.MainWindowTitle -ne 'Sara') { throw 'Janela da Sara indisponível' }
        "Janela pronta. Transcrição verificada. $text"
    } finally {
        if(!$app.HasExited){[void]$app.CloseMainWindow()}
    }
} finally {Pop-Location}
