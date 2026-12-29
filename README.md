# Sara para Windows

[**Baixar Sara-Setup.exe**](https://github.com/gubacajifad-ctrl/Sara/releases/latest/download/Sara-Setup.exe) · [Versões e SHA-256](https://github.com/gubacajifad-ctrl/Sara/releases) · [Sprites](assets/fox.png) · [Desempenho da voz](docs/voz-0.4.1.md)

A Sara é uma assistente de desktop em Rust. Fica sobre a área de trabalho como uma raposa em pixel art. A transcrição de voz roda localmente pelo Whisper.

![Animação da Sara](assets/sara.gif)

![Chat da Sara](docs/chat.png)

## Começar

1. Abra **Sara-Setup.exe** na pasta de downloads do navegador. Se usa a versão portátil, feche-a antes. Confira a pasta de instalação e clique em **Instalar**. A opção de criar um atalho na Área de Trabalho vem marcada.
2. Dê dois cliques na raposa. Em **Configurações → Provedores**, configure um serviço de chat com sua chave ou um servidor Ollama com um modelo instalado. Selecione o modelo e salve.
3. Pressione **Esc** para voltar à raposa. Clique com o botão esquerdo para gravar e aguarde a pausa ou clique novamente para enviar.

## Fox na versão 1.1.0

- Dois cliques com o botão direito abrem os gorros e o galho. Escolha um canto e arraste a Fox até lá.
- Clique com o direito na cabeça para fazer cafuné ou no corpo para iniciar uma soneca. Ao despertar ou sair do galho, a Fox se espreguiça.
- Em **Configurações → Raposa**, ajuste o tempo de inatividade antes da soneca entre 10 e 3600 segundos. O padrão é 60 segundos.
- O painel **Dia a dia** reúne foco, notas, hábitos e resumo. A agenda e os temporizadores usam o relógio local.
- O seletor de modelos inclui pesquisa, recentes e nível de detalhe das respostas. Os ícones usam [Font Awesome Free](assets/Font-Awesome-LICENSE.txt).

## Pesquisa na conversa

Use a lupa ou diga “Fox, pesquise pão de queijo”, “notícias sobre tecnologia” ou “pesquise na Wikipédia Machado de Assis”. Perguntas como “Qual a cotação do dólar hoje?” também acionam a busca. A Fox exibe até quatro fontes clicáveis e trechos ou horários, sem exigir chave de IA.

Em **Configurações → Computador**, selecione **Aprovar por mim** para pesquisar automaticamente mantendo a confirmação de abertura de pastas. A opção **Solicitar aprovação** pergunta antes de cada consulta. A pesquisa usa Bing RSS para leitura pessoal não comercial, Google Notícias para manchetes e Wikipédia para consultas enciclopédicas ou como alternativa quando permitida. Só os termos da busca são enviados a esses serviços. Não inclua dados confidenciais. A disponibilidade e a atualidade dependem das fontes.

## Agenda da Sara

![Balão da Sara](docs/balao.png)

Para criar itens por voz, clique com o botão esquerdo na raposa, fale e aguarde a pausa. Você também pode escrever no chat. A Sara reconhece estes pedidos localmente, mesmo sem um provedor de conversa.

- “Sara, me lembre de beber água daqui a dez minutos.”
- “Me lembre de ligar para Ana amanhã às três e meia da tarde.”
- “Me lembre de regar as plantas todo dia às oito.”
- “Me lembre de revisar a agenda toda segunda-feira às nove.”
- “Crie uma tarefa para comprar pão amanhã.”
- “Tarefa: organizar arquivos.”

Confira a data e o horário na confirmação. Se disser apenas o horário, a Sara usa a próxima ocorrência. Um lembrete precisa de horário. Uma tarefa aceita data e horário opcionais. Os itens com horário geram um aviso.

Abra **Minhas tarefas** para selecionar o dia no calendário, escrever o título, preencher o horário no formato HH:MM e clicar em **Adicionar**. O ponto sob o dia indica itens pendentes. Use **Ver todas** para incluir as tarefas sem data. O lápis edita, a caixa marca a conclusão e a lixeira exclui.

Em **Minhas tarefas → Lembrete**, escolha **Uma vez**, **Todo dia** ou **Toda semana**. A data selecionada define o primeiro dia da série. A repetição semanal usa o mesmo dia da semana. Se a hora já passou, a Sara calcula a próxima ocorrência. Dispensar um aviso recorrente avança para a próxima data. Marcar o item como concluído ou excluí-lo interrompe a série.

### Com a Sara fechada

A Sara usa o Agendador de Tarefas do Windows para registrar o próximo horário, sem serviço residente. A tarefa Sara-Lembretes guarda o caminho do programa e o argumento de inicialização. O texto fica no perfil local. Quando a Sara está fechada, a raposa aparece para mostrar o aviso. Clique no balão para dispensá-lo. Se você não interagir, a janela temporária fecha depois de cerca de 90 segundos e o aviso continua pendente. Dois cliques na raposa abrem o aplicativo completo.

O computador deve estar ligado e a sessão do Windows iniciada. Suspensão, bloqueio da sessão e políticas do Agendador podem atrasar a entrega. Abra a Sara para conferir avisos pendentes. Se o Windows bloquear o agendamento, mantenha a Sara aberta. A desinstalação remove o agendamento e mantém os dados da agenda.

![Calendário de tarefas e lembretes](docs/agenda.png)

## Sprites

O desenho em pixel art está em [art/src/main.rs](art/src/main.rs). A [folha de sprites](assets/fox.png) tem 20 quadros de 48 × 48 pixels com fundo transparente. A versão compacta em assets/fox.idx contém a paleta RGBA e os índices dos pixels. A Sara carrega uma textura e escolhe o quadro pela posição na folha.

Para redesenhar a folha e a prévia animada depois de editar a arte, execute `cargo run --manifest-path art/Cargo.toml --target-dir target/art` na raiz e recompile o aplicativo. A [prévia](assets/sara.gif) encurta a espera antes do sono.

O pacote é para Windows 10 ou 11 x64 com suporte a AVX2, FMA, F16C e BMI2. O instalador ocupa 166 MB e inclui o Whisper. Ele prepara o modelo Equilibrada a partir do modelo Precisa durante a instalação e confere o SHA-256. Todos os três modos ficam disponíveis offline. Reserve cerca de 285 MB para a instalação, além do download e do espaço temporário. O executável não tem assinatura digital. Confira o hash com `Get-FileHash .\Sara-Setup.exe` e compare com **Sara-Setup.sha256** na página da versão.

A Sara fica em `%LOCALAPPDATA%\Programs\Sara` por padrão. Use **Alterar** para escolher outra pasta. A instalação é só para sua conta e dispensa administrador. Depois, abra a Sara pelo menu Iniciar ou pelo atalho e, se quiser, apague o instalador. A desinstalação em **Configurações → Aplicativos** mantém o histórico e as preferências.

## Voz e privacidade

A opção **Configurações → Voz → Economizar RAM durante a transcrição** vem ativada e pode aumentar o tempo de espera. O modo Equilibrada usa Whisper Base Q8. Rápida usa Tiny Q5 e Precisa usa Base sem quantização.

![Opções de voz](docs/voz.png)

O áudio é processado localmente. O texto transcrito e o contexto da conversa vão para o provedor de chat escolhido. Pesquisas solicitadas abrem o navegador. A Sara guarda configurações e histórico em `%LOCALAPPDATA%\SaraRust\dados.bin`, protegido pela conta do Windows. O pacote não inclui chaves nem um servidor de chat.

## Compilar

Instale o Inno Setup 6 com o idioma Português Brasileiro. Use PowerShell 7, Rust estável para Windows x64 (edição 2024), Git, CMake 3.31, Ninja e LLVM-MinGW com clang e clang++ no PATH. Para o Rust GNU também são necessários os binutils do MinGW-w64. Na raiz do projeto, execute os comandos abaixo. A preparação do motor precisa de internet para obter o código e os modelos.

~~~powershell
./scripts/motor.ps1
./scripts/instalador.ps1
~~~

O instalador e o arquivo SHA-256 ficam em **dist**. Para desenvolvimento, use `./scripts/compilar.ps1` para gerar o aplicativo ao lado da pasta de voz. Os scripts publicar-exe e verificar-exe são exclusivos da variante portátil.

## Testar

~~~powershell
cargo fmt --check
cargo clippy --release --all-targets --all-features -- -D warnings
cargo test --release -- --include-ignored --test-threads=1
~~~

Um teste agenda uma execução temporária do binário de testes e exclui a tarefa após verificar a entrega. Os testes de integração abrem o microfone por meio segundo e descartam as amostras. Para testar a transcrição usam fala sintética e um provedor HTTP simulado localmente.

O código da aplicação fica em **src/app**, a integração com o Windows em **src/platform** e o instalador em **packaging/Sara.iss**. Consulte [as licenças dos componentes de voz](docs/LICENCAS-VOZ.txt) e o [patch do whisper.cpp](scripts/whisper.patch).
