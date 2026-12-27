# Sara 0.4.1 para Windows

O instalador passou de 247.614.756 para 165.567.266 bytes. O modelo Base Q8 é gerado a partir do Base na instalação e conferido por SHA-256 antes de ser usado. A atualização reutiliza o arquivo se o hash coincidir. A instalação continua offline e os três modelos instalados coincidiram byte a byte com os anteriores. A primeira instalação exige processamento e espaço temporário adicional. O tamanho instalado permanece próximo de 285 MB.

## Medição de voz

A comparação usa o mesmo aplicativo de teste em modo raposa com o balão de transcrição e troca apenas o motor de voz. A versão nova ativa GGML_LLAMAFILE para multiplicação de matrizes em CPU. Foram mantidos o Whisper Base Q8, o contexto, o pré-processamento, o português, três threads e a economia de RAM. A máquina de teste tem um Ryzen 5 PRO 3500U. Quatro gravações sintéticas foram executadas duas vezes em cada motor, alternando a ordem e invertendo-a na segunda rodada. Não houve requisições ao provedor de chat.

| Medida | Motor 0.4.0 | Motor 0.4.1 |
|---|---:|---:|
| Tempo médio por gravação | 4,610 s | 4,473 s |
| CPU média somada por gravação | 11,517 s | 11,135 s |
| Maior soma de RAM residente amostrada | 65,00 MB | 61,31 MB |
| Maior soma de memória comprometida amostrada | 264,01 MB | 263,56 MB |

A nova configuração foi mais rápida em quatro dos oito pares. A diferença média de 3% é pequena diante da variação entre execuções. O tempo de CPU inclui todos os núcleos dos dois processos. As oito transcrições coincidiram com as anteriores, incluindo pontuação. Esses testes não demonstram equivalência em qualquer gravação.

Os valores usam MB decimais. A RAM residente soma os conjuntos de trabalho da Sara e do Whisper na mesma amostra, com intervalo solicitado de 5 ms. O limite temporário do Windows continua em 26 MiB para a Sara e 36 MiB para o Whisper. O pico depende da ordem e das páginas que o Windows mantém residentes. Os limites de memória comprometida são diferentes. O campo ativa_bytes é uma leitura anterior ao primeiro áudio de cada par. Não foram medidos o chat em tela cheia, o modo sem economia, outros modelos ou um servidor de chat.

Para reproduzir, guarde o sara-voz.exe da versão 0.4.0 em target/release040 antes da atualização. Compile o motor novo com scripts/motor.ps1 e execute benchmarks/conjunto.ps1. Veja os [dados brutos](comparacao-0.4.1.csv).
