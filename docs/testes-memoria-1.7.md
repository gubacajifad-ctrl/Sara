# Testes de memória entre conversas

| Cenário | v1.6.0 | v1.7.0 |
|---|---:|---:|
| Perguntas com memória correta recuperada | 7/24 | 24/24 |
| Perguntas de controle com memória indevida | 5/16 | 0/16 |
| Associações adicionais com memória correta | 1/12 | 12/12 |

O teste principal usa 16 fatos fictícios aprendidos em um chat. Depois de serializar e recarregar os dados, abre um chat novo para cada uma das 40 perguntas. Verifica os assuntos selecionados e o corpo da requisição ao provedor. Na v1.7.0, nenhuma memória extra foi selecionada nas 24 perguntas positivas. O conjunto adicional compara a busca local com uma memória alvo e uma anotação alheia por caso. A comparação inicial desse conjunto executou as funções de busca isoladamente. Os casos foram incorporados aos testes da versão final.

As perguntas orientaram o ajuste das regras. Os resultados são testes de regressão e não permitem estimar a precisão em conversas inéditas. As associações dependem do vocabulário reconhecido e podem falhar com ambiguidades, assuntos novos ou vários interesses parecidos.

Um teste separado usa a frase “Estou aprendendo a tocar violão”, salva e recarrega o perfil em disco, abre outro chat e simula uma transcrição de voz com a pergunta “O que eu poderia fazer para relaxar hoje?”. Um servidor HTTP local verifica se a requisição inclui a memória do violão e exclui uma anotação sem relação. O teste não avalia o microfone, o Whisper ou a capacidade de um modelo real de aproveitar a informação.

## Reprodução

Os cenários estão em [paraphrases.rs](../src/app/recall/paraphrases.rs) e [data/mod.rs](../src/app/data/mod.rs). Para executar os testes no Windows com o ambiente de compilação do projeto configurado, use os comandos abaixo.

~~~powershell
cargo test --release --locked paraphrases -- --nocapture
cargo test --release --locked voice_recall_after_restart
~~~

A execução completa com cargo test --release --locked passou em 99 testes, com 23 ignorados.
