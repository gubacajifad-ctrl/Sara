use crate::app::data::Data;
use anyhow::{Context, Result, ensure};
use std::process::Command;
pub const NAMES: [&str; 3] = [
    "Pesquisar na web",
    "Consultar a Wikipédia",
    "Abrir pasta do projeto",
];
fn parse(text: &str) -> Option<(usize, &str)> {
    // A user-reviewed conversation bookmark must not trigger an automatic web search.
    if text.starts_with("Quero retomar este assunto — ") {
        return None;
    }
    let mut t = text
        .split_once("\n\nArquivo • ")
        .map_or(text, |v| v.0)
        .trim()
        .trim_end_matches(['.', '?', '!'])
        .trim();
    if t.contains(['\n', '\r']) || t.len() > 650 {
        return None;
    }
    for prefix in [
        "sara",
        "fox",
        "oi",
        "sara",
        "fox",
        "por favor",
        "eu quero que você",
        "eu quero que voce",
        "quero que você",
        "quero que voce",
        "você pode",
        "voce pode",
        "pode",
    ] {
        if let Some(rest) = strip(t, prefix) {
            t = rest;
        }
    }
    let lower = t.to_lowercase();
    if matches!(
        lower.as_str(),
        "abrir pasta" | "abra a pasta" | "abrir pasta do projeto"
    ) {
        return Some((2, ""));
    }
    if lower.contains("não pesquis")
        || lower.contains("nao pesquis")
        || lower.contains("sem pesquisar")
        || lower.contains("não busque")
    {
        return None;
    }
    let mut explicit = false;
    for phrase in [
        "faça uma pesquisa",
        "faca uma pesquisa",
        "pesquise",
        "pesquisa",
        "pesquisar",
        "procure",
        "procura",
        "busque",
        "buscar",
        "busca",
        "consulte",
        "consulte a internet",
        "me mostre",
        "me traga",
        "me dê",
        "veja na internet",
    ] {
        if let Some(q) = strip(t, phrase) {
            if phrase.starts_with("me ") && !super::commands::fold(q).contains("noticias") {
                continue;
            }
            explicit = true;
            t = q;
            break;
        }
    }
    for prefix in [
        "para mim",
        "pra mim",
        "na internet",
        "na web",
        "no google",
        "sobre",
        "por",
        "na",
        "a",
    ] {
        if let Some(q) = strip(t, prefix)
            && (explicit || prefix == "na")
        {
            t = q;
        }
    }
    for prefix in ["wikipédia", "wikipedia"] {
        if let Some(q) = strip(t, prefix) {
            return Some((1, strip(q, "sobre").unwrap_or(q)));
        }
    }
    let f = super::commands::fold(t);
    if explicit
        || ((needs_web(&f) || super::search::github_query(t)) && !text.contains("\n\nArquivo • "))
    {
        Some((0, t))
    } else {
        None
    }
}
fn needs_web(f: &str) -> bool {
    let f = [
        "me diga ",
        "me conte ",
        "me fala ",
        "me fale ",
        "quero saber ",
        "gostaria de saber ",
        "sabe dizer ",
        "voce sabe ",
        "me explica ",
    ]
    .iter()
    .find_map(|p| f.strip_prefix(p))
    .unwrap_or(f);
    let has = |terms: &[&str]| terms.iter().any(|s| f.contains(s));
    let starts = |terms: &[&str]| terms.iter().any(|s| f.starts_with(s));
    if has(&[
        "sem internet",
        "sem consulta",
        "sem usar a internet",
        "nao procure",
        "nao consulte",
        "nao busque",
        "minha ",
        "meu ",
        "meus ",
        "minhas ",
        "me lembre",
        "me lembra",
        "me avise",
        "me acorde",
        "aqui no pc",
        "senha",
        "token ",
        "chave api",
        "cpf ",
        "@",
        "http://",
        "https://",
        ":\\",
        "voce ",
        "seu nome",
        "sua idade",
        "que horas sao",
        "nosso chat",
        "nossa conversa",
    ]) || starts(&[
        "anote ",
        "anotar ",
        "crie ",
        "criar ",
        "marque ",
        "agende ",
        "abra ",
        "abrir ",
        "inicie ",
        "adicione ",
        "liste ",
        "lembrete ",
        "tarefa ",
        "escreva ",
        "traduza ",
        "reescreva ",
        "resuma ",
        "corrija ",
        "gere ",
        "invente ",
        "calcule ",
        "conte uma ",
        "como vai",
        "como esta o seu",
        "como esta a sua",
        "qual e o seu",
        "qual seu",
        "o que posso",
        "o que eu posso ",
        "o que eu poderia ",
        "o que poderia fazer ",
        "o que eu devo ",
        "como posso ",
        "como faco para ",
        "lembra de ",
        "voce lembra ",
        "o que devo",
        "como eu ",
    ]) {
        return false;
    }
    if f.starts_with("encontre ")
        || f.contains("cursos gratuitos")
        || (f.contains("custo") && f.contains("eficiencia"))
        || super::search::complex(f)
        || super::search::direct::weather(f)
        || f.contains("capital ")
        || super::search::specialist_query(f)
    {
        return true;
    }
    let timely = has(&[
        "hoje",
        "agora",
        "ontem",
        "amanha",
        "neste momento",
        "essa semana",
        "atual",
        "mais recente",
        "ultim",
        "novo lancamento",
        "proximo jogo",
        "novidades",
        "ainda esta",
        "ainda e ",
        "este ano",
        "esta semana",
        "na internet",
        "na web",
    ]);
    let topic = has(&[
        "noticias",
        "manchetes",
        "cotacao",
        "placar",
        "previsao do tempo",
        "preco do ",
        "preco da ",
        "resultado do jogo",
        "taxa selic",
        "lancamento do ",
        "lancamento da ",
        "dolar",
        "bitcoin",
        "campeonato",
        "vai chover",
        "temperatura em ",
        "versao do ",
        "versao da ",
        "eleicoes",
        "proximos shows",
        "horario de funcionamento",
    ]);
    let question = starts(&[
        "qual ",
        "quais ",
        "quando ",
        "como esta ",
        "como ficou ",
        "quanto ",
        "quantos ",
        "quantas ",
        "quem ",
        "onde ",
        "o que ",
        "que horas ",
        "em que ",
        "por que ",
        "ja saiu ",
        "vai ter ",
        "tem ",
        "vai ",
        "saiu ",
        "e verdade que ",
    ]);
    let fact = starts(&[
        "encontre ",
        "descubra ",
        "quais cursos ",
        "qual e a diferenca ",
        "quais feriados ",
        "quais sao os efeitos ",
        "existem evidencias ",
        "verifique se o artigo ",
        "compare ",
        "comparar ",
        "comparacao entre ",
        "qual a diferenca entre ",
        "diferenca entre ",
        "qual e melhor ",
        "analise ",
        "investigue ",
        "quem foi ",
        "quem e ",
        "quem sao ",
        "quem ganhou ",
        "quem venceu ",
        "quem descobriu ",
        "quem inventou ",
        "quem criou ",
        "quem fundou ",
        "quem escreveu ",
        "qual a capital ",
        "qual e a capital ",
        "qual e a populacao ",
        "qual a populacao ",
        "em que ano ",
        "quando nasceu ",
        "quando foi ",
        "quando sera ",
        "quando sai ",
        "quando comeca ",
        "quanto custa ",
        "quanto vale ",
        "onde fica ",
        "onde nasceu ",
        "onde assistir ",
        "onde comprar ",
        "quantos habitantes ",
        "o que aconteceu ",
        "o que mudou ",
        "e verdade que ",
        "quais sao os sintomas ",
        "biografia de ",
        "fale sobre ",
        "o que e ",
        "como funciona o ",
        "como funciona a ",
    ]);
    has(&[
        " vs ",
        " versus ",
        " vs. ",
        " no github",
        " do github",
        "pesquisa aprofundada",
    ]) || fact
        || question && timely
        || topic
            && (timely
                || question
                || starts(&[
                    "noticias",
                    "manchetes",
                    "cotacao",
                    "previsao",
                    "preco",
                    "resultado",
                    "vai chover",
                    "placar",
                    "taxa selic",
                    "temperatura",
                    "novidades",
                ]))
        || starts(&["novidades sobre ", "ultimas noticias "])
}
fn strip<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    if !s.get(..prefix.len())?.to_lowercase().eq(prefix) {
        return None;
    }
    let tail = s.get(prefix.len()..)?;
    if !tail.starts_with([' ', ',', ':', '!', '.']) {
        return None;
    }
    let rest = tail.trim_start_matches([' ', ',', ':', '!', '.']);
    (!rest.is_empty()).then_some(rest)
}
pub enum Action {
    Reply(String),
    Search { wiki: bool, query: String },
}
fn ask(mode: usize, id: usize) -> bool {
    mode == 0 || (mode == 1 && id == 2)
}
pub fn run(d: &Data, text: &str) -> Result<Option<Action>> {
    let Some((id, q)) = parse(text) else {
        return Ok(None);
    };
    ensure!(
        d.allowed[id],
        "Ação bloqueada em Configurações → Computador."
    );
    let target = if id == 2 {
        d.chats[d.current]
            .folder
            .as_ref()
            .context("Escolha uma pasta do projeto.")?
            .display()
            .to_string()
    } else {
        q.to_owned()
    };
    if ask(d.approval, id)
        && rfd::MessageDialog::new()
            .set_title("Sara • Permitir ação?")
            .set_description(format!(
                "{}\n{}",
                if id == 0 && d.allowed[1] {
                    "Consultar fontes públicas na internet"
                } else {
                    NAMES[id]
                },
                target
            ))
            .set_buttons(rfd::MessageButtons::YesNo)
            .show()
            != rfd::MessageDialogResult::Yes
    {
        return Ok(Some(Action::Reply("Ação cancelada.".into())));
    }
    if id != 2 {
        return Ok(Some(Action::Search {
            wiki: id == 1,
            query: target,
        }));
    }
    let system = std::path::PathBuf::from(
        std::env::var_os("SystemRoot").context("Windows não encontrado.")?,
    );
    Command::new(system.join("explorer.exe"))
        .arg(target)
        .spawn()?;
    Ok(Some(Action::Reply("Abri a pasta do projeto.".into())))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn intent() {
        assert_eq!(parse("Pesquise na Wikipédia Rust."), Some((1, "Rust")));
        assert!(parse("não pesquise isso").is_none());
        assert_eq!(
            parse("Sara, você pode pesquisar na internet sobre Rust?"),
            Some((0, "Rust"))
        );
        assert_eq!(
            parse("Qual a cotação do dólar hoje?"),
            Some((0, "Qual a cotação do dólar hoje"))
        );
        assert!(parse("Quais minhas tarefas hoje?").is_none());
        assert_eq!(
            parse("Pesquise café\n\nArquivo • x\nsegredo"),
            Some((0, "café"))
        );
        assert!(parse("Me lembre de pesquisar hoje").is_none());
        assert_eq!(parse("Abra a pasta!"), Some((2, "")))
    }
    #[test]
    fn local_permissions() {
        let mut d = Data {
            approval: 1,
            ..Default::default()
        };
        assert!(matches!(
            run(&d, "Fox, busque sobre música brasileira").unwrap(),
            Some(Action::Search { wiki: false, .. })
        ));
        d.allowed[0] = false;
        assert!(run(&d, "qual a cotação do dólar hoje").is_err());
        assert!(matches!(
            run(&d, "wikipédia Manaus").unwrap(),
            Some(Action::Search { wiki: true, .. })
        ));
        assert!(
            run(&d, "Quais são meus lembretes de hoje?")
                .unwrap()
                .is_none()
        );
        assert!(
            run(&d, "Crie um lembrete para comprar pão amanhã às 8")
                .unwrap()
                .is_none()
        );
    }
    #[test]
    fn automatic_queries() {
        for q in [
            "Fox, quem ganhou o campeonato ontem?",
            "Quem é o presidente do Brasil?",
            "Vai chover em Curitiba amanhã?",
            "Quando sai o próximo jogo?",
            "Como ficou o placar?",
            "Me diga qual a versão atual do Rust",
            "O que é fotossíntese?",
            "Quanto custa um PS5?",
        ] {
            assert!(parse(q).is_some(), "{q}");
        }
        for q in [
            "O que tem na minha agenda hoje?",
            "Crie um lembrete para amanhã",
            "Me lembre de ver o dólar hoje",
            "Como você está hoje?",
            "Resuma as notícias deste documento",
            "Quanto é 2 + 2?",
            "Qual é a senha do meu WiFi?",
            "Quem ganhou ontem sem usar a internet?",
            "Qual a versão atual?\n\nArquivo • pasta\ntexto",
        ] {
            assert!(parse(q).is_none(), "{q}");
        }
    }
    #[test]
    fn approvals() {
        for i in 0..3 {
            assert!(ask(0, i));
            assert_eq!(ask(1, i), i == 2);
            assert!(!ask(2, i))
        }
    }
}
