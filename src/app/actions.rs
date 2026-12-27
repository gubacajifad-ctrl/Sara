use crate::app::data::Data;
use anyhow::{Context, Result, ensure};
use std::{os::windows::process::CommandExt, process::Command};
pub const NAMES: [&str; 3] = [
    "Pesquisar na web",
    "Consultar a Wikipédia",
    "Abrir pasta do projeto",
];
fn parse(text: &str) -> Option<(usize, &str)> {
    let t = text.trim().trim_end_matches(['.', '?', '!']);
    let lower = t.to_lowercase();
    if matches!(
        lower.as_str(),
        "abrir pasta" | "abra a pasta" | "abrir pasta do projeto"
    ) {
        return Some((2, ""));
    }
    for (idx, prefix) in [
        (1, "wikipédia "),
        (1, "wikipedia "),
        (1, "pesquise na wikipédia "),
        (0, "pesquise "),
        (0, "pesquisar "),
        (0, "busque "),
    ] {
        if lower.starts_with(prefix) {
            let q = t.get(prefix.len()..)?.trim();
            if !q.is_empty() {
                return Some((idx, q));
            }
        }
    }
    None
}
fn ask(mode: usize, id: usize) -> bool {
    mode == 0 || (mode == 1 && id == 2)
}
pub fn run(d: &Data, text: &str) -> Result<Option<String>> {
    let Some((id, q)) = parse(text) else {
        return Ok(None);
    };
    ensure!(d.allowed[id], "Ação bloqueada nas opções avançadas.");
    let target = if id == 2 {
        d.chats[d.current]
            .folder
            .as_ref()
            .context("Escolha uma pasta do projeto.")?
            .display()
            .to_string()
    } else {
        let mut url = reqwest::Url::parse(if id == 0 {
            "https://www.google.com/search"
        } else {
            "https://pt.wikipedia.org/w/index.php"
        })?;
        url.query_pairs_mut()
            .append_pair(if id == 0 { "q" } else { "search" }, q);
        url.to_string()
    };
    if ask(d.approval, id)
        && rfd::MessageDialog::new()
            .set_title("Sara • Permitir ação?")
            .set_description(format!(
                "{}\n{}",
                NAMES[id],
                if id == 2 { &target } else { q }
            ))
            .set_buttons(rfd::MessageButtons::YesNo)
            .show()
            != rfd::MessageDialogResult::Yes
    {
        return Ok(Some("Ação cancelada.".into()));
    }
    let system = std::path::PathBuf::from(
        std::env::var_os("SystemRoot").context("Windows não encontrado.")?,
    );
    if id == 2 {
        Command::new(system.join("explorer.exe"))
            .arg(target)
            .spawn()?;
    } else {
        Command::new(system.join("System32/rundll32.exe"))
            .args(["url.dll,FileProtocolHandler", &target])
            .creation_flags(0x08000000)
            .spawn()?;
    }
    Ok(Some(if id == 2 {
        "Abri a pasta do projeto.".into()
    } else {
        format!("Abri a pesquisa por “{q}” no navegador.")
    }))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn intent() {
        assert_eq!(parse("Pesquise na Wikipédia Rust."), Some((1, "Rust")));
        assert!(parse("não pesquise isso").is_none());
        assert_eq!(parse("Abra a pasta!"), Some((2, "")))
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
