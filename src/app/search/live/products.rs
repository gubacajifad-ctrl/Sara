use super::*;
use scraper::{Html, Selector};
pub(super) fn ssd(c: &Client, _: &str) -> Result<String> {
    let url = "https://www.kabum.com.br/busca/ssd-nvme-1tb";
    let s = fetch(c, url, &[]).or_else(|_| read::page(url).map(|r| r.1))?;
    let mut rows = vec![];
    let mut urls = String::new();
    for part in s.split("<a href=\"/produto/").skip(1).take(60) {
        let Some((slug, body)) = part.split_once('"') else {
            continue;
        };
        if !slug
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_/".contains(&b))
        {
            continue;
        }
        let Some((card, _)) = body.split_once("</a>") else {
            continue;
        };
        if card.len() > 50000 {
            continue;
        }
        let doc = Html::parse_fragment(card);
        let line = doc
            .root_element()
            .text()
            .collect::<Vec<_>>()
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let Some((_, offer)) = line.split_once("SSD ") else {
            continue;
        };
        let Some((model, price)) = offer.split_once("R$") else {
            continue;
        };
        let Some((amount, _)) = price
            .split_once("No PIX")
            .or_else(|| price.split_once("no Pix"))
            .or_else(|| price.split_once("no PIX"))
        else {
            continue;
        };
        let f = fold(model).replace(' ', "");
        if !["1tb", "nvme", "leitura", "gravacao"]
            .iter()
            .all(|k| f.contains(k))
            || model.len() > 210
            || amount.len() > 18
            || !amount
                .trim()
                .chars()
                .all(|c| c.is_ascii_digit() || c.is_whitespace() || ".,".contains(c))
        {
            continue;
        }
        let path = &format!("/produto/{slug}");
        if urls.contains(path) {
            continue;
        }
        let i = rows.len() + 1;
        rows.push(format!(
            "SSD {} — R$ {} no Pix [{i}]",
            model.trim(),
            amount.trim()
        ));
        urls.push_str(&format!("\n[{i}] KaBuM!\nhttps://www.kabum.com.br{path}"));
        if i == 3 {
            break;
        }
    }
    ensure!(!rows.is_empty(), "Sem ofertas verificáveis");
    Ok(format!(
        "{HEADER}SSDs NVMe\n{}\n\n{}\nPreços de vitrine em {}, sujeitos a alteração e frete. Velocidades anunciadas, sem teste independente.\n\n### Fontes{urls}\n[{}] Vitrine\n{url}",
        rows.join("\n"),
        "Compare também garantia e durabilidade antes da compra.",
        chrono::Local::now().format("%d/%m/%Y %H:%M"),
        rows.len() + 1
    ))
}
pub(super) fn energy(c: &Client, _: &str) -> Result<String> {
    let costs = "https://ourworldindata.org/grapher/levelized-cost-of-energy.csv?country=~OWID_WRL";
    let cap = "https://www.eia.gov/electricity/monthly/epm_table_grapher.php?t=epmt_6_07_b";
    let body = fetch(c, costs, &[])?;
    let head = body
        .lines()
        .next()
        .context("CSV vazio")?
        .split(',')
        .collect::<Vec<_>>();
    let line = body
        .lines()
        .rev()
        .find(|l| l.starts_with("World,OWID_WRL,"))
        .context("Sem agregado mundial")?
        .split(',')
        .collect::<Vec<_>>();
    let get = |label: &str| -> Result<f64> {
        let i = head
            .iter()
            .position(|v| *v == label)
            .context("Coluna desconhecida")?;
        Ok(line.get(i).context("Valor ausente")?.parse::<f64>()? * 1000.)
    };
    let year = line.get(2).context("Ano ausente")?;
    let mut a = format!(
        "Em {year}, o custo nivelado médio mundial em US$/MWh foi de {:.2} na solar fotovoltaica, {:.2} na eólica terrestre e {:.2} na marítima. Esses custos de geração não são tarifas residenciais. [1]",
        get("Solar photovoltaic")?,
        get("Onshore wind")?,
        get("Offshore wind")?
    );
    if let Ok((_, s)) = read::page(cap) {
        let doc = Html::parse_document(&s);
        for tr in doc.select(&Selector::parse("tr").unwrap()) {
            let text = tr.text().collect::<Vec<_>>().join(" ");
            let v = text.split_whitespace().collect::<Vec<_>>();
            if v.first() == Some(year)
                && v.len() == 19
                && v[12].ends_with('%')
                && v[16].ends_with('%')
            {
                a.push_str(&format!("\nNos EUA, no mesmo ano, o fator de capacidade foi {} para fotovoltaica e {} para vento. Mede geração em relação ao máximo nominal ao longo do tempo, não eficiência de conversão. Varia conforme o local. [2]",v[12],v[16]));
                break;
            }
        }
    }
    let mut out = answer("Our World in Data • geração elétrica", a, costs);
    if out.contains("[2]") {
        out.push_str(&format!("\n[2] EIA • tabela 6.07.B\n{cap}"))
    }
    Ok(out)
}
pub(super) fn models(c: &Client, _: &str) -> Result<String> {
    let list = data(
        c,
        "https://huggingface.co/api/models?filter=gguf&search=4B&sort=downloads&limit=40&full=true",
    )?;
    let mut candidates = list
        .as_array()
        .context("Sem modelos")?
        .iter()
        .filter(|v| {
            v["id"]
                .as_str()
                .is_some_and(|s| s.to_lowercase().contains("-4b-"))
        })
        .collect::<Vec<_>>();
    candidates.sort_by_key(|v| std::cmp::Reverse(v["createdAt"].as_str()));
    let mut lines = vec![];
    let mut refs = String::new();
    for v in candidates.into_iter().take(6) {
        let id = string(v, "id")?;
        let Ok(files) = data(
            c,
            &format!("https://huggingface.co/api/models/{id}/tree/main"),
        ) else {
            continue;
        };
        if let Some(file) = files.as_array().into_iter().flatten().find(|e| {
            e["path"]
                .as_str()
                .is_some_and(|s| s.to_lowercase().contains("q4") && s.ends_with(".gguf"))
                && matches!(e["size"].as_u64(), Some(1000000000..=5000000000))
        }) {
            let i = lines.len() + 1;
            lines.push(format!(
                "{id} (criado em {}) — {} • {:.2} GB [{i}]",
                string(v, "createdAt")?
                    .split('T')
                    .next()
                    .unwrap_or_default(),
                string(file, "path")?,
                file["size"].as_u64().unwrap_or_default() as f64 / 1e9
            ));
            refs.push_str(&format!(
                "\n[{i}] {id}\nhttps://huggingface.co/{id}/tree/main"
            ));
            if i == 3 {
                break;
            }
        }
    }
    ensure!(!lines.is_empty(), "Sem pesos confirmados");
    Ok(format!(
        "{HEADER}Hugging Face\nCandidatos de 4B entre os mais baixados em GGUF, por data de criação do repositório.\n{}\nCom 8 GB de VRAM, o tamanho dos pesos deixa margem para o runtime e cache KV em contexto curto. É uma estimativa, sem benchmark.\n\n### Fontes{refs}",
        lines.join("\n")
    ))
}
pub(super) fn apps(c: &Client, _: &str) -> Result<String> {
    let json = data(
        c,
        "https://api.github.com/search/repositories?q=windows+offline+transcription+in:description,readme+topic:whisper+archived:false&sort=stars&per_page=25",
    )?;
    let mut rows = vec![];
    let mut refs = String::new();
    for group in json["items"].as_array().context("Sem projetos")?.chunks(4) {
        std::thread::scope(|s| {
            let jobs = group
                .iter()
                .map(|v| {
                    s.spawn(move || -> Option<_> {
                        let name = v["full_name"].as_str()?;
                        let purpose = fold(v["description"].as_str()?);
                        if !["transcri", "speech", "whisper", "dictation"]
                            .iter()
                            .any(|w| purpose.contains(w))
                        {
                            return None;
                        }
                        let license = v["license"]["spdx_id"]
                            .as_str()
                            .filter(|l| *l != "NOASSERTION")?;
                        let branch = v["default_branch"].as_str()?;
                        let url =
                            format!("https://raw.githubusercontent.com/{name}/{branch}/README.md");
                        let md = fetch(c, &url, &[]).ok()?.to_lowercase();
                        if md.contains("windows")
                            && (md.contains("offline") || md.contains("local transcription"))
                            && md.contains("transcri")
                            && (md.contains("transcription") || md.contains("transcribe"))
                            && !md.contains("video clipping")
                        {
                            Some((name, license, url))
                        } else {
                            None
                        }
                    })
                })
                .collect::<Vec<_>>();
            for (name, license, url) in jobs.into_iter().filter_map(|j| j.join().ok().flatten()) {
                let n = rows.len() + 1;
                rows.push(format!("{name} — {license} [{n}]"));
                refs.push_str(&format!("\n[{n}] {name}\n{url}"));
                if n == 5 {
                    break;
                }
            }
        });
        if rows.len() == 5 {
            break;
        }
    }
    ensure!(!rows.is_empty(), "Nenhum README confirmado");
    Ok(format!(
        "{HEADER}Transcrição local\nProjetos com código aberto que mencionam Windows e transcrição local ou offline nos READMEs. Incluem ferramentas técnicas.\n{}\nBaixe o modelo antes de desconectar. Não testei os instaladores nem serviços opcionais pagos.\n\n### Fontes{refs}",
        rows.join("\n")
    ))
}
