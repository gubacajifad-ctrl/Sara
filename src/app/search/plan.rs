use super::super::commands::fold;
use super::*;
use std::collections::HashSet;
#[derive(Default)]
pub(super) struct Ledger {
    seen: HashSet<String>,
    pub(super) hits: Vec<Hit>,
}
impl Ledger {
    pub(super) fn add(&mut self, mut h: Hit) {
        let Some(url) = read::canonical(&h.url) else {
            return;
        };
        if h.title.is_empty()
            || !read::useful(&h.title)
            || !read::useful(&h.summary)
            || self.seen.contains(&url)
            || self
                .hits
                .iter()
                .any(|v| v.summary == h.summary && v.title == h.title)
        {
            return;
        }
        self.seen.insert(url.clone());
        h.url = url;
        self.hits.push(h);
    }
}
pub(crate) fn repos(q: &str) -> Vec<String> {
    let mut out = Vec::new();
    for word in q.split_whitespace() {
        let s = word.trim_matches(|c: char| {
            matches!(c, ',' | '.' | '?' | '!' | '(' | ')' | '<' | '>' | '"' | ':')
        });
        let s = s.strip_prefix("https://").unwrap_or(s);
        let github = s.starts_with("github.com/");
        if !github && !fold(q).contains("github") {
            continue;
        }
        let mut parts = s.trim_start_matches("github.com/").split('/');
        let Some(a) = parts.next() else { continue };
        let Some(b) = parts.next() else { continue };
        let b = b.trim_end_matches(".git");
        if [a, b].iter().all(|v| {
            v.len() <= 100
                && v.bytes().next().is_some_and(|c| c.is_ascii_alphanumeric())
                && v.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
        }) {
            let name = format!("{a}/{b}");
            if !out.contains(&name) {
                out.push(name);
            }
        }
        if out.len() == 2 {
            break;
        }
    }
    out
}
pub(super) fn github(c: &Client, id: &str) -> Result<Vec<Hit>> {
    let raw = fetch(c, &format!("https://api.github.com/repos/{id}"), &[])?;
    let info: serde_json::Value = serde_json::from_str(&raw)?;
    let name = info["full_name"]
        .as_str()
        .context("Repositório não localizado")?;
    ensure!(name.eq_ignore_ascii_case(id), "Repositório renomeado");
    let title = format!("{name} • GitHub");
    let url = format!("https://github.com/{name}");
    let mut data = vec![plain(info["description"].as_str().unwrap_or(""), 340)];
    for (key, label) in [
        ("language", "Linguagem principal"),
        ("pushed_at", "Último envio"),
        ("default_branch", "Branch padrão"),
    ] {
        if let Some(v) = info[key].as_str() {
            data.push(format!("{label}: {v}."));
        }
    }
    if let Some(v) = info["license"]["spdx_id"]
        .as_str()
        .filter(|v| *v != "NOASSERTION")
    {
        data.push(format!("Licença: {v}."));
    }
    let mut hits = vec![Hit {
        title,
        url: url.clone(),
        summary: data.join(" "),
    }];
    if let Some(branch) = info["default_branch"].as_str().filter(|b| {
        b.bytes()
            .all(|x| x.is_ascii_alphanumeric() || b"._-".contains(&x))
    }) && let Ok(md) = fetch(
        c,
        &format!("https://raw.githubusercontent.com/{id}/{branch}/README.md"),
        &[],
    ) {
        let mut code = false;
        let lines = md
            .lines()
            .filter(|line| {
                if line.trim().starts_with("```") {
                    code = !code;
                    return false;
                }
                !code
                    && line.len() > 55
                    && !line.starts_with(['<', '!', '[', '|', '#', ' '])
                    && read::useful(line)
            })
            .take(6)
            .collect::<Vec<_>>()
            .join(" ");
        if lines.len() > 50 {
            hits.push(Hit {
                title: format!("{id} • README"),
                url: format!("{url}/blob/{branch}/README.md"),
                summary: plain(&lines, 950),
            });
        }
    }
    Ok(hits)
}
pub(super) fn comparison(q: &str) -> Option<(&str, &str)> {
    let q = q.trim_end_matches(['.', '?', '!']);
    let s = [
        "compare ",
        "comparar ",
        "comparação entre ",
        "qual a diferença entre ",
        "diferença entre ",
        "qual é melhor, ",
        "qual é melhor: ",
        "qual é melhor ",
    ]
    .iter()
    .find_map(|p| {
        q.get(..p.len())
            .filter(|s| s.to_lowercase() == *p)
            .map(|_| &q[p.len()..])
    });
    let source = s.unwrap_or(q);
    let (a, b) = source
        .split_once(" vs ")
        .or_else(|| source.split_once(" vs. "))
        .or_else(|| source.split_once(" versus "))
        .or_else(|| {
            s.and_then(|_| {
                source
                    .split_once(" e ")
                    .or_else(|| source.split_once(" ou "))
            })
        })?;

    let a = a.trim().trim_start_matches("o ").trim_start_matches("a ");
    let b = b.trim().trim_start_matches("o ").trim_start_matches("a ");
    (!a.is_empty() && !b.is_empty()).then_some((a, b))
}
fn story(title: &str, url: &str) -> bool {
    let t = fold(title);
    ![
        "/playlist/",
        "/videos/",
        "/video/",
        "publicitario",
        "patrocinado",
        "publieditorial",
        "publipost",
        "/ao-vivo/",
    ]
    .iter()
    .any(|v| url.contains(v))
        && ![
            "videos:",
            "video:",
            "ao vivo:",
            "assista",
            "veja os destaques",
        ]
        .iter()
        .any(|v| t.starts_with(v))
}
fn article_text(h: &mut Hit) {
    let title = h.title.split_once(" • ").map_or(h.title.as_str(), |v| v.1);
    let key = fold(title);
    let words: Vec<_> = key
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| {
            w.len() >= 4
                && !matches!(
                    *w,
                    "para"
                        | "como"
                        | "apos"
                        | "sobre"
                        | "esta"
                        | "mais"
                        | "entre"
                        | "pela"
                        | "pelo"
                )
        })
        .collect();
    let mut page = Hit {
        title: title.into(),
        url: h.url.clone(),
        summary: String::new(),
    };
    if read::enrich(&mut page, title) {
        let related = page
            .summary
            .split_inclusive(". ")
            .filter(|sentence| {
                let f = fold(sentence);
                words.iter().filter(|w| f.contains(**w)).count() >= words.len().clamp(1, 2)
            })
            .collect::<String>();
        if related.len() >= 45 {
            h.summary = related;
            h.url = page.url;
        }
    }
}
fn news(c: &Client, q: &str) -> Vec<Hit> {
    let f = fold(q);
    let ai = f.contains("inteligencia artificial");
    let tech = f.contains("tecnologia") || ai;
    let feed = if ai {
        "https://tecnoblog.net/tema/inteligencia-artificial/feed/"
    } else if tech {
        "https://g1.globo.com/rss/g1/tecnologia/"
    } else {
        "https://g1.globo.com/rss/g1/"
    };
    let topic = f
        .split_once(" sobre ")
        .map(|v| v.1)
        .or_else(|| f.split_once(" de ").map(|v| v.1))
        .unwrap_or("")
        .trim_end_matches(['?', '.']);
    let mut hits = Vec::new();
    for url in [
        feed,
        if ai {
            "https://canaltech.com.br/rss/"
        } else {
            "https://agenciabrasil.ebc.com.br/rss/ultimasnoticias/feed.xml"
        },
    ] {
        let Ok(raw) = fetch(c, url, &[]) else {
            continue;
        };
        let Ok(xml) = roxmltree::Document::parse(&raw) else {
            continue;
        };
        for item in xml.descendants().filter(|n| n.has_tag_name("item")) {
            let field = |k: &str| {
                item.children()
                    .find(|n| n.has_tag_name(k))
                    .and_then(|n| n.text())
                    .unwrap_or("")
                    .trim()
            };
            let Ok(date) = chrono::DateTime::parse_from_rfc2822(field("pubDate")) else {
                continue;
            };
            let age = (chrono::Utc::now() - date.with_timezone(&chrono::Utc)).num_hours();
            if !(0..=if f.contains("24 horas") { 23 } else { 72 }).contains(&age) {
                continue;
            }
            if !story(field("title"), field("link")) {
                continue;
            }
            let title = plain(field("title"), 155);
            if ai
                && ![
                    "inteligencia artificial",
                    " ia ",
                    "chatgpt",
                    "openai",
                    "gemini",
                    "anthropic",
                ]
                .iter()
                .any(|t| fold(&format!(" {title} ")).contains(t))
            {
                continue;
            }
            if !(topic.is_empty()
                || topic == "hoje"
                || tech && url == feed
                || fold(&title).contains(topic))
            {
                continue;
            }
            hits.push(Hit {
                title: format!(
                    "{} • {}",
                    date.with_timezone(&chrono::Local).format("%d/%m/%Y %H:%M"),
                    title
                ),
                url: field("link").into(),
                summary: plain(field("description"), 320),
            });
            if hits.len() >= 3 || url == feed && !tech {
                break;
            }
        }
        if hits.len() >= 3 {
            break;
        }
    }
    hits
}
fn product(c: &Client, subject: &str, wiki: bool) -> Vec<Hit> {
    let mut out = Vec::new();
    if wiki
        && let Ok(items) = wikipedia(c, subject)
        && let Some(h) = items
            .into_iter()
            .find(|h| fold(&h.title).contains(&fold(subject)))
    {
        out.push(h);
    }
    if let Ok(items) = web(c, &format!("{subject} especificações técnicas")) {
        let subject_key = fold(subject);
        for mut h in items.into_iter().take(3) {
            if !fold(&format!("{} {}", h.title, h.summary)).contains(&subject_key) {
                continue;
            }
            if read::enrich(&mut h, subject) && fold(&h.summary).contains(&subject_key) {
                out.push(h);
                break;
            }
        }
    }
    out
}
fn parallel<T: Send>(a: &str, b: &str, work: impl Fn(&str) -> T + Sync) -> (T, T) {
    std::thread::scope(|s| {
        let task = s.spawn(|| work(a));
        let second = work(b);
        (task.join().unwrap(), second)
    })
}
pub(super) fn run(q: &str, wiki: bool, allow_wiki: bool) -> Result<(&'static str, Vec<Hit>)> {
    let c = client()?;
    let f = fold(q);
    let mut ledger = Ledger::default();
    let repos = repos(q);
    if !wiki
        && repos.is_empty()
        && !f.contains("noticias")
        && let Some(rows) = catalog::lookup(&c, &f)
    {
        return Ok(("Documentos", rows));
    }
    if !wiki && !repos.is_empty() {
        for repo in repos {
            if f.contains("arquitetura") {
                let url =
                    format!("https://raw.githubusercontent.com/{repo}/HEAD/docs/ARCHITECTURE.md");
                if let Ok(text) = fetch(&c, &url, &[])
                    && read::useful(&text)
                {
                    let flow = text
                        .split_once("## Request flow")
                        .map_or(text.as_str(), |x| x.1);
                    ledger.add(Hit {
                        title: format!("{repo} • Architecture"),
                        url,
                        summary: plain(
                            &flow
                                .replace('`', "")
                                .split_whitespace()
                                .collect::<Vec<_>>()
                                .join(" "),
                            1450,
                        ),
                    })
                }
            }
            for h in github(&c, &repo).map_err(|_| {
                anyhow::anyhow!(
                    "Não consegui verificar o repositório {repo} na API pública do GitHub."
                )
            })? {
                ledger.add(h);
            }
        }
        return Ok(("GitHub", ledger.hits));
    }
    if !wiki && let Some(papers) = special::papers(&c, &f) {
        for h in papers {
            ledger.add(h)
        }
        return Ok((special::NAME, ledger.hits));
    }
    if !wiki && deep::complex(q) {
        return Ok(("Aprofundada", deep::run(&c, q, allow_wiki)));
    }
    if !wiki && let Some(rows) = special::search(&c, q) {
        for h in rows {
            ledger.add(h)
        }
        return Ok((special::NAME, ledger.hits));
    }
    if !wiki && let Some((a, b)) = comparison(q) {
        let (left, right) = parallel(a, b, |s| product(&c, s, allow_wiki));
        for h in left.into_iter().chain(right) {
            ledger.add(h);
        }
        return Ok(("Comparação", ledger.hits));
    }
    let recent = !wiki
        && (f.contains("noticias") || f.contains("manchetes") || f.starts_with("novidades sobre "));
    if recent {
        let mut articles = news(&c, q);
        if !articles.is_empty() {
            std::thread::scope(|s| {
                for h in articles.iter_mut().take(3) {
                    s.spawn(|| article_text(h));
                }
            });
            for h in articles {
                ledger.add(h);
            }
            if !ledger.hits.is_empty() {
                return Ok(("Notícias", ledger.hits));
            }
        }
    }
    let topic = q;
    let (name, mut items) = results(&c, topic, wiki, allow_wiki)?;
    if name == "Web" {
        let n = 2;
        items.truncate(n);
        let mut read_count = 0;
        std::thread::scope(|s| {
            let jobs: Vec<_> = items
                .iter_mut()
                .map(|h| {
                    s.spawn(|| {
                        let mut page = Hit {
                            title: h.title.clone(),
                            url: h.url.clone(),
                            summary: String::new(),
                        };
                        if read::enrich(&mut page, topic) {
                            let mut candidate = vec![page];
                            rank(&mut candidate, topic);
                            if let Some(page) = candidate.pop() {
                                h.summary = plain(&format!("{} {}", h.summary, page.summary), 780);
                                h.url = page.url;
                                return true;
                            }
                        }
                        false
                    })
                })
                .collect();
            for j in jobs {
                if j.join().unwrap_or(false) {
                    read_count += 1;
                }
            }
        });
        for h in items {
            ledger.add(h);
        }
        if read_count == 0 && ledger.hits.len() < 2 {
            let follow = format!("{} dados oficiais", topic);
            if let Ok(extra) = web(&c, &follow) {
                for mut h in extra.into_iter().take(3) {
                    if !ledger.seen.contains(&h.url) {
                        if read::enrich(&mut h, topic) {
                            ledger.add(h);
                            break;
                        }
                    }
                }
            }
        }
    } else {
        for h in items {
            ledger.add(h);
        }
    }
    ledger.hits.truncate(3);
    Ok((name, ledger.hits))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_aggregated_video() {
        assert!(!story(
            "VÍDEOS: jornal",
            "https://g1.globo.com/playlist/hoje"
        ));
        assert!(story(
            "Estudo publicado hoje",
            "https://agenciabrasil.ebc.com.br/noticia/estudo"
        ));
    }
    #[test]
    fn dedup() {
        let mut ledger = Ledger::default();
        for url in [
            "https://www.example.org/a",
            "https://www.example.org/a#top",
            "https://www.example.org/a?utm_source=test",
        ] {
            ledger.add(Hit {
                title: "Título".into(),
                url: url.into(),
                summary: "Texto".into(),
            });
        }
        assert_eq!(ledger.hits.len(), 1);
        assert_eq!(
            comparison("Compare iPhone 15 e iPhone 16"),
            Some(("iPhone 15", "iPhone 16"))
        );
        assert_eq!(
            repos("Analise https://github.com/assafelovic/gpt-researcher/tree/master"),
            vec!["assafelovic/gpt-researcher"]
        );
    }
    #[test]
    #[ignore = "fontes públicas, rede"]
    fn real_topics() {
        for q in [
            "notícias recentes do Brasil",
            "Compare iPhone 15 e iPhone 16",
            "Compare no GitHub assafelovic/gpt-researcher e assafelovic/gptr-mcp",
            "Analise a fundo energia solar no Brasil",
        ] {
            let (name, hits) = run(q, false, true).unwrap();
            println!("{q} => {name} {}", hits.len());
            for h in &hits {
                println!("{} {} {}", h.title, h.url, plain(&h.summary, 140));
            }
            assert!(hits.len() >= 2, "{q}");
        }
    }
}
