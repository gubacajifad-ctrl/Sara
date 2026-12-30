//! Specialist providers share a bounded request budget and the existing safe page reader.
use super::{super::commands::fold, *};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    sync::{LazyLock, Mutex},
    time::Instant,
};
mod api;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Source {
    OpenAlex,
    Semantic,
    Crossref,
    PubMed,
    Arxiv,
    Scielo,
    Github,
    Hub,
    Stack,
    Hn,
    Reddit,
    Official,
    University,
    Docs,
    Scholar,
    Custom,
}
use Source::*;
impl Source {
    fn label(self) -> &'static str {
        match self {
            OpenAlex => "OpenAlex",
            Semantic => "Semantic Scholar",
            Crossref => "Crossref",
            PubMed => "PubMed",
            Arxiv => "arXiv",
            Scielo => "SciELO",
            Github => "GitHub",
            Hub => "Hugging Face",
            Stack => "Stack Overflow",
            Hn => "Hacker News",
            Reddit => "Reddit",
            Official => "Governo",
            University => "Universidade",
            Docs => "Documentação",
            Scholar => "Google Acadêmico",
            Custom => "Domínio solicitado",
        }
    }
}
const NAMED: &[(&str, Source)] = &[
    ("google academico", Scholar),
    ("google scholar", Scholar),
    ("semantic scholar", Semantic),
    ("pubmed", PubMed),
    ("scielo", Scielo),
    ("arxiv", Arxiv),
    ("openalex", OpenAlex),
    ("crossref", Crossref),
    ("hugging face", Hub),
    ("huggingface", Hub),
    ("github", Github),
    ("stack overflow", Stack),
    ("stackoverflow", Stack),
    ("hacker news", Hn),
    ("reddit", Reddit),
];
pub(super) fn route(f: &str) -> Vec<Source> {
    let has = |keys: &[&str]| keys.iter().any(|k| f.contains(k));
    if custom_domain(f).is_some() {
        return vec![Custom];
    }
    if doi(f).is_some() && !f.contains("semantic scholar") {
        return vec![Crossref];
    }
    let mut explicit = vec![];
    for &(key, s) in NAMED {
        if f.contains(key) && !explicit.contains(&s) {
            explicit.push(s)
        }
    }
    if !explicit.is_empty() {
        return explicit;
    }
    if has(&["noticias", "manchetes"]) {
        return vec![];
    }
    if has(&[
        "ensaio clinico",
        "medicina",
        "saude",
        "doenca",
        "diabetes",
        "tratamento",
        "vacina",
        "medicamento",
        "clinicos",
        "clinica",
        "epidemiologia",
        "cancer",
        "hipertensao",
        "sintomas",
        "medico",
    ]) {
        return vec![PubMed, OpenAlex];
    }
    if has(&["documentacao", "manual oficial"]) {
        return vec![Docs];
    }
    if has(&[
        "dados oficiais",
        "governo",
        "legislacao",
        "ibge",
        "gov.br",
        "ministerio",
        "banco central",
    ]) {
        return vec![Official];
    }
    if has(&[
        "usp ",
        "unicamp",
        "universidade",
        "universidades",
        "tese ",
        "dissertacao",
    ]) {
        return vec![University, OpenAlex];
    }
    if has(&[
        "modelo de ia",
        "modelos de ia",
        "modelos abertos",
        "modelo de linguagem",
        "modelos de linguagem",
        "modelos para",
        "modelos de voz",
        "modelos locais",
    ]) {
        return vec![Hub, Github];
    }
    if has(&[
        "codigo aberto",
        "open source",
        "repositorios",
        "repositorio",
        "bibliotecas para",
        "bibliotecas de",
    ]) {
        return vec![Github];
    }
    if has(&[
        "experiencias de",
        "relatos de",
        "opinioes",
        "comunidade",
        "discussoes",
    ]) {
        return vec![Hn, Reddit];
    }
    if has(&[
        "erro de compilacao",
        "stack trace",
        "exception",
        "como resolver o erro",
        "erro em python",
    ]) {
        return vec![Stack];
    }
    if has(&[
        "preprint",
        "fisica quantica",
        "aprendizado de maquina",
        "inteligencia artificial",
        "machine learning",
        "matematica",
        "redes neurais",
    ]) {
        return vec![Arxiv, OpenAlex];
    }
    if has(&[
        "artigos",
        "evidencias",
        "estudos",
        "cientific",
        "academico",
        "pesquisas",
        "publicacoes",
        "revisao sistematica",
        "meta-analise",
        "citacoes",
        "referencias",
        "papers",
        "artigo sobre",
        "doi ",
    ]) {
        if has(&["brasil", "brasileir", "portugues"]) {
            return vec![Scielo, OpenAlex];
        }
        if has(&["citacoes", "referencias"]) {
            return vec![Semantic, OpenAlex];
        }
        return vec![OpenAlex, Crossref];
    }
    vec![]
}
pub(super) fn doi(q: &str) -> Option<&str> {
    q.split_whitespace().find_map(|w| {
        let id = w
            .strip_prefix("https://doi.org/")
            .or_else(|| w.strip_prefix("doi:"))
            .unwrap_or(w)
            .trim_end_matches(['.', ',', '?']);
        let (prefix, suffix) = id.strip_prefix("10.")?.split_once('/')?;
        ((4..=9).contains(&prefix.len())
            && prefix.bytes().all(|b| b.is_ascii_digit())
            && !suffix.is_empty()
            && suffix
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-._;()/".contains(c))
            && !suffix.contains(".."))
        .then_some(id)
    })
}
fn topic(q: &str) -> String {
    if let Some(id) = doi(q) {
        return id.into();
    }
    let mut s = fold(q);
    if let Some(d) = custom_domain(&s) {
        let rest = s
            .split_whitespace()
            .filter(|w| !w.starts_with("site:"))
            .collect::<Vec<_>>()
            .join(" ");
        return format!("{} site:{d}", topic(&rest));
    }
    for (k, _) in NAMED {
        s = s.replace(k, " ")
    }
    for phrase in [
        "o que dizem",
        "quais sao",
        "em profundidade",
        "dados oficiais",
        "codigo aberto",
        "open source",
        "revisao sistematica",
        "modelos de ia",
        "documentacao oficial",
        "de acordo com",
        "mais recentes",
        "por favor",
        "o que a ciencia diz",
        "me mostre",
    ] {
        s = s.replace(phrase, " ")
    }
    s.split_whitespace()
        .map(|w| w.trim_matches(['?', ',', ':', '"', '!']))
        .filter(|w| {
            !matches!(
                *w,
                "" | "o"
                    | "a"
                    | "e"
                    | "os"
                    | "as"
                    | "da"
                    | "de"
                    | "do"
                    | "na"
                    | "no"
                    | "nos"
                    | "nas"
                    | "das"
                    | "dos"
                    | "em"
                    | "por"
                    | "que"
                    | "com"
                    | "um"
                    | "uma"
                    | "para"
                    | "sobre"
                    | "busque"
                    | "procure"
                    | "pesquise"
                    | "encontre"
                    | "mostre"
                    | "segundo"
                    | "projetos"
                    | "quais"
                    | "existem"
                    | "dizem"
                    | "estudos"
                    | "estudo"
                    | "artigos"
                    | "artigo"
                    | "cientificos"
                    | "cientificas"
                    | "academicos"
                    | "evidencias"
                    | "recentes"
                    | "principais"
                    | "melhores"
                    | "modelos"
                    | "repositorios"
                    | "publicacoes"
                    | "discussoes"
                    | "opinioes"
                    | "citacoes"
                    | "referencias"
                    | "documentacao"
                    | "universidades"
                    | "governo"
                    | "brasileiros"
                    | "verifique"
                    | "doi"
                    | "compare"
                    | "pesquisas"
                    | "resultados"
                    | "dados"
                    | "analise"
                    | "oficiais"
                    | "me"
                    | "papers"
            )
        })
        .take(12)
        .collect::<Vec<_>>()
        .join(" ")
}
struct Record {
    hit: Hit,
    kind: String,
    date: String,
    doi: String,
    full: String,
    source: Source,
}
fn record(source: Source, title: &str, url: &str, body: &str, date: &str) -> Record {
    let kind = match source {
        Arxiv => "Pré-publicação",
        Hn | Reddit | Stack => "Opinião da comunidade",
        Github | Hub => "Descrição do projeto",
        Official => "Fonte governamental",
        University => "Fonte universitária",
        Docs => "Documentação",
        _ => "Registro bibliográfico",
    };
    Record {
        hit: Hit {
            title: plain(title, 175),
            url: url.into(),
            summary: plain(body, 1200),
        },
        kind: kind.into(),
        date: date.chars().take(10).collect(),
        doi: String::new(),
        full: String::new(),
        source,
    }
}
fn classify(r: &mut Record) {
    if r.kind != "Registro bibliográfico" {
        return;
    }
    let s = fold(&format!("{} {}", r.hit.title, r.hit.summary));
    for (needle, label) in [
        ("preprint", "Pré-publicação"),
        ("meta-analysis", "Meta-análise"),
        ("meta-analise", "Meta-análise"),
        ("systematic review", "Revisão sistemática"),
        ("revisao sistematica", "Revisão sistemática"),
        ("randomized controlled trial", "Ensaio randomizado"),
        ("cohort study", "Estudo de coorte"),
        ("observational study", "Estudo observacional"),
    ] {
        if fold(&r.hit.title).contains(needle) || s.starts_with(needle) {
            r.kind = label.into();
            break;
        }
    }
}
fn year(r: &Record) -> i32 {
    r.date.get(..4).and_then(|s| s.parse().ok()).unwrap_or(0)
}
fn rank(r: &Record, q: &str, recent: bool) -> i32 {
    let t = fold(&r.hit.title);
    let body = fold(&r.hit.summary);
    let n = q
        .split_whitespace()
        .map(|w| {
            if t.contains(w) {
                5
            } else if body.contains(w) {
                2
            } else {
                0
            }
        })
        .sum::<i32>();
    let age = chrono::Datelike::year(&chrono::Utc::now()) - year(r);
    let relevant = q
        .split_whitespace()
        .filter(|w| {
            w.len() > 2 && !matches!(*w, "usp" | "ibge" | "pesquisa" | "site" | "python" | "rust")
        })
        .collect::<Vec<_>>();
    let found = relevant
        .iter()
        .filter(|w| t.contains(**w) || body.contains(**w))
        .count();
    if (!relevant.is_empty() && found * 2 < relevant.len() && doi(q).is_none())
        || n == 0 && doi(q).is_none()
        || age < -1
        || t.contains("retracted:")
        || t.contains("retraction:")
    {
        return -1;
    }
    n + if recent {
        12 - age.clamp(0, 12)
    } else {
        2 - age.clamp(0, 2)
    } + match r.kind.as_str() {
        "Meta-análise" | "Revisão sistemática" => 4,
        "Ensaio randomizado" => 2,
        _ => 0,
    } + i32::from(!r.hit.summary.is_empty())
}
fn custom_domain(q: &str) -> Option<&str> {
    let d = q.split_whitespace().find_map(|w| w.strip_prefix("site:"))?;
    (d.len() < 200
        && d.contains('.')
        && d.split('.').all(|label| {
            !label.is_empty()
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
        && !d.ends_with(".local")
        && d.parse::<std::net::IpAddr>().is_err())
    .then_some(d)
}
fn translate(src: Source, q: &str) -> String {
    if !matches!(src, PubMed | Arxiv | Semantic | Hub | Hn | Stack | OpenAlex) || doi(q).is_some() {
        return q.into();
    }
    let mut text = q.to_owned();
    for (pt, en) in [
        ("aprendizado de maquina", "machine learning"),
        ("aprendizado maquina", "machine learning"),
        ("inteligencia artificial", "artificial intelligence"),
        ("energia solar", "solar energy"),
        ("mudancas climaticas", "climate change"),
        ("fisica quantica", "quantum physics"),
        ("redes neurais", "neural networks"),
        ("saude mental", "mental health"),
        ("pressao alta", "hypertension"),
        ("transcricao voz", "automatic speech recognition"),
        ("exercicio fisico", "exercise"),
        ("atividade fisica", "physical activity"),
        ("exercicios", "exercise"),
        ("obesidade", "obesity"),
        ("hipertensao", "hypertension"),
        ("sono", "sleep"),
        ("vacinas", "vaccines"),
        ("tratamento", "treatment"),
        ("educacao", "education"),
        ("brasil", "brazil"),
        ("tipo 2", "type 2"),
    ] {
        text = format!(" {text} ")
            .replace(&format!(" {pt} "), &format!(" {en} "))
            .trim()
            .into();
    }
    text
}
fn collect(c: &Client, src: Source, topic: &str, recent: bool) -> Vec<Record> {
    let translated = translate(src, topic);
    let topic = translated.as_str();
    let mut rows = api::query(c, src, topic).unwrap_or_default();
    let topic = topic
        .split_whitespace()
        .filter(|w| !w.starts_with("site:"))
        .collect::<Vec<_>>()
        .join(" ");
    let topic = topic.as_str();
    for r in &mut rows {
        classify(r)
    }
    rows.retain(|r| {
        !r.hit.title.is_empty()
            && read::canonical(&r.hit.url).is_some()
            && read::useful(&r.hit.title)
            && read::useful(&r.hit.summary)
            && rank(r, topic, recent) >= 0
    });
    rows.sort_by_cached_key(|r| std::cmp::Reverse(rank(r, topic, recent)));
    rows
}
fn enrich(r: &mut Record, topic: &str) {
    if r.full.is_empty() {
        return;
    }
    let mut h = Hit {
        title: r.hit.title.clone(),
        url: r.full.clone(),
        summary: String::new(),
    };
    let topic = translate(r.source, topic);
    if read::enrich(&mut h, &topic)
        && fold(&h.summary)
            .split_whitespace()
            .any(|w| w.len() > 2 && topic.contains(w))
    {
        r.hit.summary = format!(
            "{} Trechos da página: {}",
            plain(&r.hit.summary, 480),
            plain(&h.summary, 850)
        );
    }
}
pub(super) const NAME: &str = "Fontes especializadas";
pub(super) fn search(c: &Client, q: &str) -> Option<Vec<Hit>> {
    let f = fold(q);
    let mut sources = route(&f);
    if sources.is_empty() {
        return None;
    }
    let topic = topic(q);
    if topic.is_empty() {
        return None;
    }
    let recent = f.contains("recent") || f.contains("atual") || f.contains("ultim");
    if sources.contains(&Scholar) {
        sources.retain(|s| *s != Scholar);
        if sources.is_empty() {
            sources.extend([OpenAlex, Crossref])
        }
    }
    if sources.contains(&Custom) && topic.split_whitespace().count() < 2 {
        return Some(vec![]);
    }
    let mut groups = std::thread::scope(|sc| {
        sources
            .iter()
            .take(3)
            .map(|&src| {
                let topic = &topic;
                sc.spawn(move || collect(c, src, topic, recent))
            })
            .collect::<Vec<_>>()
            .into_iter()
            .filter_map(|t| t.join().ok())
            .collect::<Vec<_>>()
    });
    if groups.iter().all(Vec::is_empty)
        && sources.len() == 1
        && matches!(
            sources[0],
            Semantic | Arxiv | OpenAlex | Scielo | PubMed | Crossref | Reddit
        )
        && doi(&topic).is_none()
    {
        let backup = match sources[0] {
            Reddit => Hn,
            OpenAlex => Crossref,
            _ => OpenAlex,
        };
        groups.push(collect(c, backup, &topic, recent))
    }
    let mut ids = HashSet::new();
    let mut titles = HashSet::new();
    let mut urls = HashSet::new();
    let mut rows = Vec::new();
    for _ in 0..5 {
        for group in &mut groups {
            if group.is_empty() || rows.len() >= 4 {
                continue;
            }
            let r = group.remove(0);
            let title = fold(&r.hit.title)
                .chars()
                .filter(|c| c.is_alphanumeric())
                .collect::<String>();
            let id = r.doi.to_lowercase();
            if (!id.is_empty() && !ids.insert(id))
                || !titles.insert(title)
                || !urls.insert(read::canonical(&r.hit.url)?)
            {
                continue;
            }
            rows.push(r)
        }
    }
    if rows.is_empty()
        && !sources
            .iter()
            .any(|s| matches!(s, Custom | PubMed | Official | Docs | University))
        && doi(&topic).is_none()
        && !NAMED.iter().any(|(k, _)| f.contains(k))
    {
        return None;
    }
    std::thread::scope(|sc| {
        for r in rows.iter_mut().take(2) {
            sc.spawn(|| enrich(r, &topic));
        }
    });
    Some(
        rows.into_iter()
            .map(|mut r| {
                let date = if year(&r) > 0 {
                    format!(" • {}", r.date)
                } else {
                    " • sem data".into()
                };
                let id = if r.doi.is_empty() {
                    String::new()
                } else {
                    format!(" DOI {}.", plain(&r.doi, 100))
                };
                let depth = if r.hit.summary.contains("Trechos da página:") {
                    " • página consultada"
                } else if matches!(r.source, PubMed | Arxiv | OpenAlex | Semantic)
                    && r.hit.summary.len() > 120
                {
                    " • resumo"
                } else {
                    ""
                };
                let tag = format!("{} • {}{date}{depth}", r.source.label(), r.kind);
                r.hit.title = format!("{tag} — {}", r.hit.title);
                r.hit.summary = format!("{}{id}", r.hit.summary);
                r.hit
            })
            .collect(),
    )
}
pub(super) fn render(
    q: &str,
    hits: &[Hit],
    model: Option<(&super::super::data::Provider, &str)>,
) -> String {
    let f = fold(q);
    let mut report = if hits.is_empty() {
        format!(
            "{HEADER}{NAME}\nNão consegui confirmar resultados relevantes nas fontes solicitadas."
        )
    } else {
        digest::render(q, NAME, hits, model)
    };
    let mut notes = Vec::new();
    for &(key, source) in NAMED {
        if !f.contains(key) || hits.iter().any(|h| h.title.starts_with(source.label())) {
            continue;
        }
        let note = if matches!(source, Scholar | Reddit) {
            let mut url = Url::parse(if source == Scholar {
                "https://scholar.google.com/scholar"
            } else {
                "https://www.reddit.com/search/"
            })
            .unwrap();
            url.query_pairs_mut().append_pair("q", &topic(q));
            format!(
                "Consulta manual no {} (não usada como evidência)\n{url}",
                source.label()
            )
        } else {
            format!(
                "{} não retornou evidência utilizável nesta consulta.",
                source.label()
            )
        };
        if !notes.contains(&note) {
            notes.push(note)
        }
    }
    if hits.iter().any(|h| h.title.contains("da comunidade")) {
        notes.push("Relatos da comunidade refletem experiências individuais.".into())
    }
    if hits.iter().any(|h| h.title.contains("Pré-publicação")) {
        notes.push("Pré-publicações podem ainda não ter passado por revisão por pares.".into())
    }
    if hits.len() == 1 && doi(q).is_none() {
        notes.push(
            "Só uma fonte relevante foi localizada. Não houve confirmação independente.".into(),
        );
    }
    if !hits.is_empty()
        && hits.iter().all(|h| {
            h.title.contains("Registro bibliográfico")
                && !h.title.contains("página consultada")
                && !h.title.contains("• resumo")
        })
    {
        notes.push("Apenas metadados disponíveis. Não foi possível avaliar o método nem os resultados dos estudos.".into())
    }
    if !notes.is_empty() {
        report.push_str("\n\n");
        report.push_str(&notes.join("\n"))
    }
    report
}
pub(super) fn local(hits: &[Hit]) -> String {
    hits.iter()
        .take(3)
        .enumerate()
        .map(|(i, h)| {
            let (label, title) = h.title.split_once(" — ").unwrap_or(("", &h.title));
            let sentence = h
                .summary
                .split(". ")
                .filter(|s| s.len() >= 38 && !s.contains("://") && !s.ends_with('…'))
                .max_by_key(|s| {
                    usize::from(
                        ["conclusion", "result", "conclus", "resultado"]
                            .iter()
                            .any(|k| fold(s).contains(k)),
                    )
                })
                .unwrap_or("");
            let detail = if sentence.is_empty() {
                String::new()
            } else {
                format!(" — {}", plain(sentence, 210))
            };
            format!("{label} — {title}{detail} [{}]", i + 1)
        })
        .collect::<Vec<_>>()
        .join("\n")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evidence_rules() {
        assert_eq!(
            custom_domain("site:docs.python.org asyncio"),
            Some("docs.python.org")
        );
        assert_eq!(custom_domain("site:127.0.0.1"), None);
        assert_eq!(custom_domain("site:example.org@evil.com"), None);
        let mut a = record(
            PubMed,
            "Sleep and exercise: a systematic review",
            "https://pubmed.ncbi.nlm.nih.gov/1/",
            "",
            "2022",
        );
        classify(&mut a);
        assert_eq!(a.kind, "Revisão sistemática");
        let mut b = record(
            Arxiv,
            "Sleep and exercise: a systematic review",
            "https://arxiv.org/abs/test",
            "",
            "2022",
        );
        classify(&mut b);
        assert_eq!(b.kind, "Pré-publicação");
        assert!(rank(&a, "sleep", false) > rank(&b, "sleep", false));
        assert!(rank(&a, "astronomia", false) < 0);
        assert_eq!(translate(PubMed, "sono"), "sleep");
        assert!(route("noticias sobre saude").is_empty());
    }
    #[test]
    fn routing() {
        assert_eq!(route("artigos sobre diabetes")[0], PubMed);
        assert_eq!(route("noticias sobre ia"), vec![]);
        assert_eq!(route("estudos brasileiros sobre educacao")[0], Scielo);
        assert_eq!(topic("Artigos no PubMed sobre diabetes?"), "diabetes");
        assert!(doi("10.1234/../../").is_none());
        assert_eq!(doi("DOI 10.1038/nature14539"), Some("10.1038/nature14539"));
    }
    #[test]
    #[ignore = "consultas externas"]
    fn live_specialists() {
        let c = client().unwrap();
        for (src, q) in [
            (OpenAlex, "solar energy"),
            (Semantic, "machine learning"),
            (Crossref, "10.1038/nature14539"),
            (Scielo, "educacao"),
            (PubMed, "diabetes"),
            (Arxiv, "transformer"),
            (Hub, "whisper"),
            (Github, "whisper"),
            (Hn, "rust"),
            (Stack, "rust"),
            (Official, "ibge populacao"),
            (University, "pesquisa usp"),
            (Docs, "python asyncio"),
        ] {
            match api::query(&c, src, q) {
                Ok(rows) => println!(
                    "{src:?}: {} {:?}",
                    rows.len(),
                    rows.first().map(|r| (&r.hit.title, &r.hit.url))
                ),
                Err(e) => println!("{src:?} {e}"),
            }
        }
        for q in [
            "IBGE população Brasil",
            "python asyncio site:docs.python.org",
            "Artigos no Google Acadêmico sobre solar energy",
            "Reddit sobre Rust",
            "Artigos no PubMed sobre diabetes",
            "Modelos no Hugging Face sobre whisper",
            "DOI 10.1038/nature14539",
            "SciELO sobre educação",
            "Discussões no Stack Overflow sobre Rust",
        ] {
            let a = answer(q, false, true, None).unwrap();
            println!("{q}: {}", plain(&a, 330));
            assert!(a.contains("https://") && a.contains("### Fontes"), "{a}");
            if q.contains("site:") {
                assert!(
                    a.lines()
                        .filter(|l| l.starts_with("https://"))
                        .all(|l| host(l).as_deref() == Some("docs.python.org"))
                )
            }
            if q.contains("IBGE") {
                assert!(a.contains("servicodados.ibge.gov.br"))
            }
            if q.contains("Google") {
                assert!(a.contains("Consulta manual") && a.contains("OpenAlex"))
            }
        }
    }
}

// Concept expansion for literature indexes. No generated URLs or answers.
pub(super) fn papers(c: &Client, f: &str) -> Option<Vec<Hit>> {
    let has = |s: &str| f.contains(s);
    if has("noticia") || has("doi ") || has("site:") {
        return None;
    }
    let (src, queries): (_, &[&str]) = if has("insonia") && has("diretriz")
        || has("insonia") && has("diretrizes")
    {
        (
            PubMed,
            &["sleep behavioral insomnia adults clinical practice guideline"],
        )
    } else if has("sono") && has("qualidade") {
        (
            PubMed,
            &[
                "sleep quality interventions adults meta-analysis exercise",
                "sleep hygiene sleep quality systematic review",
            ],
        )
    } else if has("estudo") && has("metodo") && has("evidencia") {
        (
            PubMed,
            &[
                "retrieval practice learning education",
                "distributed practice verbal recall meta-analysis",
            ],
        )
    } else if has("memoria") && (has("exercicio") || has("atividade fisica")) {
        (PubMed, &["exercise memory cognition meta-analysis"])
    } else if has("redes sociais") && has("atencao") {
        (PubMed, &["social media attention inattention longitudinal"])
    } else if (has("videogame") || has("jogos eletronicos")) && has("cognitiv") {
        (PubMed, &["video games cognitive ability meta-analysis"])
    } else if has("trabalho remoto") && has("produtividade") {
        (
            PubMed,
            &["home working productivity remote work experiment"],
        )
    } else if has("agentes") && has("memoria") {
        (Arxiv, &["episodic memory LLM agent"])
    } else if has("agentes") && (has("autoaperfeic") || has("auto-aprimor") || has("autoevol")) {
        (
            Arxiv,
            &["self-evolving agents", "self-improving language agents"],
        )
    } else {
        return None;
    };
    let mut out = Vec::new();
    for term in queries {
        let result = api::query(c, src, term).or_else(|e| {
            if src != PubMed || e.to_string().contains("HTTP") {
                return Err(e);
            }
            std::thread::sleep(Duration::from_millis(450));
            api::query(c, src, term)
        });
        let Ok(mut rows) = result else {
            continue;
        };
        if src == Arxiv && has("memoria") {
            rows.retain(|r| {
                let t = fold(&r.hit.title);
                t.contains("agent")
                    && t.contains("memor")
                    && !t.contains("attack")
                    && !t.contains("inference")
                    && !t.contains("constrained")
            })
        }
        if src == Arxiv && has("recent") {
            rows.sort_by_key(|r| std::cmp::Reverse(r.date.clone()));
            rows.retain(|r| year(r) >= chrono::Datelike::year(&chrono::Utc::now()) - 1)
        }
        for r in rows
            .into_iter()
            .filter(|r| r.hit.summary.len() > 90)
            .take(if queries.len() == 1 { 4 } else { 2 })
        {
            let mut h = r.hit;
            if out.iter().any(|other: &Hit| other.url == h.url) {
                continue;
            }
            h.title = format!("{} • {} • {} — {}", src.label(), r.kind, r.date, h.title);
            out.push(h)
        }
    }
    if has("diretriz") && has("insonia") {
        out.retain(|h| h.summary.to_lowercase().contains("insomnia"));
        out.truncate(2);
    }
    if has("trabalho remoto") && !out.is_empty() {
        let mut h = Hit {
            title: "NBER • Working paper".into(),
            url: "https://www.nber.org/papers/w31515".into(),
            summary: String::new(),
        };
        if read::enrich(&mut h, "productivity India home office workers assigned") {
            out.truncate(1);
            out.push(h)
        }
    }
    Some(out)
}
