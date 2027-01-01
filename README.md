<p align="center">
  <img src="assets/capa.svg" width="100%" alt="Sara — sua assistente de voz na área de trabalho para Windows 10 e 11 x64">
</p>

<p align="center">
  Crie lembretes, organize tarefas e pesquise na web por voz ou texto.<br>
  Desenvolvida em <strong>Rust</strong>, com transcrição local pelo <strong>Whisper</strong>.
</p>

<p align="center">
  <a href="https://github.com/gubacajifad-ctrl/Sara/releases/latest/download/Sara-Setup.exe"><img src="assets/baixar.svg" width="248" alt="Baixar Sara para Windows"></a>
</p>

<p align="center">
  <a href="https://github.com/gubacajifad-ctrl/Sara/releases/latest">Notas da versão</a> &nbsp;·&nbsp;
  <a href="https://github.com/gubacajifad-ctrl/Sara/releases/latest/download/Sara-Setup.sha256">SHA-256</a> &nbsp;·&nbsp;
  <a href="assets/sara.gif">Ver animação</a> &nbsp;·&nbsp;
  <a href="docs/voz-0.4.1.md">Testes de voz</a>
</p>

![Chat da Sara](docs/chat.png)

## Começar

1. Abra **Sara-Setup.exe** na pasta de downloads do navegador. Se usa a versão portátil, feche-a antes. Confira a pasta de instalação e clique em **Instalar**. A opção de criar um atalho na Área de Trabalho vem marcada.
2. Dê dois cliques na raposa. Em **Configurações → Provedores**, configure um serviço de chat com sua chave ou um servidor Ollama com um modelo instalado. Selecione o modelo e salve.
3. Pressione **Esc** para voltar à raposa. Clique com o botão esquerdo para gravar e aguarde a pausa ou clique novamente para enviar.

## Sara 1.18.0 — Arraste da Fox na área de trabalho

Segure o botão esquerdo sobre a Fox e mova o mouse. Solte para deixá-la no lugar escolhido. O arraste funciona no modo normal, sem abrir o chat ou a Toca. Um clique continua acionando a voz e dois cliques abrem o chat.

## Sara 1.17.0 — Toca livre

![Exemplo de Toca decorada com os botões Fixar e Editar](docs/toca-1.17.png)

Abra o chat, clique em **Ampliar** e escolha o ícone da pata ou **Menu → Toca**. O quarto começa sem móveis. O inventário fica abaixo do cenário.

Escolha **Editar** para colocar, mover ou guardar objetos. Clique em **Fixar** para protegê-los. Ao sair da Toca ou quando a janela perde o foco, a Sara encerra a edição automaticamente. Os objetos continuam interativos e a Fox continua livre.

- Arraste a Fox e os móveis para qualquer ponto do piso. O quadro e o relógio também podem ficar na parede. Para colocar uma peça, arraste da bandeja ou clique no item e depois no destino.
- Cada item tem uma unidade. Um ponto verde indica que a peça já está na toca. Para guardar, arraste de volta à bandeja ou clique na peça com o botão direito. As setas dão acesso aos 16 itens.
- Clique na cama para dormir ou descansar. Clique no piano para tocar com o mouse ou as teclas **A S D F G H J K**. O fliperama tem Pares, Reflexo, Estrelas e Apague a luz. Use **Sair** para voltar ao quarto.
- **Opções** no canto superior esquerdo reúne paleta, luzes, bandeirinhas, escolhas espontâneas, aprendizado, hábitos e diário. As posições dos móveis e os recordes ficam salvos localmente.

O primeiro acesso após a versão 1.15 deixa o antigo mobiliário na bandeja. A simulação considera energia, humor, curiosidade, horário e preferências. Ela não solicita decisões à IA nem roda com a Sara fechada. Com perfil e recuperação de memória ativos, o estado da Toca pode entrar no contexto de conversas pertinentes.

## Sara 1.14.0 — Rapper, Mago de RPG e Robô Retrô

![Fox com os conjuntos Rapper, Mago de RPG e Robô Retrô](docs/conjuntos-1.14.png)

Em **Configurações → Raposa → Guarda-roupa**, escolha um dos três novos conjuntos ou misture suas 15 peças com as anteriores. Cada conjunto inclui cabeça, rosto, roupa, pescoço e cauda. As cores de cada camada podem ser alteradas separadamente.

## Sara 1.13.0 — Pulo, borboleta e novos conjuntos

- **Pular** — segure Shift e clique com o botão esquerdo na Fox ou escolha Pular no inventário. Ela pega impulso, salta uma vez e termina sentada no mesmo lugar.
- **Borboleta** — abra o inventário com Shift e dois cliques direitos na Fox. Escolha Borboleta e acompanhe o voo. Clique nela ou na Fox para iniciar outro voo.
- **Chef, Corsária e DJ** — escolha um conjunto em Configurações → Raposa → Guarda-roupa ou misture as 13 peças novas com as anteriores. Use Pular na prévia para ver como o visual se move.

## Sara 1.12.0 — Brincadeiras na área de trabalho

Segure **Shift** e dê **dois cliques com o botão direito** na Fox. Escolha um brinquedo no inventário. A aba fecha e a Fox brinca no monitor em que estava, sem um cenário separado.

- **Bolinha** — a bola cai e quica. Arraste a bola e solte em movimento para arremessar. Clique na Fox para lançar outra vez.
- **Pena** — mova o mouse e a Fox vai atrás da pena.
- **Bolhas** — clique nas bolhas antes da Fox. O placar mostra seus pontos à esquerda e os dela à direita.
- **Petisco** — o morango cai e a Fox corre para comer. Clique nela para oferecer outro.

Clique no nome do brinquedo ou no placar para trocar. Clique em **Parar** ou pressione **Esc** com a Sara em foco para retirar os brinquedos e devolver a Fox ao ponto inicial. As corridas são manuais e não entram no limite dos passeios automáticos.

## Sara 1.10.0 — Guarda-roupa da Fox

![Dez combinações de roupas e acessórios](docs/guarda-roupa.png)

Em **Configurações → Raposa → Guarda-roupa**, misture cinco camadas, escolha cores e teste as animações. Salve para usar o mesmo visual no pet e no chat. Para uma troca rápida, dê dois cliques com o botão direito na raposa. A aba **Galho** continua no mesmo menu.

As peças usam a grade original de 48 × 48 pixels. O catálogo e as [instruções para criar novos acessórios](roupas/LEIA-ME.txt) ficam na pasta **roupas** ao lado do executável. As roupas do corpo seguem máscaras internas. Durante a virada, o enfeite da cauda fica oculto junto com ela.

## Sara 1.9.0 — Memórias em 3D

A Sara começa no máximo três passeios espontâneos em qualquer período de 30 minutos. O horário do próximo passeio é salvo no perfil. Arrastar a raposa ou mover uma janela onde ela está apoiada continua disponível.

Em **Configurações → Memória**, habilite o perfil e escolha **Ampliar**. Arraste para girar o grafo, use a roda para aproximar e Shift + arraste para mover. Passe o cursor sobre um ponto para destacar seus vizinhos. Dois cliques isolam as ligações próximas. Para alterar uma ligação, selecione um assunto, clique em **Ligar ou desligar** e escolha outro assunto. Volte à memória e salve as configurações.

## Sara 1.8.0 — Conversa e movimento

- Dê dois cliques na raposa ou clique no balão de resposta para abrir o chat compacto. Arraste pelo nome **Sara** para mover a janela. **Ampliar** abre a tela completa, e **Compacto** permite voltar sem perder o rascunho. A engrenagem abre as configurações. Use **Esc** para voltar à raposa.
- Em **Configurações → Raposa**, marque **Fixar a Sara no lugar** para impedir passeios automáticos. Ainda é possível reposicioná-la arrastando. Com a opção desmarcada, **Frequência** controla os intervalos entre passeios.
- Com **Passear sobre janelas** ativado, solte as patas perto da borda superior de uma janela aberta, com espaço acima dela. A raposa acompanha a janela e vira nas pontas. Arraste para fora para soltar. Janelas maximizadas e minimizadas não servem de apoio.

## Memória na versão 1.7.0

A Sara reconhece mais formas de retomar um assunto em outro chat. Por exemplo, se você contou que toca violão, uma pergunta sobre acordes pode recuperar essa lembrança. O contexto também ajuda a distinguir a bateria de um celular de um instrumento musical.

- Em 24 perguntas reformuladas, a memória esperada apareceu em 7 casos na v1.6.0 e em 24 na v1.7.0.
- Em 16 perguntas de controle, as recuperações indevidas caíram de 5 para 0.
- Uma pergunta pessoal como “O que eu poderia fazer para relaxar hoje?” agora segue para a conversa, mesmo com a palavra “hoje”.

Em **Configurações → Memória**, ative **Aprender com meu feedback** e **Usar memórias nas conversas**. Salve as configurações. A busca é local e até três assuntos podem ser enviados ao provedor de chat. Use “sem memória” para pular uma mensagem.

Esses resultados medem a seleção de memórias nos casos usados para aprimorar as regras em português. A resposta final depende do modelo escolhido.

[Método e resultados dos testes](docs/testes-memoria-1.7.md)

## Memórias entre conversas na versão 1.6.0

A Sara agora pode retomar assuntos salvos em outros chats. Por exemplo, se você contou que está aprendendo violão, experimente abrir outra conversa e perguntar “Como posso praticar violão hoje?”.

Em **Configurações → Memória**, ative **Aprender com meu feedback** e **Usar memórias nas conversas**. Para também guardar assuntos novos sem precisar pedir, ative **Criar memórias e conexões automaticamente**. Salve as configurações.

A busca ocorre no computador. Quando o uso de memórias está ativo, a Sara pode incluir até três assuntos relevantes na mensagem enviada ao provedor de conversa selecionado. O recurso vem desligado. Para pular uma mensagem, inclua **sem memória**. O envio normal da mensagem e o histórico do chat continuam funcionando.

## Criação automática de memórias na versão 1.5.0

A **memória automática** identifica interesses, projetos e hábitos em novas mensagens de texto e falas transcritas. Por exemplo, se você contar que gosta de música e depois disser que está aprendendo violão, a Sara pode ligar os dois assuntos no mapa.

- O perfil aceita mais de seis assuntos, sem limite fixo de quantidade.
- O grafo reúne todos os assuntos e permite pesquisar por nome. Você pode revisar, desconectar ou apagar memórias.
- A análise usa regras locais em português e pode errar. A Sara não examina o histórico antigo nem envia o mapa automaticamente ao provedor.

Em **Configurações → Memória**, ative **Aprender com meu feedback** e **Criar memórias e conexões automaticamente**. Salve as configurações. Para deixar uma mensagem fora da memória automática, inclua “não guarde”. Isso não altera o histórico nem o envio normal da mensagem ao provedor.

## Persona e mapa de memórias na versão 1.4.0

- **Persona** traz uma voz padrão para a Sara, com escuta mais atenta em desabafos e respostas diretas em tarefas. Instruções personalizadas são preservadas. Para adotar a nova voz, escolha **Restaurar persona da Sara** e salve.
- **Memória** fica logo abaixo de Persona. Agora reúne o aprendizado por feedback, as preferências, o apelido, a frase de carinho e os assuntos salvos.
- **Mapa de memórias** permite explorar preferências e ligar assuntos entre si. Ative **Aprender com meu feedback**, guarde dois assuntos e use **Ligar ou desligar** entre dois pontos verdes. Use os botões de zoom e arraste para navegar. Salve as configurações.

As ligações ficam no computador. Para retomar manualmente um assunto, abra **Conversa → Retomar**, revise o rascunho e envie. O estilo da resposta e uma prioridade escolhida para decisões podem ser enviados ao modelo.

[Como funciona a personalização](docs/vinculo-e-personalizacao.md)

## Voz na versão 1.2.2

A sensibilidade **Automática** ajusta a detecção de voz ao volume e ao ruído de fundo. O envio de áudio em blocos reduz a memória temporária usada na transcrição local. A agenda também reconhece “a manhã às 9 horas” como amanhã quando o reconhecimento de voz separa a palavra. Confira a data e a hora exibidas, especialmente em locais barulhentos.

O calendário e os filtros fazem menos trabalho a cada atualização. A Sara entende “em dois dias” e “daqui a dois dias às 8h”, corrige o temporizador de meia hora e mantém as referências da pesquisa quando a síntese em português não está disponível.

O chat reconhece perguntas como “Qual o clima agora em São João dos Patos?” e “Vai chover amanhã em Curitiba?”. A Fox consulta o [Open-Meteo](https://open-meteo.com/) diretamente e informa a hora local. Sem cidade explícita usa a cidade configurada no resumo diário ou pede uma localização. As condições atuais são estimativas meteorológicas. As capitais nacionais vêm do [IBGE](https://servicodados.ibge.gov.br/api/v1/paises/), tabela extraída em 29/12/2026 e incluída em `assets/capitais.tsv`.

A pesquisa usa consultas diretas a fontes públicas e pode resumir evidências com o modelo configurado. A disponibilidade depende dos sites, das permissões e dos limites dos serviços. Confira as fontes antes de tomar decisões importantes.

### Segurança dos provedores

A Sara protege os dados locais com DPAPI do Windows. Use o campo de chave da API e confira o domínio antes de salvar. Editar o endereço limpa a chave anterior. URLs de provedores não aceitam credenciais embutidas, parâmetros de consulta ou fragmentos. O aplicativo usa HTTPS para provedores remotos, permite HTTP apenas em loopback e não segue redirecionamentos de autenticação. Respostas de provedores têm limite de 8 MiB.

## Fox na versão 1.1.0

- Dois cliques com o botão direito abrem o guarda-roupa rápido e o galho. Escolha um canto e arraste a Fox até lá.
- Clique com o direito na cabeça para fazer cafuné ou no corpo para iniciar uma soneca. Ao despertar ou sair do galho, a Fox se espreguiça.
- Em **Configurações → Raposa**, ajuste o tempo de inatividade antes da soneca entre 10 e 3600 segundos. O padrão é 60 segundos.
- O painel **Dia a dia** reúne foco, notas, hábitos e resumo. A agenda e os temporizadores usam o relógio local.
- O seletor de modelos inclui pesquisa, recentes e nível de detalhe das respostas. Os ícones usam [Font Awesome Free](assets/Font-Awesome-LICENSE.txt).

## Pesquisa na conversa

Use a lupa ou diga “Fox, pesquise pão de queijo”, “notícias sobre tecnologia” ou “pesquise na Wikipédia Machado de Assis”. Perguntas como “Qual a cotação do dólar hoje?” também acionam a busca. A Fox também reconhece perguntas factuais e assuntos recentes sem um pedido explícito. Ela resume os resultados e apresenta fontes numeradas. O modelo de conversa configurado recebe a consulta e os trechos públicos para escrever a síntese, sem anexos nem histórico. Sem modelo disponível, a Fox seleciona frases dos resultados ou manchetes. Os trechos não substituem a leitura integral das fontes.

Em **Configurações → Computador**, selecione **Aprovar por mim** para pesquisar automaticamente mantendo a confirmação de abertura de pastas. A opção **Solicitar aprovação** pergunta antes de cada consulta. A Fox faz consultas diretas a índices especializados, Bing RSS, feeds de notícias e Wikipédia quando permitida. Ela pode acessar as páginas encontradas para ler passagens relevantes. Os serviços de busca recebem os termos e os sites visitados recebem a requisição de leitura. Evite incluir informações confidenciais. Disponibilidade e atualidade variam por fonte.

### Como a pesquisa funciona

- Perguntas pontuais usam uma busca curta. Comparações, pedidos de análise, notícias e repositórios têm estratégias próprias. Quando os resultados são insuficientes, o planejador pode complementar a consulta e descartar páginas repetidas.
- A leitura de HTML limita o tamanho, verifica os destinos e ignora scripts. A Fox trata o conteúdo como dados, sem dar ao modelo de síntese ferramentas para executar ações. Uma única chamada de síntese pode produzir várias afirmações.
- A Fox confere os identificadores das fontes, os trechos literais e os números antes de exibir a síntese. Isso não garante que toda interpretação esteja correta. Confira os links, especialmente para preços e dados recentes.
- A pesquisa profunda roda dentro da Sara. Reutiliza o leitor de páginas e os provedores configurados, avalia a cobertura dos temas e faz no máximo uma rodada complementar. A síntese usa uma única chamada ao modelo. O cache local guarda até 16 respostas em memória por dez minutos e desaparece ao fechar o aplicativo.

### Fontes especializadas

Pergunte “O que dizem os estudos sobre sono e atividade física?”, “Artigos no arXiv sobre transformer”, “IBGE população Brasil”, “Modelos no Hugging Face sobre Whisper” ou “Discussões no Stack Overflow sobre Rust”. Para limitar a pesquisa a outro domínio público, acrescente `site:docs.python.org` ou outro domínio. A restrição filtra os resultados do buscador e não garante que ele tenha indexado o conteúdo.

O roteador escolhe até três serviços iniciais. Uma consulta complementar pode substituir uma fonte indisponível. Ele intercala resultados, elimina duplicatas por DOI, título e endereço, mantém até quatro registros e tenta ler até duas páginas HTML públicas. O modelo recebe trechos selecionados. PDFs, páginas com JavaScript obrigatório e conteúdo pago podem ficar de fora. A data pode indicar publicação, criação ou atualização do projeto. O método vem da indexação ou do título. A classificação não certifica revisão por pares nem prova que os resultados sejam válidos.

- Literatura e saúde usam [OpenAlex](https://developers.openalex.org/), [Semantic Scholar](https://api.semanticscholar.org/api-docs/), [PubMed](https://www.ncbi.nlm.nih.gov/books/NBK25501/), [arXiv](https://info.arxiv.org/help/api/index.html) e [Crossref](https://www.crossref.org/documentation/retrieve-metadata/rest-api/). Para verificar um DOI, digite por exemplo `DOI 10.1038/nature14539`. A cobertura do SciELO é parcial, via prefixo 10.1590 no Crossref. O [Google Acadêmico](https://scholar.google.com/intl/en/scholar/help.html) oferece um link de consulta manual separado das evidências. Os resultados automáticos nessa opção vêm de outros índices.
- Projetos e discussões usam GitHub, Hugging Face, Stack Exchange, Hacker News via Algolia e Reddit com OAuth. A Fox usa o buscador com filtros de domínio para universidades, documentação e órgãos oficiais, além da API do IBGE para a estimativa nacional de população. As notícias mantêm o fluxo de feeds.
- As variáveis de ambiente opcionais `SARA_SEMANTIC_KEY`, `SARA_OPENALEX_KEY` e `SARA_REDDIT_TOKEN` são lidas pelo processo da Sara. Use credenciais próprias válidas e reinicie a aplicação ao alterar essas variáveis. Para o Reddit é necessário acesso aprovado e um token OAuth vigente. Sem acesso, a Fox pode mostrar um link manual e consultar o Hacker News, identificado separadamente. Não cole credenciais no chat.
- Ao receber limite de acesso, a Fox pausa as chamadas ao domínio. A indisponibilidade de uma base não significa que não existam trabalhos sobre o assunto. Para testar os adaptadores sem o modelo, execute `cargo test live_specialists -- --ignored --nocapture`.

Para repetir os testes na conversa com acesso à rede, execute `cargo test real_research_chat -- --ignored --nocapture`. O teste usa perguntas públicas e simula a chegada de uma transcrição.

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

A Sara usa o Agendador de Tarefas do Windows para registrar o próximo horário, sem serviço residente. A tarefa Sara-Lembretes guarda o caminho do programa e o argumento de inicialização. O texto fica no perfil local. Quando a Sara está fechada, a raposa aparece para mostrar o aviso. Clique no balão para dispensá-lo. Se você não interagir, a janela temporária fecha depois de cerca de 90 segundos e o aviso continua pendente. Dois cliques na raposa abrem o chat compacto.

O computador deve estar ligado e a sessão do Windows iniciada. Suspensão, bloqueio da sessão e políticas do Agendador podem atrasar a entrega. Abra a Sara para conferir avisos pendentes. Se o Windows bloquear o agendamento, mantenha a Sara aberta. A desinstalação remove o agendamento e mantém os dados da agenda.

![Calendário de tarefas e lembretes](docs/agenda.png)

## Sprites

O desenho em pixel art está em [art/src/main.rs](art/src/main.rs). A [folha de sprites](assets/fox.png) tem 20 quadros de 48 × 48 pixels com fundo transparente. A versão compacta em assets/fox.idx contém a paleta RGBA e os índices dos pixels. A Sara carrega uma textura e escolhe o quadro pela posição na folha.

Para redesenhar a folha e a prévia animada depois de editar a arte, execute `cargo run --manifest-path art/Cargo.toml --target-dir target/art` na raiz e recompile o aplicativo. A [prévia](assets/sara.gif) encurta a espera antes do sono.

O pacote é para Windows 10 ou 11 x64 com suporte a AVX2, FMA, F16C e BMI2. O instalador inclui o Whisper e verifica o SHA-256 do modelo Equilibrada. Quando o quantizador não está disponível na compilação, o instalador inclui esse modelo já preparado. Todos os três modos ficam disponíveis offline. Reserve cerca de 285 MB para a instalação, além do download e do espaço temporário. O executável não tem assinatura digital. Confira o hash com `Get-FileHash .\Sara-Setup.exe` e compare com **Sara-Setup.sha256** na página da versão.

A Sara fica em `%LOCALAPPDATA%\Programs\Sara` por padrão. Use **Alterar** para escolher outra pasta. A instalação é só para sua conta e dispensa administrador. Depois, abra a Sara pelo menu Iniciar ou pelo atalho e, se quiser, apague o instalador. A desinstalação em **Configurações → Aplicativos** mantém o histórico e as preferências.

## Voz e privacidade

A opção **Configurações → Voz → Economizar RAM durante a transcrição** vem ativada e pode aumentar o tempo de espera. O modo Equilibrada usa Whisper Base Q8. Rápida usa Tiny Q5 e Precisa usa Base sem quantização.

![Opções de voz](docs/voz.png)

O áudio é processado localmente. O texto transcrito e o contexto da conversa vão para o provedor de chat escolhido. A pesquisa ocorre na conversa. Clicar em uma fonte abre o navegador. A Sara guarda configurações e histórico em `%LOCALAPPDATA%\SaraRust\dados.bin`, protegido pela conta do Windows. O pacote não inclui chaves nem um servidor de chat.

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
