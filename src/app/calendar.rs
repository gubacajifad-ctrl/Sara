use super::commands::fold;
use chrono::{DateTime, Datelike, FixedOffset, Local, NaiveDate, NaiveDateTime};

fn weekday(day: NaiveDate) -> &'static str {
    [
        "segunda-feira",
        "terça-feira",
        "quarta-feira",
        "quinta-feira",
        "sexta-feira",
        "sábado",
        "domingo",
    ][day.weekday().num_days_from_monday() as usize]
}

// Sample once per request so even an open conversation follows midnight and time zone changes.
pub(super) fn system_prompt(prompt: &str) -> String {
    at(prompt, Local::now().fixed_offset())
}
fn at(prompt: &str, now: DateTime<FixedOffset>) -> String {
    format!(
        "{prompt}\nRelógio local do usuário nesta mensagem: {}, {} (UTC{}). Ano atual: {}. Use esta referência para hoje, ontem, amanhã e saudações. Ela prevalece sobre datas desatualizadas no histórico e sobre o ano de treinamento. Não trate o ano atual como futuro. Só mencione a data quando for pertinente.",
        weekday(now.date_naive()),
        now.format("%d/%m/%Y %H:%M"),
        now.format("%:z"),
        now.year()
    )
}

pub(super) fn reply(text: &str, now: NaiveDateTime) -> Option<String> {
    if text.len() > 160 || text.contains('\n') {
        return None;
    }
    let folded = fold(text);
    let key = folded.trim_matches(|c: char| !c.is_alphanumeric());
    let key = key
        .strip_prefix("sara, ")
        .or_else(|| key.strip_prefix("sara "))
        .unwrap_or(key)
        .trim();
    match key {
        "que ano e hoje"
        | "que ano e esse"
        | "que ano e"
        | "em que ano estamos"
        | "em qual ano estamos"
        | "qual o ano atual"
        | "qual e o ano atual"
        | "que ano estamos" => Some(format!("Estamos em {}.", now.year())),
        "que dia e hoje"
        | "qual a data de hoje"
        | "qual e a data de hoje"
        | "que dia da semana e hoje"
        | "qual a data atual"
        | "que dia e hj" => Some(format!(
            "Hoje é {}, {}.",
            weekday(now.date()),
            now.format("%d/%m/%Y")
        )),
        "que horas sao" | "que horas sao agora" | "qual a hora agora" => {
            Some(format!("Agora são {}.", now.format("%H:%M")))
        }
        _ => {
            let mut words = key.split_whitespace();
            if words.next()? != "feliz" {
                return None;
            }
            let next = words.next()?;
            let year = if next == "ano" && words.next()? == "novo" {
                if now.month() == 12 {
                    now.year() + 1
                } else {
                    now.year()
                }
            } else {
                next.trim_end_matches(['!', ',', '.']).parse::<i32>().ok()?
            };
            if year != now.year() && !(now.month() == 12 && year == now.year() + 1) {
                return None;
            }
            if !words.all(|s| s == "sara" || s.chars().all(|c| c == 'k' || !c.is_alphanumeric())) {
                return None;
            }
            let laughter = if key.contains("kk") { " kkkkk" } else { "" };
            let follow_up = match now.month() {
                12 => "Como vai ser a virada por aí?",
                1 => "Como foi a virada por aí?",
                _ => "Como tá sendo o ano por aí?",
            };
            Some(format!(
                "Feliz {year} pra você também!{laughter} 🧡 Que esse ano te traga um monte de coisa boa. {follow_up}"
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn midnight_in_brazil() {
        let before = DateTime::parse_from_rfc3339("2026-12-31T23:59:59-03:00").unwrap();
        let after = before + chrono::TimeDelta::seconds(1);
        let old = at("Sara", before);
        let new = at("Sara", after);
        assert!(old.contains("quinta-feira, 31/12/2026 23:59") && old.contains("Ano atual: 2026"));
        assert!(
            new.contains("sexta-feira, 01/01/2027 00:00 (UTC-03:00)")
                && new.contains("Ano atual: 2027")
        );
        assert!(
            reply("feliz 2027 kkkkk", before.naive_local())
                .unwrap()
                .contains("Como vai ser")
        );
        let now = after.naive_local();
        let r = reply("feliz 2027 kkkkk", now).unwrap();
        assert!(r.contains("Feliz 2027") && !r.contains("adiantado"));
        assert_eq!(
            reply("Sara, em que ano estamos?", now).unwrap(),
            "Estamos em 2027."
        );
        assert!(
            reply("Que dia é hoje?", now)
                .unwrap()
                .contains("01/01/2027")
        );
        assert!(reply("Feliz 2028", now).is_none());
        assert!(reply("Feliz 2027, pode criar um lembrete?", now).is_none());
        assert!(reply("Feliz 2027\n\nArquivo • teste", now).is_none());
    }
    #[test]
    fn current_year_greeting_is_local() {
        let ctx = egui::Context::default();
        let mut pet = crate::app::Pet::new(&ctx, Default::default());
        let year = Local::now().year();
        pet.send(&ctx, 0, format!("feliz {year} kkkkk"));
        let chat = &pet.data.chats[0];
        assert!(chat.working.is_none());
        assert_eq!(chat.messages.len(), 2);
        assert!(
            chat.messages[1]
                .text
                .starts_with(&format!("Feliz {year} pra você também!"))
        );
        let _ = std::fs::remove_file(crate::app::data::Data::path().unwrap());
    }
    #[test]
    fn conversation_with_old_history() {
        use crate::app::data::{Data, Message};
        let mut d = Data::default();
        d.chats = vec![Default::default()];
        for (mine, text) in [(false, "Haha, adiantado!"), (true, "já é ano novo")] {
            d.chats[0].messages.push(Message {
                mine,
                text: text.into(),
            });
        }
        let body = d.reply_body(0, &[]).unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let system = json["messages"][0]["content"].as_str().unwrap();
        assert!(system.contains(&Local::now().format("%d/%m/%Y").to_string()));
        assert_eq!(json["messages"][1]["content"], "Haha, adiantado!");
    }
}
