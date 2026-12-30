use super::{HEADER, Hit, plain};
use crate::app::{commands::fold, data::Provider};
fn local(q: &str, name: &str, hits: &[Hit]) -> String {
    if name == super::special::NAME {
        return super::special::local(hits);
    }
    let mut sections = Vec::new();
    let mut covered = Vec::new();
    for (i, h) in hits.iter().enumerate() {
        let n = i + 1;
        let sentence = match name {
            "Notícias" => {
                let lead = h.summary.split(". ").next().unwrap_or_default();
                format!("{} — {}", h.title, plain(lead, 185))
            }
            "GitHub" => {
                let Some(repo) = h.title.strip_suffix(" • GitHub") else {
                    continue;
                };
                let d = h
                    .summary
                    .split_once("Linguagem principal:")
                    .map_or(h.summary.as_str(), |x| x.0);
                let language = h
                    .summary
                    .split_once("Linguagem principal: ")
                    .and_then(|v| v.1.split(". ").next())
                    .unwrap_or("não informada");
                format!(
                    "**{repo}** (linguagem principal: {language}) — {}",
                    plain(d.trim(), 220)
                )
            }
            "Comparação" => {
                let key = super::plan::comparison(q)
                    .and_then(|(a, b)| {
                        [a, b]
                            .into_iter()
                            .find(|v| fold(&h.title).contains(&fold(v)))
                    })
                    .unwrap_or(&h.title);
                if covered.contains(&key) {
                    continue;
                }
                covered.push(key);
                let mut facts = h
                    .summary
                    .split(". ")
                    .filter(|s| s.len() > 25 && !s.ends_with('…'))
                    .collect::<Vec<_>>();
                facts.sort_by_key(|s| {
                    let t = fold(s);
                    std::cmp::Reverse(
                        [
                            "chip",
                            "processador",
                            "bateria",
                            "camera",
                            "lancamento",
                            "anunciado",
                            "geracao",
                            "memoria",
                        ]
                        .iter()
                        .filter(|v| t.contains(**v))
                        .count(),
                    )
                });
                let info = facts
                    .into_iter()
                    .take(2)
                    .map(|v| v.trim_end_matches('.'))
                    .collect::<Vec<_>>()
                    .join(". ");
                if info.is_empty() {
                    continue;
                }
                format!("**{key}** — {}", plain(&info, 395))
            }
            _ => return extract(q, name == "Google Notícias", hits, name == "Aprofundada"),
        };
        sections.push(format!("{sentence} [{n}]"));
    }
    if sections.is_empty() {
        return extract(q, false, hits, false);
    }
    if name == "Comparação" && sections.len() < 2 {
        sections.push("Faltam dados verificáveis para comparar os dois produtos.".into());
    }
    sections.join("\n")
}
fn extract(q: &str, news: bool, hits: &[Hit], deep: bool) -> String {
    let mut lines = Vec::new();
    let query = fold(q);
    let version = query.contains("versao")
        && (query.contains("recente") || query.contains("atual") || query.contains("ultima"));
    let price =
        query.contains("cotacao") || query.contains("quanto custa") || query.contains("preco");
    let words: Vec<_> = query
        .split_whitespace()
        .filter(|w| {
            w.len() > 3
                && !matches!(
                    *w,
                    "analise"
                        | "fundo"
                        | "sobre"
                        | "investigue"
                        | "aprofundada"
                        | "detalhadamente"
                        | "profundidade"
                )
        })
        .collect();
    let phrase = words.iter().take(2).copied().collect::<Vec<_>>().join(" ");
    for (i, h) in hits.iter().enumerate() {
        let line = if news {
            h.title.rsplit_once(" - ").map_or(h.title.as_str(), |v| v.0)
        } else {
            let Some(sentence) = h
                .summary
                .split_inclusive(". ")
                .map(str::trim)
                .filter(|s| {
                    !version
                        || s.as_bytes()
                            .windows(3)
                            .any(|w| w[0].is_ascii_digit() && w[1] == b'.' && w[2].is_ascii_digit())
                })
                .filter(|s| !price || s.contains(|c: char| c.is_ascii_digit()))
                .filter(|s| {
                    s.len() > 24
                        && !s.ends_with('…')
                        && !s.ends_with("...")
                        && !s.ends_with('?')
                        && !s.contains("://")
                })
                .enumerate()
                .max_by_key(|(j, s)| {
                    let f = fold(s);
                    (
                        f.contains(&phrase),
                        words.iter().filter(|w| f.contains(**w)).count(),
                        std::cmp::Reverse(*j),
                    )
                })
                .map(|(_, s)| s)
            else {
                continue;
            };
            sentence
        };
        if deep
            && (line.chars().count() > 255
                || [
                    "conheca os",
                    "inscreva",
                    "nossos cursos",
                    "assine",
                    "compre agora",
                ]
                .iter()
                .any(|ad| fold(line).contains(ad))
                || (words.len() >= 2
                    && !fold(line).contains(&phrase)
                    && words.iter().filter(|w| fold(line).contains(**w)).count() < 2))
        {
            continue;
        }
        if version
            && let Some(v) = line.split_whitespace().find(|w| {
                w.split('.').count() == 3 && w.split('.').all(|n| n.parse::<u16>().is_ok())
            })
        {
            return format!("A fonte informa a versão {v}. [{}]", i + 1);
        }
        if price && query.contains("dolar") {
            let Some((start, value)) = line
                .split_whitespace()
                .scan("", |last, word| {
                    let pair = (*last, word.trim_end_matches([',', '.', ';']));
                    *last = word;
                    Some(pair)
                })
                .find(|(last, w)| {
                    matches!(*last, "R$" | "a" | "BRL")
                        && w.split_once(',').is_some_and(|(a, b)| {
                            a.parse::<u32>().is_ok() && b.len() >= 2 && b.parse::<u32>().is_ok()
                        })
                })
            else {
                continue;
            };
            if fold(line).contains("dolar")
                && (start != "a" || fold(line).contains("dolar comercial a"))
            {
                return format!(
                    "A página consultada indica {value} para o dólar. [{}]",
                    i + 1
                );
            }
            continue;
        }
        let sentence = plain(line, 255);
        if sentence.is_empty() || lines.iter().any(|s: &String| s.starts_with(&sentence)) {
            continue;
        }
        lines.push(format!("{sentence} [{}]", i + 1));
        if lines.len() == 2
            || (!deep
                && !news
                && (h.url.contains("wikipedia.org")
                    || query.starts_with("capital ")
                    || query.contains(" capital ")))
        {
            break;
        }
    }
    if lines.is_empty() {
        if price && query.contains("dolar") {
            return "Não consegui confirmar a cotação atual do dólar nas páginas consultadas."
                .into();
        }
        if version {
            return "Não consegui confirmar o número da versão mais recente nos trechos disponíveis.".into();
        }
        return "Os trechos encontrados não trazem informação suficiente para confirmar a resposta.".into();
    }
    if deep && lines.len() == 1 {
        return format!(
            "{} Não encontrei uma segunda fonte para confirmar os detalhes.",
            lines[0]
        );
    }
    if news {
        format!("As manchetes destacam: {}", lines.join(" • "))
    } else {
        lines.join(" ")
    }
}

fn conflict(hits: &[Hit]) -> Option<String> {
    let mut seen = std::collections::HashMap::new();
    for (i, h) in hits.iter().enumerate() {
        let s = h.summary.trim();
        if s.len() > 240 || !super::read::useful(s) {
            continue;
        }
        let Some((left, right)) = s.split_once('%') else {
            continue;
        };
        let stem = left.trim_end_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | ','));
        let value = &left[stem.len()..];
        if stem.len() < 15 || value.is_empty() || right.contains('%') {
            continue;
        }
        if let Some((j, old, prev)) = seen.insert((stem, right), (i + 1, value, s))
            && old != value
        {
            return Some(format!(
                "As fontes divergem. Não consegui confirmar um valor único.\n{prev} [{j}]\n{s} [{}]",
                i + 1
            ));
        }
    }
    None
}
pub(super) fn render(
    q: &str,
    name: &str,
    hits: &[Hit],
    model: Option<(&Provider, &str)>,
) -> String {
    let brief = conflict(hits)
        .or_else(|| model.and_then(|(p, m)| super::ground::summarize(q, name, hits, p, m)))
        .unwrap_or_else(|| local(q, name, hits));
    let brief = if matches!(name, "Documentos" | "Fontes especializadas" | "GitHub")
        && brief
            .split_whitespace()
            .filter(|s| {
                matches!(
                    *s,
                    "the" | "of" | "and" | "with" | "from" | "for" | "to" | "is" | "in"
                )
            })
            .count()
            >= 3
    {
        let mut index = String::from(
            "Não consegui confirmar uma síntese em português. Estes são os títulos originais das fontes encontradas.",
        );
        for (i, hit) in hits.iter().take(4).enumerate() {
            index.push_str(&format!("\n• {} [{}]", plain(&hit.title, 160), i + 1));
        }
        index
    } else {
        brief
    };
    let f = fold(q);
    let brief = if f.contains("tokens") && name == "Documentos" {
        format!(
            "Os ganhos citados são alegações dos próprios projetos, sem medição independente.\n{brief}"
        )
    } else {
        brief
    };
    let brief = if (f.contains("cotacao") || f.contains("dolar") || f.contains("bitcoin"))
        && brief.chars().any(|c| c.is_ascii_digit())
    {
        format!("Sem confirmação em tempo real. {brief}")
    } else {
        brief
    };
    let mut brief = brief;
    if hits.iter().any(|h| h.title.starts_with("arXiv •")) {
        brief.push_str("\nOs trabalhos do arXiv são pré-publicações. Resultados relatados pelos autores ainda exigem confirmação independente.");
    }
    if name == "Documentos" && f.contains("open source") && f.contains("licenca") {
        for (i, h) in hits.iter().enumerate() {
            if let Some((meta, tail)) = h.summary.split_once("Licença:") {
                let license = tail.split(". ").next().unwrap_or_default();
                let meta = meta.find("Último envio:").map_or("", |i| &meta[i..]);
                brief.push_str(&format!(
                    "\n{} — {}Licença: {}. [{}]",
                    h.title,
                    meta,
                    license,
                    i + 1
                ));
            }
        }
    }
    if name == "Documentos"
        && f.contains("aprendizagem")
        && f.contains("brasileir")
        && hits
            .iter()
            .all(|h| !h.summary.to_lowercase().contains("brazil"))
    {
        brief.push_str("\nOs trechos consultados não identificam uma amostra brasileira. A aplicação ao Brasil exige cautela.");
    }
    let mut text = format!("{HEADER}{name}\n{brief}\n\n### Fontes");
    for (i, h) in hits.iter().enumerate() {
        let n = i + 1;
        if brief.contains('[') && !brief.contains(&format!("[{n}]")) {
            continue;
        }
        text.push_str(&format!("\n[{n}] {}\n{}", h.title, h.url));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_version() {
        let hits = [Hit {
            title: "Página oficial".into(),
            summary: "Python permite fazer contas de forma simples.".into(),
            url: "https://www.python.org/".into(),
        }];
        assert!(
            extract("versão mais recente do Python", false, &hits, false)
                .contains("Não consegui confirmar")
        );
    }
    #[test]
    fn model_summary() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(5)))
                .unwrap();
            let mut raw = Vec::new();
            while !String::from_utf8_lossy(&raw).contains("Japão") {
                let mut bytes = [0; 4096];
                let n = stream.read(&mut bytes).unwrap();
                assert!(n > 0);
                raw.extend_from_slice(&bytes[..n]);
            }
            let body =
                serde_json::json!({"choices":[{"message":{"content":r#"[{"frase":"Tóquio é a capital japonesa","provas":[{"id":1,"trecho":"A capital do Japão é Tóquio."}]}]"#}}]}).to_string();
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body).unwrap();
        });
        let provider = Provider {
            name: "Teste".into(),
            url,
            key: String::new(),
            auth: 2,
            models: vec![],
            enabled: vec!["test".into()],
        };
        let h = Hit {
            title: "Japão".into(),
            url: "https://example.org/jp".into(),
            summary: "A capital do Japão é Tóquio.".into(),
        };
        let response = render(
            "Qual a capital do Japão?",
            "Bing RSS",
            &[h],
            Some((&provider, "test")),
        );
        server.join().unwrap();
        assert_eq!(
            super::super::preview(&response),
            "Tóquio é a capital japonesa [1]"
        );
        assert!(response.contains("https://example.org/jp"));
    }
    #[test]
    fn citations() {
        let h = Hit {
            title: "Japão".into(),
            url: "https://example.org/jp".into(),
            summary: "A capital do Japão é Tóquio. A cidade tem muitos habitantes.".into(),
        };
        let s = render("Qual a capital do Japão?", "Bing RSS", &[h], None);
        assert!(s.contains("Tóquio. [1]"));
        assert!(s.contains("### Fontes"));
        assert_eq!(
            super::super::preview(&s),
            "A capital do Japão é Tóquio. [1]"
        );
    }
}
