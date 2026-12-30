//! Native multi-source research. Acquisition and citation checks are shared with ordinary search.
use super::{super::commands::fold, *};
use std::{collections::VecDeque, sync::Mutex, thread, time::Instant};

pub(in crate::app) fn complex(q: &str) -> bool {
    let f = fold(q);
    if ["noticias", "manchetes", "site:", "doi ", "github.com/"]
        .iter()
        .any(|s| f.contains(s))
    {
        return false;
    }
    let any = |keys: &[&str]| keys.iter().any(|s| f.contains(s));
    any(&[
        "a fundo",
        "aprofundad",
        "em profundidade",
        "cruze as fontes",
        "fontes diferentes",
        "vantagens e desvantagens",
        "pros e contras",
        "causas e consequencias",
        "evidencias conflitantes",
        "revisao sistematica",
        "beneficios e riscos",
    ]) || (f.split_whitespace().count() >= 7
        && any(&[
            "analise ",
            "investigue ",
            "compare ",
            "impactos ",
            "relatorio ",
            "quais fatores",
            "por que ",
            "quais os efeitos",
        ])
        && any(&[
            " e ",
            " entre ",
            " versus ",
            " vs ",
            "impactos",
            "evidencias",
            "detalh",
            "consequencias",
            "longo prazo",
        ]))
}

type Key = (String, bool, String, String);
static CACHE: Mutex<VecDeque<(Key, Instant, String)>> = Mutex::new(VecDeque::new());
pub(super) fn cached(
    q: &str,
    wiki: bool,
    model: Option<(&super::super::data::Provider, &str)>,
    work: impl FnOnce() -> Result<String>,
) -> Result<String> {
    let (url, id) = model.map_or(("", ""), |(p, m)| (p.url.as_str(), m));
    let key = (
        q.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase(),
        wiki,
        url.into(),
        id.into(),
    );
    if let Ok(mut cache) = CACHE.lock() {
        cache.retain(|(_, at, _)| at.elapsed() < Duration::from_secs(600));
        if let Some((_, _, text)) = cache.iter().find(|(k, _, _)| *k == key) {
            return Ok(text.clone());
        }
    }
    let result = work()?;
    if result.contains("[1]")
        && result.matches("\nhttps://").count() >= 2
        && result.len() < 16000
        && let Ok(mut cache) = CACHE.lock()
    {
        if cache.len() >= 16 {
            cache.pop_front();
        }
        cache.push_back((key, Instant::now(), result.clone()));
    }
    Ok(result)
}

fn subject(q: &str) -> String {
    let mut s = fold(q.trim_matches(['?', '!', '.', ' ']));
    for prefix in [
        "faca uma ",
        "pesquisa ",
        "analise ",
        "investigue ",
        "a fundo ",
        "aprofundada ",
        "aprofundado ",
        "em profundidade ",
        "quais sao ",
        "quais as ",
        "quais os ",
        "as ",
        "os ",
        "sobre ",
        "vantagens e desvantagens ",
        "beneficios e riscos ",
        "pros e contras ",
        "causas e consequencias ",
        "custos e riscos ",
        "impactos ",
        "efeitos ",
        "fatores ",
        "revisao sistematica ",
        "da ",
        "do ",
        "de ",
    ] {
        if let Some(t) = s.strip_prefix(prefix) {
            s = t.to_owned()
        }
    }
    if s.is_empty() { q.to_owned() } else { s }
}
fn overlap(a: &str, b: &str) -> bool {
    let words = |s: &str| {
        fold(s)
            .split_whitespace()
            .filter(|w| w.len() > 3)
            .map(str::to_owned)
            .collect::<std::collections::HashSet<_>>()
    };
    let (x, y) = (words(a), words(b));
    x == y || x.intersection(&y).count() * 5 >= x.union(&y).count() * 4
}
fn gap(hits: &[Hit], topic: &str, question: &str) -> Option<String> {
    let body = fold(
        &hits
            .iter()
            .map(|h| h.summary.as_str())
            .collect::<Vec<_>>()
            .join(" "),
    );
    let q = fold(question);
    for (intent, words) in [
        (
            "vantagens",
            &["vantagem", "vantagens", "benefic", "economia"][..],
        ),
        ("custos", &["custo", "preco", "investimento"][..]),
        ("riscos", &["risco", "desvantag", "limitac", "desafio"][..]),
        ("causas", &["causa", "origem", "fatores"][..]),
        ("consequencias", &["consequenc", "impacto", "efeito"][..]),
    ] {
        let asked = q.split_whitespace().any(|w| w == intent)
            || intent == "vantagens" && (q.contains("beneficios") || q.contains("pros e contras"))
            || intent == "riscos" && (q.contains("desvantagens") || q.contains("contras"));
        if asked
            && !body
                .split_whitespace()
                .any(|term| words.iter().any(|w| term.starts_with(w)))
        {
            return Some(format!("{topic} {intent}"));
        }
    }
    if let Some((a, b)) = plan::comparison(question) {
        for item in [a, b] {
            if !body.contains(&fold(item)) {
                return Some(format!("{item} dados"));
            }
        }
    }
    let domains = hits
        .iter()
        .filter_map(|h| host(&h.url))
        .collect::<std::collections::HashSet<_>>();
    (domains.len() < 2).then(|| format!("{topic} dados oficiais"))
}
fn add(ledger: &mut plan::Ledger, h: Hit) {
    if h.summary.len() < 45
        || ledger
            .hits
            .iter()
            .any(|old| fold(&old.title) == fold(&h.title) || overlap(&old.summary, &h.summary))
    {
        return;
    }
    ledger.add(h)
}
fn pages(
    c: &Client,
    query: &str,
    n: usize,
    seen: &mut std::collections::HashSet<String>,
) -> Vec<Hit> {
    let mut rows = web(c, query).unwrap_or_default();
    rows.retain(|h| read::canonical(&h.url).is_some_and(|url| seen.insert(url)));
    rows.truncate(n);
    thread::scope(|s| {
        let tasks = rows
            .into_iter()
            .map(|mut h| {
                s.spawn(move || {
                    let mut page = Hit {
                        title: h.title.clone(),
                        url: h.url.clone(),
                        summary: String::new(),
                    };
                    if read::enrich(&mut page, query) {
                        h = page
                    }
                    h
                })
            })
            .collect::<Vec<_>>();
        tasks.into_iter().filter_map(|t| t.join().ok()).collect()
    })
}
pub(super) fn run(c: &Client, q: &str, wiki: bool) -> Vec<Hit> {
    let topic = subject(q);
    if let Some(mut hits) = special::search(c, &topic) {
        hits.truncate(4);
        for h in &mut hits {
            h.summary = plain(&h.summary, 500);
        }
        return hits;
    }
    let comparison = plan::comparison(q);
    let (a, b) = comparison.unwrap_or((&topic, &topic));
    let mut visited = std::collections::HashSet::new();
    let mut ledger = plan::Ledger::default();
    let (first, second) = thread::scope(|s| {
        let other = s.spawn(|| {
            if comparison.is_some() {
                pages(c, b, 2, &mut Default::default())
            } else if !wiki {
                vec![]
            } else {
                wikipedia(c, b)
                    .unwrap_or_default()
                    .into_iter()
                    .take(1)
                    .collect()
            }
        });
        let rows = pages(c, a, if comparison.is_some() { 2 } else { 3 }, &mut visited);
        (rows, other.join().unwrap_or_default())
    });
    let keys: Vec<_> = topic
        .split_whitespace()
        .filter(|w| w.len() > 3)
        .take(2)
        .collect();
    let relevant = |h: &Hit| {
        let t = fold(&format!("{} {}", h.title, h.summary));
        comparison.is_some() || keys.iter().all(|w| t.contains(w))
    };
    for h in second.into_iter().chain(first).filter(relevant) {
        visited.insert(h.url.clone());
        add(&mut ledger, h)
    }
    if let Some(next) = gap(&ledger.hits, &topic, q) {
        let before = ledger.hits.len();
        for h in pages(c, &next, 2, &mut visited)
            .into_iter()
            .filter(relevant)
        {
            add(&mut ledger, h)
        }
        if before >= 4 && ledger.hits.len() > before {
            ledger.hits.swap(3, before);
        }
    }
    ledger.hits.truncate(4);
    for h in &mut ledger.hits {
        h.title = plain(&h.title, 110);
        h.summary = plain(&h.summary, 550)
    }
    ledger.hits
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routing() {
        for q in [
            "qual o clima hoje",
            "quanto é 2 + 2",
            "Compare iPhone 15 e iPhone 16",
            "qual a capital do Camboja",
            "pesquise a definição de entropia",
            "analise esse texto",
        ] {
            assert!(!complex(q), "{q}")
        }
        for q in [
            "Analise a fundo energia solar no Brasil",
            "Quais as vantagens e desvantagens da energia eólica?",
            "Investigue os custos e riscos da energia nuclear",
        ] {
            assert!(complex(q), "{q}")
        }
        assert_eq!(
            subject("Quais as vantagens e desvantagens da energia eólica?"),
            "energia eolica"
        );
    }
    #[test]
    fn filtering() {
        let mut l = plan::Ledger::default();
        for (url, body) in [
            (
                "https://a.org/x",
                "A energia solar oferece benefícios e economia para quem consome.",
            ),
            (
                "https://b.org/x",
                "A energia solar oferece benefícios e economia para quem consome.",
            ),
            (
                "https://a.org/x#parte",
                "Outra frase longa suficiente mas que usa o mesmo endereço.",
            ),
        ] {
            add(
                &mut l,
                Hit {
                    title: url.into(),
                    summary: body.into(),
                    url: url.into(),
                },
            )
        }
        assert_eq!(l.hits.len(), 1);
        assert_eq!(
            gap(&l.hits, "energia solar", "benefícios e riscos").unwrap(),
            "energia solar riscos"
        );
    }
    #[test]
    fn memo() {
        let q = "Teste do cache com escopo";
        let value = "resposta [1]\nhttps://a.org\nhttps://b.org";
        cached(q, true, None, || Ok(value.into())).unwrap();
        assert_eq!(
            cached(q, true, None, || panic!("consulta repetida")).unwrap(),
            value
        );
        assert!(cached(q, false, None, || anyhow::bail!("sem permissão")).is_err());
    }
    #[test]
    #[ignore = "rede pública"]
    fn live_native() {
        let q = "Analise a fundo energia solar no Brasil";
        let a = answer(q, false, true, None).unwrap();
        println!("{a}");
        assert!(a.matches("\nhttps://").count() >= 2 && a.contains("[1]"));
        let start = Instant::now();
        assert_eq!(a, answer(q, false, true, None).unwrap());
        assert!(start.elapsed() < Duration::from_millis(100));
        println!("Cache {:?}", start.elapsed());
    }
}
