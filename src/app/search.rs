//! Read public RSS feeds and Wikipedia. Never execute commands from results.
use anyhow::{Context, Result, ensure};
use reqwest::{Url, blocking::Client};
use std::{io::Read, time::Duration};
pub const HEADER: &str = "## Pesquisa • ";
struct Hit {
    title: String,
    url: String,
    summary: String,
}
pub fn host(raw: &str) -> Option<String> {
    let url = Url::parse(raw).ok()?;
    if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    Some(url.host_str()?.trim_start_matches("www.").to_owned())
}
pub fn preview(text: &str) -> &str {
    if text.starts_with(HEADER) {
        text.lines()
            .nth(1)
            .unwrap_or(text)
            .trim_start_matches("### ")
    } else {
        text
    }
}
fn plain(input: &str, limit: usize) -> String {
    let mut tag = false;
    let mut s = String::new();
    for c in input.chars() {
        match c {
            '<' => tag = true,
            '>' if tag => tag = false,
            _ if tag => {}
            _ if c.is_whitespace() => {
                if !s.ends_with(' ') {
                    s.push(' ')
                }
            }
            _ if !c.is_control() => s.push(c),
            _ => {}
        }
    }
    let s = s
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ");
    let s = s.trim();
    match s.char_indices().nth(limit) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}
fn fetch(client: &Client, base: &str, params: &[(&str, &str)]) -> Result<String> {
    let mut body = String::new();
    client
        .get(base)
        .query(params)
        .send()?
        .error_for_status()?
        .take(1024 * 1024 + 1)
        .read_to_string(&mut body)?;
    ensure!(body.len() <= 1024 * 1024, "Resposta muito grande.");
    Ok(body)
}
fn rss(body: &str, news: bool) -> Result<Vec<Hit>> {
    let xml = roxmltree::Document::parse(body)?;
    let mut hits = Vec::new();
    for item in xml.descendants().filter(|n| n.has_tag_name("item")) {
        let field = |k: &str| {
            item.children()
                .find(|n| n.has_tag_name(k))
                .and_then(|n| n.text())
                .unwrap_or("")
                .trim()
        };
        let url = field("link");
        let title = plain(field("title"), 135);
        if host(url).is_none()
            || url.len() > 3072
            || title.is_empty()
            || hits.iter().any(|h: &Hit| h.url == url || h.title == title)
        {
            continue;
        }
        let summary = if news {
            chrono::DateTime::parse_from_rfc2822(field("pubDate"))
                .map(|t| {
                    t.with_timezone(&chrono::Local)
                        .format("%d/%m/%Y às %H:%M")
                        .to_string()
                })
                .unwrap_or_default()
        } else {
            plain(field("description"), 220)
        };
        hits.push(Hit {
            title,
            url: url.into(),
            summary,
        });
        if hits.len() == if news { 4 } else { 10 } {
            break;
        }
    }
    Ok(hits)
}
fn wikipedia(c: &Client, q: &str) -> Result<Vec<Hit>> {
    let body = fetch(
        c,
        "https://pt.wikipedia.org/w/api.php",
        &[
            ("action", "query"),
            ("list", "search"),
            ("srsearch", q),
            ("srlimit", "4"),
            ("format", "json"),
        ],
    )?;
    let data: serde_json::Value = serde_json::from_str(&body)?;
    let items = data["query"]["search"]
        .as_array()
        .context("Wikipédia indisponível.")?;
    Ok(items
        .iter()
        .filter_map(|v| {
            Some(Hit {
                title: plain(v["title"].as_str()?, 130),
                url: format!("https://pt.wikipedia.org/?curid={}", v["pageid"].as_u64()?),
                summary: plain(v["snippet"].as_str()?, 220),
            })
        })
        .collect())
}
fn rank(hits: &mut Vec<Hit>, q: &str) {
    let query = super::commands::fold(q);
    let tokens: Vec<_> = query
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| {
            s.chars().count() >= 3
                && !matches!(
                    *s,
                    "como"
                        | "qual"
                        | "quais"
                        | "quanto"
                        | "quem"
                        | "esta"
                        | "para"
                        | "pela"
                        | "pelos"
                        | "dos"
                        | "das"
                        | "com"
                        | "sem"
                        | "que"
                        | "tem"
                        | "uma"
                        | "sao"
                        | "foi"
                        | "ser"
                        | "hoje"
                        | "atual"
                        | "mais"
                        | "agora"
                        | "sobre"
                        | "pesquisa"
                        | "versao"
                        | "recente"
                        | "internet"
                        | "onde"
                        | "quando"
                )
        })
        .collect();
    if tokens.is_empty() {
        return;
    }
    let mut scored = Vec::new();
    for h in hits.drain(..) {
        let title = super::commands::fold(&h.title);
        let body = super::commands::fold(&h.summary);
        let mut matched = 0;
        let mut score = 0;
        for word in &tokens {
            if title.contains(word) {
                score += 3;
                matched += 1;
            } else if body.contains(word) {
                score += 1;
                matched += 1;
            }
        }
        if matched >= tokens.len().div_ceil(2).max(2).min(tokens.len()) {
            scored.push((score, h));
        }
    }
    scored.sort_by_key(|a| std::cmp::Reverse(a.0));
    hits.extend(scored.into_iter().take(4).map(|a| a.1));
}
// Put the subject first for search feeds that over-weight the first term.
fn terms(query: &str) -> String {
    let lower = super::commands::fold(query);
    for prefix in [
        "versao mais recente do ",
        "versao mais recente da ",
        "versao mais recente de ",
        "ultima versao do ",
        "ultima versao da ",
        "ultima versao de ",
        "versao atual do ",
        "versao atual da ",
        "versao atual de ",
    ] {
        if let Some((_, subject)) = lower.split_once(prefix)
            && !subject.is_empty()
        {
            let n = subject.chars().count();
            if let Some((start, _)) = query.char_indices().rev().nth(n - 1) {
                return format!("{} versão mais recente", &query[start..]);
            }
        }
    }
    query.to_owned()
}
fn web(client: &Client, q: &str) -> Result<Vec<Hit>> {
    let subject = terms(q);
    let q = subject.as_str();
    let fetch_feed = |term: &str| -> Result<Vec<Hit>> {
        let body = fetch(
            client,
            "https://www.bing.com/search",
            &[
                ("format", "rss"),
                ("q", term),
                ("setlang", "pt-BR"),
                ("cc", "BR"),
            ],
        )?;
        let mut hits = rss(&body, false)?;
        rank(&mut hits, q);
        Ok(hits)
    };
    let mut hits = fetch_feed(q)?;
    if hits.is_empty()
        && let Some((first, rest)) = q.split_once(' ')
    {
        let rest = rest.trim_start_matches("de ");
        if !rest.is_empty() {
            hits = fetch_feed(&format!("{rest} {first}"))?;
        }
    }
    Ok(hits)
}
pub fn find(q: &str, wiki: bool, allow_wiki: bool) -> Result<String> {
    let client = Client::builder()
        .https_only(true)
        .user_agent("Sara/1.1 (https://github.com/gubacajifad-ctrl/Sara)")
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(9))
        .build()?;
    let folded = super::commands::fold(q);
    let news = folded.contains("noticias") || folded.contains("manchetes");
    let (name, hits) = if wiki {
        ("Wikipédia", wikipedia(&client, q))
    } else if news {
        let key = q.split_once(" sobre ").map_or(q, |(_, s)| s);
        let feed = if matches!(
            folded.as_str(),
            "noticias" | "ultimas noticias" | "noticias de hoje" | "manchetes"
        ) {
            fetch(
                &client,
                "https://news.google.com/rss",
                &[("hl", "pt-BR"), ("gl", "BR"), ("ceid", "BR:pt-419")],
            )
        } else {
            fetch(
                &client,
                "https://news.google.com/rss/search",
                &[
                    ("q", key),
                    ("hl", "pt-BR"),
                    ("gl", "BR"),
                    ("ceid", "BR:pt-419"),
                ],
            )
        };
        ("Google Notícias", feed.and_then(|b| rss(&b, true)))
    } else {
        match web(&client, q) {
            Ok(items) if !items.is_empty() => ("Bing RSS", Ok(items)),
            _ if allow_wiki => ("Wikipédia", wikipedia(&client, q)),
            res => ("Bing RSS", res),
        }
    };
    let hits = hits.map_err(|_| {
        anyhow::anyhow!("Não foi possível consultar {name}. Confira a conexão ou tente novamente.")
    })?;
    if hits.is_empty() {
        return Ok(format!(
            "Não encontrei resultados no {name}. Tente termos mais específicos."
        ));
    }
    let mut s = format!("{HEADER}{name}");
    for h in hits {
        s.push_str(&format!("\n### {}\n{}\n{}\n", h.title, h.summary, h.url));
    }
    Ok(s)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_queries() {
        assert_eq!(
            terms("Qual a última versão do Python"),
            "Python versão mais recente"
        );
        assert_eq!(
            terms("versão mais recente da linguagem Rust"),
            "linguagem Rust versão mais recente"
        );
        assert_eq!(terms("Monty Python"), "Monty Python");
    }
    #[test]
    fn ranking() {
        let mut hits: Vec<_> = [
            "Receita Federal",
            "Receita de pão de queijo",
            "Guia de pão de queijo",
        ]
        .into_iter()
        .map(|t| Hit {
            title: t.into(),
            url: String::new(),
            summary: String::new(),
        })
        .collect();
        rank(&mut hits, "receita pão de queijo");
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].title, "Receita de pão de queijo");
    }
    #[test]
    fn safe_feed() {
        let data = "<rss><item><title>Teste &amp; notícia</title><description><![CDATA[<b>São Paulo</b>]]></description><link>https://example.org</link></item><item><title>Outro</title><link>file:///tmp/a</link></item></rss>";
        let hits = rss(data, false).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].summary, "São Paulo");
        assert_eq!(hits[0].title, "Teste & notícia");
        assert!(host("https://user@evil.com").is_none());
        assert!(rss("bad", false).is_err());
    }
    #[test]
    #[ignore = "consultas na internet"]
    fn live_search() {
        let mut failures = vec![];
        for (q, wiki, term) in [
            ("Rust linguagem de programação", false, "rust"),
            ("receita pão de queijo", false, "queijo"),
            ("telescópio James Webb", false, "webb"),
            ("notícias sobre tecnologia", false, "tecnolog"),
            ("Machado de Assis", true, "assis"),
            ("capital do Japão", false, "toquio"),
            ("cotação do dólar hoje", false, "dolar"),
            ("versão mais recente do Python", false, "python"),
        ] {
            let start = std::time::Instant::now();
            match find(q, wiki, true) {
                Ok(text)
                    if text.contains("https://")
                        && super::super::commands::fold(
                            &text.lines().skip(1).take(2).collect::<Vec<_>>().join(" "),
                        )
                        .contains(term)
                        && (term != "python"
                            || text
                                .lines()
                                .find(|s| s.starts_with("https://"))
                                .and_then(host)
                                .as_deref()
                                == Some("python.org")) =>
                {
                    println!("{q}: {:?} {}", start.elapsed(), preview(&text))
                }
                other => failures.push((
                    q,
                    format!("{other:?}").chars().take(240).collect::<String>(),
                )),
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
    }
}
