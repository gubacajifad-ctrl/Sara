use super::*;
use std::io::Read;
static NEXT: LazyLock<Mutex<HashMap<String, Instant>>> = LazyLock::new(Default::default);
fn hold(host: &str, delay: u64) {
    let mut map = NEXT.lock().unwrap_or_else(|p| p.into_inner());
    let t = Instant::now() + Duration::from_secs(delay.clamp(1, 86400));
    map.entry(host.into())
        .and_modify(|old| *old = (*old).max(t))
        .or_insert(t);
}
fn get(c: &Client, url: &str, args: &[(&str, &str)]) -> Result<String> {
    let target = reqwest::Url::parse(url)?;
    ensure!(
        target.scheme() == "https"
            && target.username().is_empty()
            && target.password().is_none()
            && target.port().is_none(),
        "Origem inválida."
    );
    let host = target.host_str().context("domínio")?.to_owned();
    let wait = match host.as_str() {
        "export.arxiv.org" => 3100,
        "api.semanticscholar.org" => 1100,
        "eutils.ncbi.nlm.nih.gov" => 360,
        _ => 300,
    };
    {
        let mut map = NEXT.lock().unwrap_or_else(|p| p.into_inner());
        let now = Instant::now();
        let entry = map.entry(host.clone()).or_insert(now);
        let delay = entry.saturating_duration_since(now);
        ensure!(delay <= Duration::from_millis(3450), "intervalo do serviço");
        *entry = (*entry).max(now) + Duration::from_millis(wait);
        drop(map);
        std::thread::sleep(delay);
    }
    let mut req = c.get(url).query(args);
    match host.as_str() {
        "oauth.reddit.com" => {
            req = req.header(
                reqwest::header::AUTHORIZATION,
                crate::app::data::sensitive(&format!(
                    "Bearer {}",
                    std::env::var("SARA_REDDIT_TOKEN")?
                ))?,
            )
        }
        "api.openalex.org" => {
            if let Ok(k) = std::env::var("SARA_OPENALEX_KEY") {
                req = req.query(&[("api_key", k)])
            }
        }
        "api.semanticscholar.org" => {
            if let Ok(k) = std::env::var("SARA_SEMANTIC_KEY") {
                req = req.header("x-api-key", crate::app::data::sensitive(&k)?)
            }
        }
        _ => {}
    }
    let res = req.send().map_err(|e| e.without_url())?;
    if matches!(res.status().as_u16(), 429 | 503 | 403) {
        let delay = res
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse().ok())
            .unwrap_or(60);
        hold(&host, delay);
    }
    ensure!(res.status().is_success(), "HTTP {}", res.status());
    let mut buf = Vec::new();
    res.take(4_000_001).read_to_end(&mut buf)?;
    ensure!(buf.len() <= 4_000_000, "limite");
    if buf.starts_with(&[31, 139]) {
        let mut text = String::new();
        flate2::read::GzDecoder::new(&buf[..])
            .take(5_000_000)
            .read_to_string(&mut text)?;
        return Ok(text);
    }
    Ok(String::from_utf8(buf)?)
}
fn json(c: &Client, url: &str, args: &[(&str, &str)]) -> Result<Value> {
    Ok(serde_json::from_str(&get(c, url, args)?)?)
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], |a| a.as_slice())
}
fn abstract_text(v: &Value) -> String {
    let mut words = vec![];
    if let Some(o) = v.as_object() {
        for (w, positions) in o {
            for i in list(positions) {
                if let Some(pos) = i.as_u64().filter(|n| *n < 240) {
                    words.push((pos, w.as_str()))
                }
            }
        }
    }
    words.sort_unstable();
    words
        .into_iter()
        .map(|(_, w)| w)
        .collect::<Vec<_>>()
        .join(" ")
}
fn date(v: &Value) -> String {
    v.as_i64()
        .and_then(|t| chrono::DateTime::from_timestamp(t, 0))
        .map(|d| d.date_naive().to_string())
        .unwrap_or_default()
}
pub(super) fn query(c: &Client, src: Source, q: &str) -> Result<Vec<Record>> {
    let mut out = vec![];
    match src {
        OpenAlex => {
            let v = json(
                c,
                "https://api.openalex.org/works",
                &[
                    ("search", q),
                    ("per_page", "5"),
                    (
                        "select",
                        "id,title,doi,publication_date,abstract_inverted_index,open_access,is_retracted,type,primary_location",
                    ),
                ],
            )?;
            for x in list(&v["results"]) {
                if x["is_retracted"] == true {
                    continue;
                }
                let id = s(&x["doi"]);
                let mut r = record(
                    src,
                    s(&x["title"]),
                    if id.is_empty() { s(&x["id"]) } else { id },
                    &abstract_text(&x["abstract_inverted_index"]),
                    s(&x["publication_date"]),
                );
                r.doi = id.trim_start_matches("https://doi.org/").into();
                if x["type"] == "preprint" {
                    r.kind = "Pré-publicação".into()
                }
                if x["open_access"]["is_oa"] == true {
                    r.full = s(&x["primary_location"]["landing_page_url"]).into()
                }
                out.push(r)
            }
        }
        Semantic => {
            let fields =
                "title,abstract,url,year,citationCount,referenceCount,externalIds,isOpenAccess";
            let v = if let Some(id) = doi(q) {
                let paper = json(
                    c,
                    &format!("https://api.semanticscholar.org/graph/v1/paper/DOI:{id}"),
                    &[(
                        "fields",
                        &format!("{fields},references.title,citations.title"),
                    )],
                )?;
                serde_json::json!({"data":[paper]})
            } else {
                json(
                    c,
                    "https://api.semanticscholar.org/graph/v1/paper/search",
                    &[("query", q), ("limit", "4"), ("fields", fields)],
                )?
            };
            for x in list(&v["data"]) {
                let mut r = record(
                    src,
                    s(&x["title"]),
                    s(&x["url"]),
                    &format!(
                        "Citações registradas: {}. Referências: {}. {}",
                        x["citationCount"],
                        x["referenceCount"],
                        s(&x["abstract"])
                    ),
                    &x["year"].to_string(),
                );
                r.doi = s(&x["externalIds"]["DOI"]).into();
                for (key, label) in [("references", "Referência"), ("citations", "Citado por")] {
                    for paper in list(&x[key]).iter().take(2) {
                        let title = plain(s(&paper["title"]), 125);
                        if !title.is_empty() {
                            r.hit.summary.push_str(&format!(" {label}: {title}."))
                        }
                    }
                }
                if x["isOpenAccess"] == true && !r.doi.is_empty() {
                    r.full = format!("https://doi.org/{}", r.doi)
                }
                out.push(r)
            }
        }
        Crossref | Scielo => {
            let id = doi(q);
            let mut args = vec![("query.title", q), ("rows", "6")];
            if src == Scielo {
                args.push(("filter", "prefix:10.1590"))
            }
            let v = if let Some(id) = id {
                json(c, &format!("https://api.crossref.org/works/{id}"), &[])?
            } else {
                json(c, "https://api.crossref.org/works", &args)?
            };
            let msg = &v["message"];
            for x in if id.is_some() {
                std::slice::from_ref(msg)
            } else {
                list(&msg["items"])
            } {
                let d = s(&x["DOI"]);
                if d.is_empty() || id.is_some_and(|i| !i.eq_ignore_ascii_case(d)) {
                    continue;
                }
                let mut r = record(
                    src,
                    s(&x["title"][0]),
                    &format!("https://doi.org/{d}"),
                    &format!("{} {}", s(&x["container-title"][0]), s(&x["abstract"])),
                    &x["published"]["date-parts"][0][0].to_string(),
                );
                r.doi = d.into();
                r.full = r.hit.url.clone();
                if src == Scielo {
                    r.kind = "Registro Crossref • prefixo SciELO Brasil".into()
                }
                if x["type"] == "posted-content" {
                    r.kind = "Pré-publicação".into()
                }
                out.push(r)
            }
        }
        PubMed | Arxiv => return xml(c, src, q),
        Github | Hub | Stack | Hn | Reddit => {
            let (v, key) = match src {
                Github => (
                    json(
                        c,
                        "https://api.github.com/search/repositories",
                        &[("q", q), ("per_page", "5")],
                    )?,
                    "items",
                ),
                Hub => (
                    json(
                        c,
                        "https://huggingface.co/api/models",
                        &[
                            ("search", q),
                            ("limit", "5"),
                            ("sort", "downloads"),
                            ("direction", "-1"),
                        ],
                    )?,
                    "",
                ),
                Stack => (
                    json(
                        c,
                        "https://api.stackexchange.com/2.3/search/advanced",
                        &[
                            ("site", "stackoverflow"),
                            ("q", q),
                            ("pagesize", "5"),
                            ("sort", "relevance"),
                            ("filter", "withbody"),
                        ],
                    )?,
                    "items",
                ),
                Hn => (
                    json(
                        c,
                        "https://hn.algolia.com/api/v1/search",
                        &[("query", q), ("tags", "story"), ("hitsPerPage", "5")],
                    )?,
                    "hits",
                ),
                _ => (
                    json(
                        c,
                        "https://oauth.reddit.com/search",
                        &[("q", q), ("limit", "5"), ("type", "link")],
                    )?["data"]
                        .take(),
                    "children",
                ),
            };
            if let Some(n) = v["backoff"].as_u64() {
                hold("api.stackexchange.com", n)
            }
            let replies = if src == Stack {
                answers(c, &v)
            } else {
                HashMap::new()
            };
            for x in list(if key.is_empty() { &v } else { &v[key] }) {
                let mut r = match src {
                    Github => record(
                        src,
                        s(&x["full_name"]),
                        s(&x["html_url"]),
                        s(&x["description"]),
                        s(&x["pushed_at"]),
                    ),
                    Hub => record(
                        src,
                        s(&x["id"]),
                        &format!("https://huggingface.co/{}", s(&x["id"])),
                        &list(&x["tags"])
                            .iter()
                            .filter_map(Value::as_str)
                            .take(7)
                            .collect::<Vec<_>>()
                            .join(", "),
                        s(&x["createdAt"]),
                    ),
                    Stack => record(
                        src,
                        s(&x["title"]),
                        s(&x["link"]),
                        s(&x["body"]),
                        &date(&x["creation_date"]),
                    ),
                    Hn => record(
                        src,
                        s(&x["title"]),
                        &format!("https://news.ycombinator.com/item?id={}", s(&x["objectID"])),
                        s(&x["story_text"]),
                        s(&x["created_at"]),
                    ),
                    _ => {
                        let x = &x["data"];
                        record(
                            src,
                            s(&x["title"]),
                            &format!("https://www.reddit.com{}", s(&x["permalink"])),
                            s(&x["selftext"]),
                            &date(&x["created_utc"]),
                        )
                    }
                };
                if let Some(a) = x["question_id"].as_u64().and_then(|i| replies.get(&i)) {
                    r.hit.summary = a.clone();
                    r.kind = "Resposta da comunidade".into();
                } else if matches!(src, Hub | Github | Hn | Stack) {
                    r.full = r.hit.url.clone()
                }
                out.push(r)
            }
        }
        Scholar => {}
        _ => return institutional(c, src, q),
    }
    Ok(out)
}
fn xml(c: &Client, src: Source, q: &str) -> Result<Vec<Record>> {
    let pubmed = src == PubMed;
    let body = if pubmed {
        let result = json(
            c,
            "https://eutils.ncbi.nlm.nih.gov/entrez/eutils/esearch.fcgi",
            &[
                ("db", "pubmed"),
                ("term", q),
                ("retmode", "json"),
                ("retmax", "5"),
                ("sort", "relevance"),
            ],
        )?;
        let ids = list(&result["esearchresult"]["idlist"])
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(",");
        ensure!(!ids.is_empty(), "sem PMID");
        get(
            c,
            "https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi",
            &[("db", "pubmed"), ("retmode", "xml"), ("id", &ids)],
        )?
    } else {
        get(
            c,
            "https://export.arxiv.org/api/query",
            &[("search_query", &format!("all:{q}")), ("max_results", "5")],
        )?
    };
    let doc = roxmltree::Document::parse(
        &body[body
            .find(if pubmed { "<PubmedArticleSet" } else { "<feed" })
            .context("XML")?..],
    )?;
    let mut records = vec![];
    for node in doc
        .descendants()
        .filter(|n| n.has_tag_name(if pubmed { "PubmedArticle" } else { "entry" }))
    {
        let field = |tag: &str| {
            node.descendants()
                .find(|n| n.has_tag_name(tag))
                .map(|n| {
                    n.descendants()
                        .filter(|t| t.is_text())
                        .filter_map(|t| t.text())
                        .collect::<String>()
                })
                .unwrap_or_default()
        };
        if !pubmed {
            let url = field("id").replace("http://arxiv.org", "https://arxiv.org");
            let mut r = record(
                src,
                &field("title"),
                &url,
                &field("summary"),
                &field("published"),
            );
            r.full = url.replace("/abs/", "/html/");
            records.push(r);
            continue;
        }
        let types = node
            .descendants()
            .filter(|n| n.has_tag_name("PublicationType"))
            .filter_map(|n| n.text())
            .collect::<Vec<_>>();
        if types.contains(&"Retracted Publication") {
            continue;
        }
        let year = node
            .descendants()
            .find(|n| n.has_tag_name("PubDate"))
            .and_then(|n| n.descendants().find(|x| x.has_tag_name("Year")))
            .and_then(|n| n.text())
            .unwrap_or("");
        let abstract_body = node
            .descendants()
            .filter(|n| n.has_tag_name("AbstractText"))
            .map(|n| {
                format!(
                    "{} {}",
                    n.attribute("Label").unwrap_or(""),
                    n.descendants()
                        .filter(|t| t.is_text())
                        .filter_map(|t| t.text())
                        .collect::<String>()
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        let abstract_body =
            if abstract_body.contains("(STRONG)") && abstract_body.contains("(CONDITIONAL)") {
                let end = abstract_body
                    .char_indices()
                    .nth_back(1120)
                    .map_or(0, |x| x.0);
                abstract_body[end..].to_owned()
            } else if abstract_body.chars().count() > 1150 {
                let end = abstract_body
                    .char_indices()
                    .nth_back(745)
                    .map_or(0, |x| x.0);
                format!("{} … {}", plain(&abstract_body, 380), &abstract_body[end..])
            } else {
                abstract_body
            };
        let mut r = record(
            src,
            &field("ArticleTitle"),
            &format!("https://pubmed.ncbi.nlm.nih.gov/{}/", field("PMID")),
            &abstract_body,
            year,
        );
        for (name, label) in [
            ("Preprint", "Pré-publicação"),
            ("Meta-Analysis", "Meta-análise"),
            ("Systematic Review", "Revisão sistemática"),
            ("Randomized Controlled Trial", "Ensaio randomizado"),
            ("Observational Study", "Estudo observacional"),
            ("Case Reports", "Relato de caso"),
            ("Review", "Revisão"),
        ] {
            if types.contains(&name) {
                r.kind = label.into();
                break;
            }
        }
        for id in node.descendants().filter(|n| {
            n.has_tag_name("ArticleId") && n.ancestors().all(|a| !a.has_tag_name("Reference"))
        }) {
            let val = id.text().unwrap_or("");
            match id.attribute("IdType") {
                Some("doi") => r.doi = val.into(),
                Some("pmc") if val.starts_with("PMC") => {
                    r.full = format!("https://pmc.ncbi.nlm.nih.gov/articles/{val}/")
                }
                _ => {}
            }
        }
        records.push(r)
    }
    Ok(records)
}
fn institutional(c: &Client, src: Source, q: &str) -> Result<Vec<Record>> {
    if src == Official
        && q.contains("populacao")
        && q.split_whitespace().all(|w| {
            matches!(
                w,
                "ibge"
                    | "populacao"
                    | "brasileira"
                    | "brasil"
                    | "estimada"
                    | "qual"
                    | "atual"
                    | "hoje"
                    | "segundo"
                    | "ultima"
                    | "estimativa"
                    | "residente"
            )
        })
    {
        let url = "https://servicodados.ibge.gov.br/api/v3/agregados/6579/periodos/-1/variaveis/9324?localidades=N1%5Ball%5D";
        if let Ok(v) = json(c, url, &[])
            && let Some((yr, n)) = v[0]["resultados"][0]["series"][0]["serie"]
                .as_object()
                .and_then(|m| m.iter().next())
            && let Ok(n) = s(n).parse::<u64>()
        {
            return Ok(vec![record(
                src,
                "IBGE • População residente estimada do Brasil",
                url,
                &format!("Em {yr}, o IBGE estimou a população do Brasil em {n} pessoas."),
                yr,
            )]);
        }
    }
    let custom = [custom_domain(q).unwrap_or_default()];
    let clean = q
        .split_whitespace()
        .filter(|w| !w.starts_with("site:"))
        .collect::<Vec<_>>()
        .join(" ");
    let q = clean.as_str();
    let domains: &[&str] = match src {
        Custom => &custom,
        Official => {
            if q.contains("ibge") {
                &["ibge.gov.br"]
            } else {
                &["gov.br", "gov"]
            }
        }
        University => &["usp.br", "unicamp.br", "edu", "ufrj.br", "ufmg.br"],
        Docs => &[
            "docs.rs",
            "rust-lang.org",
            "docs.python.org",
            "developer.mozilla.org",
            "learn.microsoft.com",
            "docs.github.com",
            "react.dev",
            "nodejs.org",
            "docs.docker.com",
            "kotlinlang.org",
            "docs.oracle.com",
            "docs.rs",
            "go.dev",
            "docs.flutter.dev",
            "docs.djangoproject.com",
            "pytorch.org",
            "docs.nvidia.com",
            "platform.openai.com",
        ],
        _ => &[],
    };
    let domain = domains
        .iter()
        .find(|d| {
            d.split('.').any(|w| {
                w.len() > 2 && q.contains(w) && !matches!(w, "docs" | "org" | "com" | "gov")
            })
        })
        .copied()
        .unwrap_or(domains[0]);
    // A biblioteca padrão do Python publica uma página por módulo.
    // Aceita somente identificadores e páginas que realmente responderam.
    if domain == "docs.python.org"
        && let Some(module) = q.strip_prefix("python ")
        && !module.is_empty()
        && module.len() <= 64
        && module
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        let mut pages = vec![format!("{module}.html")];
        let mut records = Vec::new();
        let mut index = 0;
        while index < pages.len() && records.len() < 3 {
            let url = format!("https://docs.python.org/3/library/{}", pages[index]);
            index += 1;
            let Ok(html) = get(c, &url, &[]) else {
                continue;
            };
            let doc = scraper::Html::parse_document(&html);
            let extract = |selector: &str| {
                doc.select(&scraper::Selector::parse(selector).unwrap())
                    .map(|el| el.text().collect::<String>())
                    .find(|t| t.len() > 20)
            };
            let Some(title) = extract("title") else {
                continue;
            };
            if index == 1 && !fold(&title).contains(module) {
                continue;
            }
            if index == 1 {
                let prefix = format!("{module}-");
                for link in doc.select(&scraper::Selector::parse("a[href]").unwrap()) {
                    let Some(path) = link.attr("href") else {
                        continue;
                    };
                    let path = path.split('#').next().unwrap_or_default();
                    if path.starts_with(&prefix)
                        && path.ends_with(".html")
                        && path
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
                        && !pages.iter().any(|p| p == path)
                    {
                        pages.push(path.to_owned());
                        if pages.len() >= 4 {
                            break;
                        }
                    }
                }
            }
            if let Some(body) = extract("section p") {
                let title = if index == 1 {
                    title
                } else {
                    format!("{module} — {title}")
                };
                let mut row = record(src, &title, &url, &body, "");
                row.kind = "Biblioteca padrão do Python".into();
                records.push(row);
            }
        }
        if !records.is_empty() {
            return Ok(records);
        }
    }
    let mut out = vec![];
    for query in [format!("{q} site:{domain}"), q.to_owned()] {
        for h in web(c, &query).unwrap_or_default() {
            if matches!(src, Official | University | Docs)
                && q.split_whitespace().any(|w| {
                    !matches!(w, "ibge" | "usp" | "pesquisa" | "python" | "rust")
                        && w.len() > 3
                        && !fold(&format!("{} {}", h.title, h.summary)).contains(w)
                })
            {
                continue;
            }
            if host(&h.url).is_some_and(|v| {
                domains
                    .iter()
                    .any(|d| v == *d || v.ends_with(&format!(".{d}")))
            }) {
                let mut r = record(src, &h.title, &h.url, &h.summary, "");
                r.full = h.url;
                out.push(r)
            }
        }
        if !out.is_empty() || src == Custom {
            break;
        }
    }
    Ok(out)
}
fn answers(c: &Client, v: &Value) -> HashMap<u64, String> {
    let mut result = HashMap::new();
    let ids = list(&v["items"])
        .iter()
        .filter_map(|x| x["question_id"].as_u64())
        .take(4)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(";");
    if ids.is_empty() || v["quota_remaining"] == 0 {
        return result;
    }
    let Ok(data) = json(
        c,
        &format!("https://api.stackexchange.com/2.3/questions/{ids}/answers"),
        &[
            ("site", "stackoverflow"),
            ("sort", "votes"),
            ("filter", "withbody"),
            ("pagesize", "20"),
        ],
    ) else {
        return result;
    };
    if let Some(n) = data["backoff"].as_u64() {
        hold("api.stackexchange.com", n)
    }
    for a in list(&data["items"]) {
        if let Some(id) = a["question_id"].as_u64() {
            let body = plain(s(&a["body"]), 950);
            if !body.is_empty() && read::useful(&body) {
                result.entry(id).or_insert(body);
            }
        }
    }
    result
}
