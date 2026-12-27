# Memória da Sara no Windows

Medições locais do conjunto de trabalho do processo (WorkingSet64, incluindo páginas compartilhadas). Um MiB equivale a 1,048576 MB. A referência é a versão anterior executada nesta máquina. Os 112 MB relatados não se repetiram no ensaio.

| Cenário | Anterior em MiB | Final em MiB |
|---|---:|---:|
| Orb após iniciar | 85,25 | 23,90 |
| Mesma conversa em tela cheia | 89,71 | 32,21 |
| Orb após fechar o chat | sem medição | 24,91 |

Na versão final, as médias foram amostradas a cada 200 ms por 10, 3 e 4 segundos, respectivamente. O pico registrado pelo Windows do início ao retorno foi 40,18 MiB. Em um ensaio intermediário com navegação nas configurações, o processo chegou a 56,12 MiB. A resolução, o histórico, o cache do Windows e as interações influenciam esses valores. A conversa estava aberta sem geração de resposta. O consumo de servidores de IA locais é separado.

A interface usa uma superfície de desenho do Windows, redimensionada na troca de modo. A janela aguarda eventos ou o próximo prazo de atualização. O envio serializa o contexto diretamente a partir das mensagens.

## Transcrição local

O Whisper inicia para cada transcrição e encerra em seguida. Valores do processo auxiliar sozinho, com a mesma fala sintética curta em português, três threads e contexto de 640 posições. O total durante a transcrição inclui a Sara.

| Configuração | Pico em MiB | Tempo em segundos |
|---|---:|---:|
| Equilibrada anterior | 235,16 | 2,90 |
| Equilibrada atual, Base Q8 | 155,68 | 2,26 |
| Rápida atual, Tiny Q5 | 90,39 | 1,20 |

A opção Precisa preserva o modelo Base original e usa os parâmetros de precisão do Whisper. Não foi medida nesta tabela. A opção Rápida pode alterar pontuação e nomes. As medidas variam com o áudio e a carga do computador.

## Repetir em PowerShell 7

Execute o primeiro comando com a Sara no modo desejado. Os outros dois usam o arquivo benchmarks/fala.wav e não abrem o microfone.

~~~powershell
.\benchmarks\memoria.ps1 -Seconds 10
.\benchmarks\voz.ps1 -Original
.\benchmarks\voz.ps1
~~~
