use crate::app::data::Data;
use anyhow::{Context, Result, ensure};
use std::process::Command;
pub const NAMES: [&str; 3] = [
    "Pesquisar na web",
    "Consultar a Wikipédia",
    "Abrir pasta do projeto",
];
fn parse(text: &str) -> Option<(usize, &str)> {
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
    let news = [
        "noticias",
        "ultimas noticias",
        "manchetes",
        "novidades sobre",
    ]
    .iter()
    .any(|s| f.starts_with(s));
    let current = [
        "hoje",
        "atualmente",
        "agora",
        "mais recente",
        "neste momento",
        "atualizado",
        "na internet",
        " na web",
    ]
    .iter()
    .any(|s| f.contains(s));
    let question = [
        "qual ",
        "quais ",
        "quando ",
        "como esta ",
        "quanto ",
        "quem ",
        "onde ",
        "o que ",
        "que horas ",
        "cotacao ",
        "preco ",
    ]
    .iter()
    .any(|s| f.starts_with(s));
    let personal = [
        "meu ",
        "minha ",
        "meus ",
        "minhas ",
        "me lembre",
        "me lembra",
        "minha agenda",
        "aqui no pc",
    ]
    .iter()
    .any(|s| f.contains(s));
    let fact = [
        "quem foi ",
        "qual a capital ",
        "qual é a capital ",
        "qual e a capital ",
        "em que ano ",
        "quando nasceu ",
        "quem descobriu ",
        "quem inventou ",
        "qual o preco de ",
        "quanto custa ",
        "cotacao do ",
        "cotacao da ",
        "qual a previsao do tempo em ",
    ]
    .iter()
    .any(|prefix| f.starts_with(prefix));
    if explicit || (!personal && (news || fact || question && current)) {
        Some((0, t))
    } else {
        None
    }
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
                    "Pesquisar na web (Bing RSS, Google Notícias ou Wikipédia)"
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
    fn approvals() {
        for i in 0..3 {
            assert!(ask(0, i));
            assert_eq!(ask(1, i), i == 2);
            assert!(!ask(2, i))
        }
    }
}
