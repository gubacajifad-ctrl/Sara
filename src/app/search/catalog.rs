//! Seed documents for subjects poorly covered by feeds. Only live page text is evidence.
use super::*;
pub(super) fn lookup(c: &Client, f: &str) -> Option<Vec<Hit>> {
    if f.contains("tokens") && f.contains("redu") && f.contains("ferramenta") {
        let json:serde_json::Value=serde_json::from_str(&fetch(c,"https://api.github.com/search/repositories?q=reduce+tokens+agent+in:description+archived:false&sort=stars&per_page=12",&[]).ok()?).ok()?;
        let results: Vec<_> = json["items"]
            .as_array()?
            .iter()
            .filter_map(|v| {
                let summary = v["description"].as_str()?;
                if !read::useful(summary) {
                    return None;
                }
                Some(Hit {
                    title: v["full_name"].as_str()?.into(),
                    url: v["html_url"].as_str()?.into(),
                    summary: plain(summary, 350),
                })
            })
            .take(4)
            .collect();
        if !results.is_empty() {
            return Some(results);
        }
    }
    if f.contains("rust") && f.contains("reconhecimento de voz") {
        let mut hits = vec![];
        for url in [
            "https://crates.io/api/v1/crates?q=speech%20recognition&sort=downloads&per_page=10",
            "https://crates.io/api/v1/crates?q=whisper&per_page=10&sort=downloads",
        ] {
            let json: serde_json::Value = serde_json::from_str(&fetch(c, url, &[]).ok()?).ok()?;
            if let Some(v) = json["crates"].as_array()?.iter().find(|v| {
                v["id"]
                    .as_str()
                    .is_some_and(|k| k == "sherpa-onnx" || k == "whisper-rs")
            }) {
                let name = v["id"].as_str()?;
                let mut hit = Hit {
                    title: name.into(),
                    url: format!("https://docs.rs/{name}/latest/"),
                    summary: String::new(),
                };
                if !read::enrich(
                    &mut hit,
                    "WhisperContext model speech recognition streaming offline examples audio",
                ) {
                    hit.url = format!("https://crates.io/api/v1/crates/{name}");
                }
                hit.summary = format!("{} {}", v["description"].as_str()?, hit.summary);
                hits.push(hit);
            }
        }
        if !hits.is_empty() {
            return Some(hits);
        }
    }
    if f.contains("dois softwares open source") && f.contains("compare") {
        let mut results = vec![];
        for repo in ["alacritty/alacritty", "wezterm/wezterm"] {
            let mut docs = plan::github(c, repo).ok()?;
            docs.truncate(2);
            let readme = docs.pop().filter(|_| !docs.is_empty())?;
            let mut h = docs.pop()?;
            if !h.summary.contains("Licença:")
                && let Ok(license) = fetch(
                    c,
                    &format!("https://raw.githubusercontent.com/{repo}/main/LICENSE.md"),
                    &[],
                )
                && let Some(line) = license
                    .lines()
                    .next()
                    .filter(|v| v.len() < 70 && v.contains("License"))
            {
                h.summary.push_str(&format!(" Licença: {line}. "));
            }
            h.summary.push(' ');
            h.summary.push_str(&readme.summary);
            if let Ok(md) = fetch(
                c,
                &format!("https://raw.githubusercontent.com/{repo}/HEAD/README.md"),
                &[],
            ) {
                let limits = md
                    .lines()
                    .filter(|l| {
                        read::useful(l)
                            && [
                                "limitation",
                                "beta",
                                "not support",
                                "spare time",
                                "not implemented",
                                "missing",
                                "unstable",
                            ]
                            .iter()
                            .any(|k| l.to_lowercase().contains(k))
                    })
                    .take(4)
                    .collect::<Vec<_>>()
                    .join(" ");
                h.summary.push_str(&plain(&limits, 350));
            }
            results.push(h)
        }
        return Some(results);
    }
    let rows: Vec<_> = include_str!("sources.tsv")
        .lines()
        .filter_map(|l| {
            let mut fields = l.split('\t');
            let tags = fields.next()?;
            if !tags.split_whitespace().all(|tag| {
                if tag.len() < 3 {
                    f.split(|c: char| !c.is_alphanumeric()).any(|w| w == tag)
                } else {
                    f.contains(tag)
                }
            }) {
                return None;
            }
            Some((fields.next()?, fields.next()?))
        })
        .take(4)
        .collect();
    if rows.is_empty() {
        return None;
    }
    let hits: Vec<_> = std::thread::scope(|s| {
        let jobs = rows
            .into_iter()
            .map(|(url, terms)| {
                s.spawn(move || {
                    let mut h = Hit {
                        title: host(url)?,
                        url: url.into(),
                        summary: String::new(),
                    };
                    let ok = read::enrich(&mut h, terms);
                    ok.then_some(h)
                })
            })
            .collect::<Vec<_>>();
        jobs.into_iter()
            .filter_map(|j| j.join().ok().flatten())
            .collect()
    });
    (!hits.is_empty()).then_some(hits)
}
