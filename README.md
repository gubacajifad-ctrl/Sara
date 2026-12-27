# Sara para Windows

[**Baixar Sara.exe**](https://github.com/gubacajifad-ctrl/Sara/releases/latest/download/Sara.exe) · [Versões e SHA-256](https://github.com/gubacajifad-ctrl/Sara/releases) · [Desempenho](docs/voz.md)

A Sara é uma assistente de desktop em Rust. Fica sobre a área de trabalho como um orb azul. A transcrição de voz roda localmente pelo Whisper.

![Chat da Sara](docs/chat.png)

## Começar

1. Baixe **Sara.exe** e abra o arquivo. O pacote já inclui o motor e os três modelos de voz. Não exige instalação, Rust ou privilégios de administrador.
2. Dê dois cliques no orb. Em **Configurações → Provedores**, configure um serviço de chat com sua chave ou um servidor Ollama com um modelo instalado. Selecione o modelo e salve.
3. Pressione **Esc** para voltar ao orb. Clique uma vez para gravar, fale e clique novamente para transcrever e enviar.

O pacote é para Windows 10 ou 11 x64 com suporte a AVX2, FMA, F16C e BMI2. No primeiro uso, a Sara extrai cerca de 266 MB para `%LOCALAPPDATA%\SaraRust\voz`. Reserve cerca de 550 MB livres incluindo o download. O executável não tem assinatura digital. O arquivo SHA256SUMS.txt da versão contém o hash para conferência.

## Voz e privacidade

A opção **Configurações → Voz → Economizar RAM durante a transcrição** vem ativada e pode aumentar o tempo de espera. O modo Equilibrada usa Whisper Base Q8. Rápida usa Tiny Q5 e Precisa usa Base sem quantização.

![Opções de voz](docs/voz.png)

O áudio é processado localmente. O texto transcrito e o contexto da conversa vão para o provedor de chat escolhido. Pesquisas solicitadas abrem o navegador. A Sara guarda configurações e histórico em `%LOCALAPPDATA%\SaraRust\dados.bin`, protegido pela conta do Windows. O pacote não inclui chaves nem um servidor de chat.

## Compilar

Use PowerShell 7, Rust estável para Windows x64 (edição 2024), Git, CMake 3.31, Ninja e LLVM-MinGW com clang e clang++ no PATH. Para o Rust GNU também são necessários os binutils do MinGW-w64. Na raiz do projeto, execute os comandos abaixo. A preparação do motor precisa de internet para obter o código e os modelos.

~~~powershell
./scripts/motor.ps1
./scripts/compilar.ps1
./scripts/publicar-exe.ps1
./scripts/verificar-exe.ps1
~~~

O executável de desenvolvimento fica ao lado da pasta voz. A versão para distribuição em **dist/Sara.exe** inclui todos os recursos de voz. Para revalidar os arquivos locais, execute `Sara.exe --verificar-voz`.

## Testar

~~~powershell
cargo fmt --check
cargo clippy --release --all-targets --all-features -- -D warnings
cargo test --release -- --include-ignored --test-threads=1
~~~

Os testes de integração abrem o microfone por meio segundo e descartam as amostras. Para testar a transcrição usam fala sintética e um provedor HTTP simulado localmente.

O código da aplicação fica em **src/app**, a integração com o Windows em **src/platform** e o empacotamento em **src/portable.rs**. Consulte [as licenças dos componentes de voz](docs/LICENCAS-VOZ.txt) e o [patch do whisper.cpp](scripts/whisper.patch).
