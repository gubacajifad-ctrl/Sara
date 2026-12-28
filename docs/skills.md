# Procedimentos técnicos da Sara 0.6

A base é a tag v0.6.0. O instalador publicado nessa tag continua sendo o original. Esta branch contém as alterações no código-fonte.

## Uso

Digite um dos comandos abaixo no chat. Também funcionam frases iniciadas por “resolva”, “diagnostique”, “implemente”, “teste”, “aprenda com a falha”, “engenharia reversa autorizada” ou “pesquise a fundo”.

| Comando | Exemplo |
| --- | --- |
| /pesquisa-profunda | /pesquisa-profunda Rust |
| /resolver | /resolver pares {"pares":[["x","X"],["a","A"]],"aplicar":"olá"} |
| /diagnostico | /diagnostico pares {"pares":[[" x ","x"]],"regra":"upper"} |
| /engenharia-reversa | /engenharia-reversa pares {"pares":[["abc","cba"],["xy","yx"]],"aplicar":"abcde"} |
| /implementar | /implementar pares {"pares":[[" a ","a"],[" b ","b"]]} |
| /testar | /testar pares {"pares":[["a","A"],["b","B"]],"regra":"upper"} |
| /aprender-falhas | /aprender-falhas pares {"pares":[["x","X"],["a","A"]]} |

Os pares representam entrada e saída esperada de exemplos próprios ou autorizados. O modo local testa até seis regras fixas de texto (trim, upper, lower, spaces, reverse e identity). Testar avalia apenas a regra indicada. Diagnóstico aponta o primeiro contraexemplo de cada tentativa descartada. Engenharia reversa exige uma única hipótese compatível. A implementação produz uma função Rust correspondente. A inversão trabalha com escalares Unicode.

Após pelo menos dois pares compatíveis sem regra imposta, a sessão prioriza a estratégia bem-sucedida. Execute o mesmo exemplo de resolução duas vezes e compare o número de tentativas descartadas. O histórico de desempenho guarda só seis pontuações voláteis. Cada solução é verificada novamente. Limites de 16 KB e 32 pares. O chat local continua salvo pela Sara, mas os registros desse modo e das consultas diretas são filtrados antes de formar pedidos ao modelo.

## Limites e verificação

Com texto livre, a Sara usa o provedor configurado. Só carrega a skill selecionada. Para exigir um trecho literal, acrescente uma linha iniciada por `@exigir ` com o trecho desejado (até dez linhas de 160 caracteres). Até três chamadas ao modelo por pedido, com uma repetição possível por falha de conexão ou timeout. A revisão indica campos e termos ausentes e para em repetição ou bloqueio. Esses critérios avaliam a estrutura, sem provar a correção técnica da resposta.

A pesquisa direta mostra metadados e links de três serviços, com limite de 10 segundos e 512 KiB por fonte. Nenhum link retornado é executado. Se o modelo solicitar pesquisa para uma tarefa técnica curta, o diálogo exibe a pergunta original e pede autorização para consultar os serviços e compartilhar o resultado com o provedor. Recusar encerra a consulta. Não inclua segredos na pergunta. O fluxo não instala programas, não executa código sugerido e não altera arquivos do projeto.

## Reproduzir

No Windows com Rust e ferramentas de compilação da Sara instaladas, use `cargo test --locked` e `cargo build --locked`. Para a prova de integração de rede, rode `cargo test --locked public_search -- --ignored --nocapture`. Essa prova consulta o termo público rust. As simulações de modelo usam respostas controladas e dispensam chaves.

## Referências de projeto

- [Agent Skills](https://agentskills.io/specification) orientou a organização e o carregamento sob demanda.
- [Avaliação de skills](https://agentskills.io/skill-creation/evaluating-skills) e [Anthropic skill-creator](https://github.com/anthropics/skills/blob/main/skills/skill-creator/SKILL.md) orientaram os exemplos e a comparação entre tentativas.
- [Superpowers](https://github.com/obra/superpowers/blob/main/skills/systematic-debugging/SKILL.md) orientou a reprodução da falha e o uso de contraexemplos.
- [Reflexion](https://arxiv.org/abs/2303.11366) motivou o uso de resultados anteriores. [Large Language Models Cannot Self-Correct Reasoning Yet](https://arxiv.org/abs/2310.01798) motivou o uso de verificações externas ao modelo.
