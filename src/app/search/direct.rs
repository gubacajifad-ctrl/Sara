//! Deterministic short answers. Never send measurements to a language model.
use super::{super::commands::fold, *};
use serde::Deserialize;

pub(crate) fn capital(q: &str) -> Option<String> {
    let f = fold(q);
    let (_, tail) = f.split_once("capital ")?;
    let name = tail.trim_matches(['?', '!', '.', ' ']);
    let name = ["do ", "da ", "de ", "dos ", "das "]
        .iter()
        .find_map(|p| name.strip_prefix(p))
        .unwrap_or(name);
    let name = name
        .trim_end_matches(" por favor")
        .trim_end_matches(" hoje");
    let alias = match name {
        "eua" | "estados unidos" => "US",
        "russia" => "RU",
        "coreia do sul" => "KR",
        "coreia do norte" => "KP",
        "holanda" => "NL",
        "cambodia" => "KH",
        _ => "",
    };
    for row in include_str!("../../../assets/capitais.tsv").lines() {
        let mut fields = row.split('\t');
        let code = fields.next()?;
        let country = fields.next()?;
        let city = fields.next()?;
        if code == alias || fold(country) == name {
            let result=match code {
 "ZA"=>"A África do Sul tem três capitais. Pretória é a administrativa, a Cidade do Cabo é a legislativa e Bloemfontein é a judiciária.".into(),
 "BO"=>"A capital constitucional da Bolívia é Sucre. La Paz é a sede do governo.".into(),
 _=>{let city=match code{"RU"=>"Moscou","US"=>"Washington, D.C.","NL"=>"Amsterdã","AU"=>"Canberra",_=>city};
 let prep=match code{"KH"|"BR"|"JP"|"CA"|"GB"|"PE"|"VN"|"MX"|"EG"|"UY"|"CL"=>"do","US"|"NL"|"AE"=>"dos","PT"|"IL"|"CU"|"AO"|"MZ"|"HT"|"PY"|"SG"|"TL"|"MG"|"MT"=>"de",_=>"da"};
 let country=match code{"RU"=>"Rússia","KR"=>"Coreia do Sul","KP"=>"Coreia do Norte",_=>country};
 let answer=if matches!(code,"KH"|"BR"|"JP"|"CA"|"GB"|"PE"|"VN"|"MX"|"EG"|"UY"|"CL"|"US"|"NL"|"AE"|"PT"|"FR"|"DE"|"IT"|"RU"|"AR"|"CN"|"IN"|"AU"|"ES"|"KR"|"KP"|"CH"|"IE"|"SE"|"NO"|"BE"|"CO"|"VE"|"NZ"|"TH"|"GR"|"PL"){format!("A capital {prep} {country} é {city}")}else{format!("{country} tem {city} como capital")};
 format!("{}.",answer.trim_end_matches('.'))}
 };
            return Some(format!(
                "{HEADER}Capital\n{result}\nhttps://servicodados.ibge.gov.br/api/v1/paises/{code}"
            ));
        }
    }
    None
}
pub(crate) fn weather(q: &str) -> bool {
    let f = fold(q);
    if [
        "clima organizacional",
        "clima de trabalho",
        "clima da empresa",
        "clima politico",
        "tempo de viagem",
        "tempo de voo",
        "tempo de entrega",
        "tempo de espera",
        "quanto tempo",
        "tempo para fazer",
        "diferenca entre",
        "temperatura do corpo",
        "temperatura do pc",
        "temperatura da cpu",
        "clima tropical",
        "mudanca climatica",
        "previsao de entrega",
    ]
    .iter()
    .any(|p| f.contains(p))
    {
        return false;
    }
    [
        "clima",
        "previsao do tempo",
        "previsao para",
        "previsao em",
        "vai chover",
        "esta chovendo",
        "ta chovendo",
        "chance de chuva",
        "probabilidade de chuva",
        "quantos graus",
        "temperatura",
        "tempo em ",
        "tempo de ",
        "tempo para ",
        "tempo agora",
        "tempo hoje",
        "tempo amanha",
        "tempo na cidade",
        "tempo no ",
        "tempo na ",
    ]
    .iter()
    .any(|k| f.contains(k))
        && !f.contains("o que e ")
        && !f.contains("climatic")
        && !f.contains("temperatura de fusao")
        && !f.contains("temperatura de ebulicao")
}
fn location(q: &str) -> String {
    let s = fold(q).replace(['?', ',', '!', ':', ';', '/', '(', ')', '.'], " ");
    let mut words: Vec<_> = s.split_whitespace().collect();
    if let Some(i) = words
        .iter()
        .position(|w| matches!(*w, "em" | "no" | "na" | "para" | "pra"))
    {
        words.drain(..=i);
    }
    while words.first().is_some_and(|w| {
        matches!(
            *w,
            "do" | "da"
                | "de"
                | "cidade"
                | "o"
                | "a"
                | "e"
                | "qual"
                | "hoje"
                | "agora"
                | "amanha"
                | "tempo"
                | "clima"
                | "temperatura"
                | "esta"
                | "ta"
                | "como"
                | "vai"
                | "chover"
                | "previsao"
                | "quantos"
                | "graus"
                | "aqui"
                | "fazendo"
                | "minha"
                | "chovendo"
                | "ser"
                | "ficar"
                | "me"
                | "diga"
                | "mostre"
                | "em"
                | "para"
                | "na"
                | "no"
                | "atual"
                | "pra"
                | "chance"
                | "probabilidade"
                | "chuva"
                | "faz"
                | "quero"
                | "saber"
                | "favor"
                | "por"
        )
    }) {
        words.remove(0);
    }
    if let Some(i) = words.iter().position(|w| {
        matches!(
            *w,
            "agora"
                | "hoje"
                | "amanha"
                | "neste"
                | "nesta"
                | "atualmente"
                | "por"
                | "durante"
                | "vai"
                | "esta"
                | "ta"
                | "depois"
                | "aqui"
                | "essa"
                | "nesse"
                | "clima"
                | "tempo"
                | "temperatura"
                | "as"
        )
    }) {
        words.truncate(i)
    }
    words
        .join(" ")
        .replace(" no estado do ", " ")
        .replace(" no estado de ", " ")
        .replace(" no ", " ")
        .replace(" na ", " ")
}
#[derive(Deserialize)]
struct Place {
    name: String,
    latitude: f64,
    longitude: f64,
    #[serde(default)]
    admin1: String,
    #[serde(default)]
    country: String,
    #[serde(default)]
    country_code: String,
}
fn lookup(c: &Client, city: &str) -> Result<Place> {
    let states = "ac:acre al:alagoas ap:amapa am:amazonas ba:bahia ce:ceara df:distrito_federal es:espirito_santo go:goias ma:maranhao mt:mato_grosso ms:mato_grosso_do_sul mg:minas_gerais pa:para pb:paraiba pr:parana pe:pernambuco pi:piaui rj:rio_de_janeiro rn:rio_grande_do_norte rs:rio_grande_do_sul ro:rondonia rr:roraima sc:santa_catarina sp:sao_paulo se:sergipe to:tocantins";
    let clean = fold(city)
        .replace([',', '/', '-'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let (base, state) = states
        .split_whitespace()
        .filter_map(|pair| pair.split_once(':'))
        .find_map(|(uf, state)| {
            let state = state.replace('_', " ");
            let base = clean
                .strip_suffix(&format!(" {uf}"))
                .or_else(|| clean.strip_suffix(&format!(" {state}")))?;
            (!matches!(
                base,
                "sao" | "rio de" | "mato" | "espirito" | "belo" | "santa"
            ) && !base.ends_with(" do")
                && !base.ends_with(" de"))
            .then_some((base, state))
        })
        .unwrap_or((&clean, String::new()));
    #[derive(Deserialize)]
    struct Places {
        #[serde(default)]
        results: Vec<Place>,
    }
    let data = fetch(
        c,
        "https://geocoding-api.open-meteo.com/v1/search",
        &[("name", base), ("language", "pt"), ("count", "15")],
    )?;
    let mut rows: Vec<_> = serde_json::from_str::<Places>(&data)?
        .results
        .into_iter()
        .filter(|p| state.is_empty() || fold(&p.admin1) == state)
        .collect();
    rows.sort_by_key(|p| (fold(&p.name) != base, p.country_code != "BR"));
    rows.into_iter().next().context("cidade")
}
#[derive(Deserialize)]
struct Current {
    time: String,
    temperature_2m: f64,
    weather_code: u8,
}
#[derive(Deserialize)]
struct Daily {
    time: Vec<String>,
    temperature_2m_max: Vec<f64>,
    temperature_2m_min: Vec<f64>,
    precipitation_probability_max: Vec<Option<u8>>,
}
#[derive(Deserialize)]
struct Forecast {
    daily: Daily,
    current: Current,
    utc_offset_seconds: i64,
}
fn condition(code: u8) -> &'static str {
    match code {
        0 => "céu limpo",
        1 => "céu quase limpo",
        2 => "céu parcialmente nublado",
        3 => "céu nublado",
        45 | 48 => "neblina",
        51..=57 => "garoa",
        61..=67 => "chuva",
        71..=77 | 85 | 86 => "neve",
        80..=82 => "pancadas de chuva",
        95..=99 => "trovoadas",
        _ => "",
    }
}
fn report(c: &Client, p: &Place, day: usize) -> Result<String> {
    let mut url = Url::parse("https://api.open-meteo.com/v1/forecast")?;
    url.query_pairs_mut()
        .append_pair("latitude", &p.latitude.to_string())
        .append_pair("longitude", &p.longitude.to_string())
        .append_pair("timezone", "auto")
        .append_pair("current", "temperature_2m,weather_code")
        .append_pair(
            "daily",
            "temperature_2m_min,temperature_2m_max,precipitation_probability_max",
        )
        .append_pair("forecast_days", "3");
    let data: Forecast = serde_json::from_str(&fetch(c, url.as_str(), &[])?)?;
    let now = chrono::Utc::now().naive_utc()
        + chrono::Duration::seconds(data.utc_offset_seconds.clamp(-50400, 50400));
    let time = chrono::NaiveDateTime::parse_from_str(&data.current.time, "%Y-%m-%dT%H:%M")?;
    ensure!((now - time).num_minutes().abs() <= 90, "dados antigos");
    let d = &data.daily;
    let date = chrono::NaiveDate::parse_from_str(d.time.get(day).context("dia")?, "%Y-%m-%d")?;
    ensure!(
        date == now.date() + chrono::Duration::days(day as i64),
        "data incorreta"
    );
    let lo = d.temperature_2m_min.get(day).context("mínima")?;
    let hi = d.temperature_2m_max.get(day).context("máxima")?;
    let place = if p.country_code == "BR" && !p.admin1.is_empty() && p.admin1 != p.name {
        format!("{}, {}", p.name, p.admin1)
    } else {
        format!("{}, {}", p.name, p.country)
    };
    let period = ["Hoje", "Amanhã", "Depois de amanhã"][day];
    let mut lines = if day == 0 {
        let sky = condition(data.current.weather_code);
        let suffix = if sky.is_empty() {
            String::new()
        } else {
            format!(", com {sky}")
        };
        format!(
            "Em {place}, faz {:.0} °C{suffix}.\nHoje, mínima de {lo:.0} °C e máxima de {hi:.0} °C.",
            data.current.temperature_2m
        )
    } else {
        format!(
            "{period} ({}) em {place}, a previsão é de {lo:.0} °C a {hi:.0} °C.",
            date.format("%d/%m")
        )
    };
    if let Some(Some(prob)) = d.precipitation_probability_max.get(day) {
        lines.push_str(&format!(" Chance de chuva de {prob}%."))
    }
    if day == 0 {
        lines.push_str(&format!(
            "\nDados das {} (hora local).",
            time.format("%H:%M")
        ))
    }
    Ok(format!("{HEADER}Clima\n{lines}\n{url}"))
}
pub(crate) fn forecast(q: &str, default: &str) -> String {
    let f = fold(q);
    if [
        "semana",
        "ontem",
        "sabado",
        "domingo",
        "segunda-feira",
        "terca-feira",
        "quarta-feira",
        "quinta-feira",
        "sexta-feira",
        "mes que vem",
        "proximos dias",
    ]
    .iter()
    .any(|k| f.contains(k))
    {
        return "Consigo consultar hoje, amanhã ou depois de amanhã. Qual desses dias você quer?"
            .into();
    }
    let day = if f.contains("depois de amanha") {
        2
    } else {
        usize::from(f.contains("amanha"))
    };
    let city = location(q);
    let city = if city.is_empty() {
        default.trim()
    } else {
        &city
    };
    if city.is_empty() {
        return "De qual cidade você quer saber a previsão?".into();
    }
    let Ok(c) = client() else {
        return "Não consegui conectar ao serviço de previsão.".into();
    };
    match lookup(&c,city){
 Ok(p)=>report(&c,&p,day).unwrap_or_else(|_|format!("Não consegui confirmar uma previsão atualizada para {}. Tente novamente em alguns minutos.",p.name)),
 Err(e) if e.to_string()=="cidade"=>format!("Não encontrei “{city}”. Pode informar a cidade e o estado?"),
 Err(_)=>"Não consegui consultar o serviço de localização. Tente novamente em alguns minutos.".into()
 }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cases() {
        for q in ["qual a capital da camboja", "Qual é a capital do Camboja?"] {
            assert!(capital(q).unwrap().contains("Phnom Penh"))
        }
        assert!(
            capital("qual a capital do Japão")
                .unwrap()
                .contains("Tóquio")
        );
        for q in [
            "qual o clima agora em São João dos Patos",
            "Como está o tempo em São João dos Patos agora?",
            "Vai chover amanhã em São João dos Patos?",
        ] {
            assert!(weather(q));
            assert_eq!(location(q), "sao joao dos patos")
        }
        assert!(!weather("quanto tempo demora em casa?"));
        assert!(forecast("qual o clima agora?", "").contains("cidade"));
    }
    #[test]
    #[ignore = "Open-Meteo"]
    fn real_weather() {
        for (q, expected) in [
            ("Qual o clima agora em São João dos Patos?", "Maranhão"),
            ("Vai chover em Curitiba amanhã?", "Amanhã"),
            ("Como está o tempo em Lisboa?", "Portugal"),
            ("Temperatura em Manaus AM", "Amazonas"),
        ] {
            let a = forecast(q, "");
            println!("{a}");
            assert!(
                a.contains(expected)
                    && a.contains("°C")
                    && a.contains("https://api.open-meteo.com")
            )
        }
    }
}
