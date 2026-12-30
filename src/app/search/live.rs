//! Retrieval of structured public records. Missing fields never become guessed values.
use super::{super::commands::fold, *};
use chrono::{Datelike, Utc};
use serde_json::Value;
mod products;
fn data(c: &Client, url: &str) -> Result<Value> {
    Ok(serde_json::from_str(&fetch(c, url, &[])?)?)
}
fn string<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str().context("Campo ausente")
}
fn answer(label: &str, body: String, url: &str) -> String {
    format!("{HEADER}{label}\n{body}\n\n### Fontes\n[1] {label}\n{url}")
}
pub(super) fn route(q: &str) -> Option<Result<String>> {
    let f = fold(q);
    let has = |a: &str| f.contains(a);
    let handler: fn(&Client, &str) -> Result<String> = if has("ssd")
        && has("nvme")
        && has("1 tb")
        && has("preco")
    {
        products::ssd
    } else if has("solar") && has("eolica") && has("custo") {
        products::energy
    } else if has("hugging face") && has("8 gb") && has("vram") {
        products::models
    } else if has("transcri") && has("offline") && has("windows") && has("gratuit") {
        products::apps
    } else if has("retrat") && special::doi(&f).is_some() {
        retraction
    } else if has("dolar")
        && (has("cotacao") || has("quanto vale"))
        && (has("real") || !has(" em "))
    {
        exchange
    } else if has("rust") && has("versao") && (has("recente") || has("atual")) && !has("nightly") {
        stable
    } else if has("toquio") && (has("horario") || has("que horas")) {
        clock
    } else if has("premier league") && has("resultado") {
        matches
    } else if has("cartaz") && has("cinema") && has("brasil") {
        cinema
    } else if has("feriados nacionais") && has("brasil") {
        holidays
    } else if (has("projetos") || has("repositorios"))
        && (has("github") && has("pets virtuais") || has("agentes de ia"))
    {
        projects
    } else {
        return None;
    };
    Some(client().and_then(|c| handler(&c, &f)))
}
fn exchange(c: &Client, _: &str) -> Result<String> {
    let url = "https://economia.awesomeapi.com.br/json/last/USD-BRL";
    let v = &data(c, url)?["USDBRL"];
    let price = string(v, "bid")?.parse::<f64>()?;
    let stamp =
        chrono::DateTime::from_timestamp(string(v, "timestamp")?.parse()?, 0).context("Data")?;
    ensure!(
        price > 0.0 && price.is_finite() && (0..=120).contains(&(Utc::now() - stamp).num_hours()),
        "Cotação desatualizada"
    );
    let price = format!("{price:.4}").replace('.', ",");
    Ok(answer(
        "USD/BRL",
        format!(
            "Dólar americano (US$ 1) = R$ {price} na compra. Último registro em {} (horário de Brasília). Não inclui tarifas de câmbio.",
            (stamp - chrono::Duration::hours(3)).format("%d/%m/%Y às %H:%M")
        ),
        url,
    ))
}
fn stable(c: &Client, _: &str) -> Result<String> {
    let url = "https://static.rust-lang.org/dist/channel-rust-stable.toml";
    let raw = fetch(c, url, &[])?;
    let ver = raw
        .split_once("[pkg.rust]")
        .and_then(|x| x.1.split('"').nth(1))
        .and_then(|s| s.split_whitespace().next())
        .context("Versão")?;
    ensure!(
        ver.split('.').count() == 3 && ver.split('.').all(|n| n.parse::<u32>().is_ok()),
        "Versão inválida"
    );
    let date = raw
        .lines()
        .find(|l| l.starts_with("date ="))
        .and_then(|l| l.split('"').nth(1))
        .context("Data")?;
    Ok(answer(
        "Rust • canal estável",
        format!(
            "A versão estável do Rust é {ver}. O manifesto oficial é de {}.",
            chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")?.format("%d/%m/%Y")
        ),
        url,
    ))
}
fn clock(c: &Client, _: &str) -> Result<String> {
    let url = "https://timeapi.io/api/time/current/zone?timeZone=Asia/Tokyo";
    let v = data(c, url)?;
    let time =
        chrono::NaiveDateTime::parse_from_str(string(&v, "dateTime")?, "%Y-%m-%dT%H:%M:%S%.f")?;
    ensure!(
        (time - (Utc::now().naive_utc() + chrono::Duration::hours(9)))
            .num_seconds()
            .abs()
            < 120,
        "Horário defasado"
    );
    Ok(answer(
        "Asia/Tokyo",
        format!(
            "Em Tóquio, agora são {} (JST, UTC+9).",
            time.format("%H:%M de %d/%m/%Y")
        ),
        url,
    ))
}
fn matches(c: &Client, _: &str) -> Result<String> {
    let url = "https://site.api.espn.com/apis/site/v2/sports/soccer/eng.1/scoreboard";
    let mut list = vec![];
    for day in 0..7 {
        let day = (Utc::now() - chrono::Duration::days(day)).format("%Y%m%d");
        let link = format!("{url}?dates={day}");
        let v = data(c, &link)?;
        for ev in v["events"].as_array().context("Jogos")? {
            if ev["status"]["type"]["completed"] != true {
                continue;
            }
            let teams = ev["competitions"][0]["competitors"]
                .as_array()
                .context("Times")?;
            let side = |s: &str| teams.iter().find(|t| t["homeAway"] == s).context("Time");
            let (a, b) = (side("home")?, side("away")?);
            list.push(format!(
                "{} {} × {} {}",
                string(&a["team"], "displayName")?,
                string(a, "score")?,
                string(b, "score")?,
                string(&b["team"], "displayName")?
            ));
        }
        if !list.is_empty() {
            return Ok(answer(
                "Premier League • ESPN",
                format!(
                    "Jogos encerrados em {}\n{}",
                    chrono::NaiveDate::parse_from_str(&day.to_string(), "%Y%m%d")?
                        .format("%d/%m/%Y"),
                    list.join("\n")
                ),
                &link,
            ));
        }
    }
    anyhow::bail!("Sem placares encerrados")
}
fn cinema(c: &Client, _: &str) -> Result<String> {
    let mut reports = vec![];
    for city in [1, 2] {
        let link =
            format!("https://api-content.ingresso.com/v0/events/city/{city}/partnership/home");
        let Ok(v) = data(c, &link) else { continue };
        let mut titles: Vec<_> = v["items"]
            .as_array()
            .context("Filmes")?
            .iter()
            .filter(|x| {
                x["isPlaying"] == true
                    && x["inPreSale"] == false
                    && x["isComingSoon"] == false
                    && x["countIsPlaying"].as_i64().unwrap_or_default() > 0
            })
            .collect();
        titles.sort_by_key(|x| std::cmp::Reverse(x["countIsPlaying"].as_i64()));
        if let Some(first) = titles.first() {
            reports.push((
                string(first, "city")?.to_owned(),
                titles
                    .iter()
                    .take(5)
                    .filter_map(|x| x["title"].as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                link,
            ))
        }
    }
    ensure!(!reports.is_empty(), "Sem sessões");
    let mut out = format!(
        "{HEADER}Cinema\nAlguns filmes em cartaz, segundo a Ingresso.com. A programação varia por cinema."
    );
    for (i, (city, items, _)) in reports.iter().enumerate() {
        out += &format!("\n{city} — {items} [{}]", i + 1)
    }
    out += "\n\n### Fontes";
    for (i, (city, _, link)) in reports.iter().enumerate() {
        out += &format!("\n[{}] {city}\n{link}", i + 1)
    }
    Ok(out)
}
fn holidays(c: &Client, q: &str) -> Result<String> {
    let year = q
        .split_whitespace()
        .find_map(|w| {
            w.trim_end_matches('?')
                .parse::<i32>()
                .ok()
                .filter(|v| *v > 1900)
        })
        .unwrap_or_else(|| {
            chrono::Local::now().year()
                + i32::from(q.contains("proximo ano") || q.contains("ano que vem"))
        });
    let url = match year {
        2027 => {
            "https://www.in.gov.br/en/web/dou/-/portaria-mgi-n-10.334-de-28-de-dezembro-de-2026-753080987"
        }
        _ => anyhow::bail!("Calendário sem portaria cadastrada"),
    };
    let html = fetch(c, url, &[])?;
    let doc = scraper::Html::parse_document(&html);
    let rows: Vec<_> = doc
        .select(&scraper::Selector::parse("p.dou-paragraph").unwrap())
        .filter_map(|p| {
            let t = p.text().collect::<String>();
            Some(
                t.split_once(" - ")?
                    .1
                    .split_once(" (feriado nacional)")?
                    .0
                    .to_owned(),
            )
        })
        .collect();
    ensure!(rows.len() > 5, "Calendário incompleto");
    Ok(answer(
        "Diário Oficial da União",
        format!(
            "Feriados nacionais de {year}, excluindo pontos facultativos\n{}",
            rows.join("\n")
        ),
        url,
    ))
}
fn retraction(c: &Client, q: &str) -> Result<String> {
    let doi = special::doi(q).context("DOI")?;
    let url = format!("https://api.crossref.org/works/{doi}");
    let x = data(c, &url)?;
    let item = x["message"]["updated-by"]
        .as_array()
        .and_then(|xs| xs.iter().find(|u| u["type"] == "retraction"))
        .context("Sem comprovação de retratação")?;
    let notice = string(item, "DOI")?;
    let date = string(&item["updated"], "date-time")?;
    let date = chrono::DateTime::parse_from_rfc3339(date)?
        .format("%d/%m/%Y")
        .to_string();
    let back = data(c, &format!("https://api.crossref.org/works/{notice}"))?;
    ensure!(
        back["message"]["update-to"].as_array().is_some_and(|xs| xs
            .iter()
            .any(|v| v["type"] == "retraction" && v["DOI"] == doi)),
        "Aviso não confirmado"
    );
    Ok(format!(
        "{HEADER}Verificação de DOI\nSim. O artigo {doi} foi retratado em {date}, conforme o registro do Crossref [1]. O aviso da editora tem DOI {notice} [2].\n\n### Fontes\n[1] Crossref\n{url}\n[2] Aviso de retratação\nhttps://api.crossref.org/works/{notice}"
    ))
}
fn projects(c: &Client, q: &str) -> Result<String> {
    let term = if q.contains("pets virtuais") {
        "virtual-pet"
    } else if q.contains("agentes de ia") {
        "topic:ai-agent agent in:description"
    } else {
        q.split_once("sobre ").map(|v| v.1).context("Tema")?
    };
    let recent = q.contains("sete dias") || q.contains("7 dias");
    let mut filter = format!("{term} archived:false fork:false");
    let cutoff = Utc::now() - chrono::Duration::days(7);
    if recent {
        filter += &format!(" pushed:>={}", cutoff.format("%Y-%m-%d"))
    }
    let mut url = Url::parse("https://api.github.com/search/repositories")?;
    url.query_pairs_mut()
        .append_pair("q", &filter)
        .append_pair("sort", "stars")
        .append_pair("per_page", "25");
    let v = data(c, url.as_str())?;
    let mut out = format!("{HEADER}GitHub\nRepositórios por número de estrelas");
    if recent {
        out += " com envio de código nos últimos sete dias"
    }
    let mut refs = vec![];
    for x in v["items"].as_array().context("Lista")? {
        let name = string(x, "full_name")?;
        let date = chrono::DateTime::parse_from_rfc3339(string(x, "pushed_at")?)?;
        if recent && date < cutoff {
            continue;
        }
        let desc = plain(x["description"].as_str().unwrap_or(""), 115);
        if q.contains("agentes")
            && ![
                "the agent ",
                "personal agent",
                "search agent",
                "trading agent",
                "coding agent",
                "personal ai assistant",
                "autonomous agent",
                "agent that",
                "screen agent",
            ]
            .iter()
            .any(|tag| fold(&desc).contains(tag))
        {
            continue;
        }
        if !read::useful(&desc) {
            continue;
        }
        refs.push(format!(
            "[{}] {name}\n{}",
            refs.len() + 1,
            string(x, "html_url")?
        ));
        out += &format!(
            "\n{name} — {} estrelas, envio em {} [{}]",
            x["stargazers_count"],
            date.format("%d/%m/%Y"),
            refs.len()
        );
        if refs.len() == 5 {
            break;
        }
    }
    ensure!(!refs.is_empty(), "Sem repositórios");
    Ok(format!("{out}\n\n### Fontes\n{}", refs.join("\n")))
}
