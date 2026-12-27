# Voz na Sara 0.2.0

O comparativo usa a Sara aberta no orb com o balão de transcrição. Tanto o motor anterior quanto o atual usam Whisper Base Q8, três threads, português e economia de RAM ativada. Quatro frases sintéticas, uma execução por frase e por motor, na mesma máquina, com a ordem alternada. Os dois processos são medidos simultaneamente. As oito execuções estão em [dados brutos](comparacao-0.2.csv).

| Medida | Motor anterior | Motor novo |
|---|---:|---:|
| Maior soma de RAM residente medida | 61,33 MB | 61,10 MB |
| Maior soma de memória comprometida medida | 484,63 MB | 264,04 MB |
| Tempo médio | 15,02 s | 11,96 s |
| Tempo mínimo | 13,13 s | 9,55 s |
| Tempo máximo | 16,86 s | 14,84 s |

A média de tempo caiu 20,4% e o pico de memória comprometida caiu 45,5%. As quatro transcrições coincidiram, inclusive pontuação. A amostra não permite garantir precisão em outros ambientes, com outros idiomas, ruído ou gravações longas. A carga do computador estava alta. Em uma [sessão anterior](medicao-voz.csv), o motor antigo fez média de 4,71 s com economia ativada. Os tempos de sessões diferentes não são diretamente comparáveis.

## Mudanças

O motor estático usa [whisper.cpp 1.7.6](https://github.com/ggml-org/whisper.cpp/tree/v1.7.6) com um [patch](../scripts/whisper.patch) específico para a ferramenta de linha de comando da Sara.

- As reservas iniciais para os resultados e a área de cálculo do decodificador começam com oito posições e crescem conforme o lote. Não há limite de oito tokens para a transcrição.
- Para idioma fixo, as áreas temporárias e os caches de atenção usam a janela solicitada desde a inicialização. A detecção de idioma mantém a reserva completa.
- O modo Equilibrada usa 576 posições em falas curtas, mantendo pelo menos 3,2 segundos de margem. A janela cresce para 640, 1024 ou o contexto inteiro conforme a gravação. Os modos Rápida e Precisa mantêm as configurações anteriores.
- O motor usa as bibliotecas de sistema do Windows e dispensa a instalação do Visual C++ Redistributable.

## Medição e limitações

A opção de economia solicita cotas temporárias de 26 MiB para a Sara e 36 MiB para o Whisper via [SetProcessWorkingSetSizeEx](https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-setprocessworkingsetsizeex). O sistema pode paginar memória. A política da Sara é restaurada ao terminar. Desativar a opção remove a meta de 68 MB.

O teste soma os conjuntos residentes e registra separadamente a soma da memória privada comprometida dos dois processos. A coleta solicita amostras a cada 5 ms. Picos entre amostras podem escapar. Um MB equivale a 1.000.000 bytes. O tempo vai da preparação do WAV até a coleta do resultado do processo. As medidas não incluem a primeira extração, o microfone, o envio ao chat ou um servidor de IA.

## Repetir

1. Prepare o motor conforme o [README](../README.md).
2. Extraia o [motor original x64](https://github.com/ggml-org/whisper.cpp/releases/download/v1.7.6/whisper-bin-x64.zip) em target/old-engine, colocando o arquivo whisper-cli.exe diretamente nessa pasta com as DLLs. Se necessário, use o runtime Microsoft Visual C++ x64.
3. Execute `./benchmarks/conjunto.ps1` na raiz em PowerShell 7. O script gera target/voz.csv, compara os textos e verifica a meta de RAM.

O teste usa os arquivos WAV de benchmarks e não chama serviços de chat. A versão de download não inclui o modo de benchmark.
