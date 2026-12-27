use chrono::{Datelike, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta};
use serde::{Deserialize, Deserializer, Serialize};

pub fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

#[derive(Default, Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub enum Repeat {
    #[default]
    Once,
    Daily,
    Weekly,
}
impl Repeat {
    fn days(self) -> Option<i64> {
        match self {
            Self::Once => None,
            Self::Daily => Some(1),
            Self::Weekly => Some(7),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Once => "Uma vez",
            Self::Daily => "Todo dia",
            Self::Weekly => "Toda semana",
        }
    }
    pub fn after(self, first: NaiveDateTime, now: NaiveDateTime) -> Option<NaiveDateTime> {
        if first > now {
            return Some(first);
        }
        let period = self.days()?;
        let count = (now - first).num_days() / period + 1;
        first.checked_add_signed(TimeDelta::days(count * period))
    }
}
#[derive(Default, Clone, Serialize, Deserialize, Debug)]
pub struct Task {
    pub title: String,
    pub done: bool,
    pub reminder: bool,
    pub day: Option<NaiveDate>,
    pub time: Option<NaiveTime>,
    pub seen: bool,
    #[serde(default)]
    pub repeat: Repeat,
}
pub fn load<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Task>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Record {
        Current(Task),
        Old(bool, String),
    }
    Ok(Vec::<Record>::deserialize(d)?
        .into_iter()
        .map(|row| match row {
            Record::Current(t) => t,
            Record::Old(done, title) => Task {
                done,
                title,
                ..Default::default()
            },
        })
        .collect())
}
impl Task {
    pub fn due(&self) -> Option<NaiveDateTime> {
        if self.done || self.seen {
            return None;
        }
        Some(self.day?.and_time(self.time?))
    }
    pub fn upcoming(&self, at: NaiveDateTime) -> Option<NaiveDateTime> {
        self.repeat.after(self.due()?, at)
    }
    pub fn occurs(&self, d: NaiveDate) -> bool {
        let Some(first) = self.day else { return false };
        d == first
            || (!self.done
                && d > first
                && self
                    .repeat
                    .days()
                    .is_some_and(|step| (d - first).num_days() % step == 0))
    }
    pub fn dismiss(&mut self, at: NaiveDateTime) {
        if let Some(next) = self.upcoming(at) {
            self.day = Some(next.date())
        } else {
            self.seen = true
        }
    }
    pub fn when(&self) -> String {
        let mut s = self
            .day
            .map(|d| d.format("%d/%m/%Y").to_string())
            .unwrap_or_else(|| "Sem data".into());
        if let Some(t) = self.time {
            s.push_str(&t.format(" às %H:%M").to_string())
        }
        if self.repeat != Repeat::Once {
            s.push_str(" • ");
            s.push_str(self.repeat.label())
        }
        s
    }
    pub fn confirmation(&self) -> String {
        let kind = if self.reminder {
            "Lembrete criado"
        } else {
            "Tarefa criada"
        };
        if self.day.is_none() {
            format!("{kind} • {}", self.title)
        } else {
            format!("{kind} • {} • {}", self.when(), self.title)
        }
    }
}
pub fn latest(tasks: &[Task], now: NaiveDateTime) -> Option<usize> {
    tasks
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let due = t.due()?;
            if due > now {
                return None;
            }
            let last = if let Some(period) = t.repeat.days() {
                due + TimeDelta::days((now - due).num_days() / period * period)
            } else {
                due
            };
            Some((last, i))
        })
        .max()
        .map(|(_, i)| i)
}
pub fn next(tasks: &[Task]) -> Option<(usize, NaiveDateTime)> {
    tasks
        .iter()
        .enumerate()
        .filter_map(|(i, t)| Some((i, t.due()?)))
        .min_by_key(|v| v.1)
}
fn number(s: &str) -> Option<u32> {
    let words = [
        "zero",
        "uma",
        "duas",
        "tres",
        "quatro",
        "cinco",
        "seis",
        "sete",
        "oito",
        "nove",
        "dez",
        "onze",
        "doze",
        "treze",
        "quatorze",
        "quinze",
        "dezesseis",
        "dezessete",
        "dezoito",
        "dezenove",
        "vinte",
    ];
    match s {
        "um" => Some(1),
        "dois" => Some(2),
        "catorze" => Some(14),
        "meia" | "trinta" => Some(30),
        "quarenta" => Some(40),
        "cinquenta" => Some(50),
        _ => s
            .parse()
            .ok()
            .or_else(|| words.iter().position(|w| *w == s).map(|x| x as u32)),
    }
}
pub fn clock(s: &str) -> Option<NaiveTime> {
    let (h, m) = s.split_once([':', 'h']).unwrap_or((s, ""));
    NaiveTime::from_hms_opt(number(h)?, if m.is_empty() { 0 } else { number(m)? }, 0)
}
const HELP: &str = "Diga, por exemplo, “Me lembre de ligar amanhã às 9 horas”.";
type Parsed = Result<Task, &'static str>;
pub fn parse(text: &str, now: NaiveDateTime) -> Option<Parsed> {
    if text.len() > 1024 || text.contains('\n') {
        return None;
    }
    let raw: Vec<_> = text
        .split_whitespace()
        .map(|s| s.trim_matches([',', '.', '!', '?', ';', '"', '“', '”']))
        .filter(|s| !s.is_empty())
        .collect();
    let words: Vec<_> = raw
        .iter()
        .map(|s| {
            s.trim_end_matches(':')
                .to_lowercase()
                .replace(['á', 'ã', 'à', 'â'], "a")
                .replace(['ê', 'é'], "e")
                .replace('í', "i")
                .replace(['ó', 'õ', 'ô'], "o")
                .replace('ç', "c")
        })
        .collect();
    let mut w: Vec<_> = words.iter().map(String::as_str).collect();
    let mut start = 0;
    for prefix in [
        &["oi"][..],
        &["sara"],
        &["sarah"],
        &["por", "favor"],
        &["pode"],
        &["me"],
    ] {
        if w[start..].starts_with(prefix) {
            start += prefix.len()
        }
    }
    let mut command = &w[start..];
    if matches!(
        command.first(),
        Some(
            &("crie"
                | "criar"
                | "cria"
                | "adicione"
                | "adicionar"
                | "adiciona"
                | "agende"
                | "agendar"
                | "anote"
                | "coloque")
        )
    ) {
        command = &command[1..];
        if matches!(command.first(), Some(&("um" | "uma" | "a" | "o"))) {
            command = &command[1..]
        }
    }
    let reminder = match *command.first()? {
        "avise" | "avisa" | "lembrete" | "lembre" | "lembra" | "lembrar" | "lembre-me"
        | "lembra-me" => true,
        "tarefa" => false,
        _ => return None,
    };
    let offset = w.len() - command.len() + 1;
    w.drain(..offset);
    Some(details(&raw[offset..], &w, now, reminder))
}
fn details(raw: &[&str], w: &[&str], now: NaiveDateTime, reminder: bool) -> Parsed {
    let today = now.date();
    let mut day = None;
    let mut time = None;
    let mut repeat = Repeat::Once;
    let mut weekday = false;
    let mut relative = None;
    let mut title = Vec::new();
    let mut i = 0;
    while i < w.len() {
        let word = w[i];
        let get = |n| w.get(i + n).copied().unwrap_or("");
        let mut len = 1;
        if word == "diariamente"
            || word == "todo" && get(1) == "dia"
            || word == "todos" && get(1) == "os" && get(2) == "dias"
            || word == "todo" && get(1) == "o" && get(2) == "dia"
            || word == "a" && get(1) == "cada" && get(2) == "dia"
        {
            repeat = Repeat::Daily;
            len = if word == "diariamente" {
                1
            } else if get(1) == "dia" {
                2
            } else {
                3
            };
        } else if word == "semanalmente"
            || word == "toda" && get(1) == "semana"
            || word == "todas" && get(1) == "as" && get(2) == "semanas"
            || word == "a" && get(1) == "cada" && get(2) == "semana"
        {
            repeat = Repeat::Weekly;
            len = if word == "semanalmente" {
                1
            } else if word == "toda" {
                2
            } else {
                3
            };
        } else if matches!(word, "toda" | "todo")
            && [
                "domingo", "segunda", "terca", "quarta", "quinta", "sexta", "sabado",
            ]
            .contains(&get(1).trim_end_matches("-feira"))
        {
            repeat = Repeat::Weekly;
        } else if word == "daqui" && matches!(get(1), "a" | "ha")
            || word == "em"
                && number(get(1)).is_some()
                && matches!(
                    get(2),
                    "minutos" | "minuto" | "horas" | "hora" | "segundos" | "segundo" | "min"
                )
        {
            let pos = if word == "daqui" { 2 } else { 1 };
            let n = i64::from(number(get(pos)).ok_or(HELP)?);
            let secs = match get(pos + 1) {
                "hora" if get(pos) == "meia" => 1800,
                "hora" | "horas" => n * 3600,
                "minuto" | "minutos" | "min" => n * 60,
                "segundos" | "segundo" => n,
                "dia" | "dias" => n * 86400,
                _ => return Err(HELP),
            };
            if secs == 0 || secs > 366 * 86400 {
                return Err(HELP);
            }
            relative = Some(now + TimeDelta::seconds(secs));
            len = pos + 2;
        } else if matches!(word, "hoje" | "amanha")
            || word == "depois" && get(1) == "de" && get(2) == "amanha"
        {
            let days = match word {
                "hoje" => 0,
                "amanha" => 1,
                _ => {
                    len = 3;
                    2
                }
            };
            day = Some(today + TimeDelta::days(days));
        } else if let Some(d) = [
            "domingo", "segunda", "terca", "quarta", "quinta", "sexta", "sabado",
        ]
        .iter()
        .position(|x| *x == word.trim_end_matches("-feira"))
        {
            weekday = true;
            let diff = (d as i64 - i64::from(today.weekday().num_days_from_sunday())).rem_euclid(7);
            day = Some(today + TimeDelta::days(diff));
            if get(1) == "feira" {
                len = 2
            }
        } else if word.contains('/') && word.starts_with(|c: char| c.is_ascii_digit()) {
            let date = if word.matches('/').count() == 1 {
                format!("{word}/{}", today.year())
            } else {
                word.to_owned()
            };
            let mut d =
                NaiveDate::parse_from_str(&date, "%d/%m/%Y").map_err(|_| "Data inválida.")?;
            if d < today && word != date {
                d = d.with_year(today.year() + 1).ok_or("Data inválida.")?
            }
            day = Some(d)
        } else if matches!(word, "as" | "a") && clock(get(1)).is_some()
            || word.starts_with(|c: char| c.is_ascii_digit()) && word.contains([':', 'h'])
        {
            let pos = usize::from(matches!(word, "as" | "a"));
            let mut t = clock(get(pos)).ok_or(HELP)?;
            len = pos + 1;
            if matches!(get(len), "horas" | "hora") {
                len += 1
            }
            if get(len) == "e"
                && let Some(m) = number(get(len + 1))
            {
                use chrono::Timelike;
                t = t.with_minute(m).ok_or(HELP)?;
                len += 2;
                if matches!(get(len), "minuto" | "minutos") {
                    len += 1
                }
            }
            if get(len) == "da" && matches!(get(len + 1), "manha" | "tarde" | "noite") {
                use chrono::Timelike;
                if t.hour() < 12 && get(len + 1) != "manha" {
                    t = t.with_hour(t.hour() + 12).ok_or(HELP)?
                }
                len += 2
            }
            time = Some(t);
        } else {
            if !(title.is_empty() && matches!(word, "de" | "para" | "pra" | "que" | "me" | "a")) {
                title.push((raw[i], word))
            }
            i += 1;
            continue;
        }
        while title.last().is_some_and(|(_, s)| {
            matches!(*s, "para" | "pra" | "na" | "no" | "dia" | "a" | "as" | "em")
        }) {
            title.pop();
        }
        i += len;
    }
    if let Some(d) = relative {
        if day.is_some() || time.is_some() {
            return Err(HELP);
        }
        day = Some(d.date());
        time = Some(d.time())
    }
    if (reminder || repeat != Repeat::Once) && time.is_none() {
        return Err(HELP);
    }
    if let Some(t) = time {
        let mut d = day.unwrap_or_else(|| {
            if t <= now.time() && repeat == Repeat::Once {
                today + TimeDelta::days(1)
            } else {
                today
            }
        });
        if d.and_time(t) <= now {
            if repeat != Repeat::Once {
                d = repeat.after(d.and_time(t), now).ok_or(HELP)?.date()
            } else if weekday {
                d += TimeDelta::days(7)
            } else {
                return Err("Esse horário já passou. Escolha outro horário.");
            }
        }
        day = Some(d)
    }
    if title.is_empty() {
        return Err("O que devo anotar? Inclua o nome da tarefa ou do lembrete.");
    }
    Ok(Task {
        title: title.into_iter().map(|t| t.0).collect::<Vec<_>>().join(" "),
        day,
        time,
        reminder: reminder || repeat != Repeat::Once,
        repeat,
        ..Default::default()
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{Event, Pet, data::Data};
    #[test]
    fn recurrence() {
        let at = NaiveDate::from_ymd_opt(2026, 12, 31)
            .unwrap()
            .and_hms_opt(14, 0, 0)
            .unwrap();
        for (text, kind, days) in [
            (
                "Sara, me lembre de beber água todo dia às 9h",
                Repeat::Daily,
                1,
            ),
            (
                "Me lembre todos os dias às nove de beber água",
                Repeat::Daily,
                1,
            ),
            (
                "Me avise toda semana às nove de beber água",
                Repeat::Weekly,
                7,
            ),
            (
                "Me lembre de beber água toda quinta-feira às nove",
                Repeat::Weekly,
                7,
            ),
            ("Lembrete: beber água toda sexta às nove", Repeat::Weekly, 1),
        ] {
            let mut t = parse(text, at).unwrap().unwrap();
            assert_eq!(t.repeat, kind);
            assert_eq!(t.title, "beber água");
            let due = t.due().unwrap();
            assert_eq!(due.date(), at.date() + TimeDelta::days(days));
            let step = kind.days().unwrap();
            assert!(t.occurs(due.date() + TimeDelta::days(step)));
            t.dismiss(due + TimeDelta::days(2 * step));
            assert_eq!(t.due(), Some(due + TimeDelta::days(3 * step)));
            t.done = true;
            assert!(t.upcoming(at).is_none());
        }
    }
    #[test]
    fn dates() {
        let base = NaiveDate::from_ymd_opt(2026, 12, 31)
            .unwrap()
            .and_hms_opt(23, 55, 0)
            .unwrap();
        for (phrase, title, when) in [
            (
                "Sara, me lembre de beber água daqui a dez minutos.",
                "beber água",
                "01/01/2027 às 00:05",
            ),
            (
                "me avise em meia hora de ligar para Ana",
                "ligar para Ana",
                "01/01/2027 às 00:25",
            ),
            (
                "Crie uma tarefa para comprar pão amanhã.",
                "comprar pão",
                "01/01/2027",
            ),
            (
                "Me lembre amanhã às três e meia da tarde de ligar",
                "ligar",
                "01/01/2027 às 15:30",
            ),
            ("Tarefa: estudar", "estudar", "Sem data"),
            (
                "Crie um lembrete para sexta-feira às 14h30 de lavar o carro",
                "lavar o carro",
                "01/01/2027 às 14:30",
            ),
            (
                "Me lembre de estudar às 08:00",
                "estudar",
                "01/01/2027 às 08:00",
            ),
            (
                "Tarefa: enviar relatório dia 03/01 às 15h",
                "enviar relatório",
                "03/01/2027 às 15:00",
            ),
        ] {
            let t = parse(phrase, base).unwrap().unwrap();
            assert_eq!(t.title, title);
            assert_eq!(t.when(), when)
        }
        for s in [
            "lembrete: comprar café",
            "me lembre de sair hoje às 9h",
            "me lembre de correr às 29:90",
            "tarefa: correr dia 31/02",
        ] {
            assert!(parse(s, base).unwrap().is_err())
        }
        assert!(parse("Como faço uma tarefa?", base).is_none());
    }
    #[test]
    fn migration_and_queue() {
        let mut json = serde_json::to_value(Data::default()).unwrap();
        json["tasks"] = serde_json::json!([[true, "Antiga"], [false, "Segunda"]]);
        let mut d: Data = serde_json::from_value(json).unwrap();
        assert!(d.tasks[0].done);
        assert_eq!(d.tasks[1].title, "Segunda");
        for n in [20, 10] {
            d.tasks.push(
                parse(&format!("Lembrete: regar em {n} minutos"), now())
                    .unwrap()
                    .unwrap(),
            )
        }
        assert_eq!(next(&d.tasks).unwrap().0, 3);
        d.tasks[3].seen = true;
        assert_eq!(next(&d.tasks).unwrap().0, 2);
        d.tasks[2].done = true;
        assert!(next(&d.tasks).is_none());
    }
    #[test]
    fn voice_and_storage() {
        let ctx = egui::Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        for (i, phrase) in [
            "Sara, me lembre de beber água daqui a dez minutos.",
            "Crie uma tarefa para comprar pão amanhã.",
        ]
        .iter()
        .enumerate()
        {
            let input = if let Ok(dir) = std::env::var("SARA_TEST_WAV") {
                let mut wav = hound::WavReader::open(
                    std::path::Path::new(&dir).join(format!("agenda{i}.wav")),
                )
                .unwrap();
                let rate = wav.spec().sample_rate;
                let samples = wav.samples::<i16>().map(Result::unwrap).collect();
                super::super::audio::transcribe((samples, rate), &Default::default()).unwrap()
            } else {
                phrase.to_string()
            };
            println!("Whisper: {input}");
            app.tx.send(Event::Voice(0, Ok(input))).unwrap();
            app.events(&ctx);
            assert!(app.working.is_none());
            assert_eq!(app.data.tasks.len(), i + 1);
        }
        let saved = Data::load().unwrap();
        assert!(saved.tasks[0].reminder && saved.tasks[0].title.contains("água"));
        assert!(
            saved.tasks[0]
                .due()
                .is_some_and(|t| (t - now()).num_seconds() > 550)
        );
        assert!(!saved.tasks[1].reminder && saved.tasks[1].title.contains("pão"));
        assert_eq!(saved.tasks[1].day, now().date().succ_opt());
        app.data.tasks[0].day = Some(now().date().pred_opt().unwrap());
        let _ = ctx.run_ui(Default::default(), |ui| app.update(ui));
        assert_eq!(app.alert, Some(0));
        app.data.tasks[0].seen = true;
        let _ = ctx.run_ui(Default::default(), |ui| app.update(ui));
        assert_eq!(app.alert, None);
        std::fs::remove_file(Data::path().unwrap()).unwrap();
    }
}
