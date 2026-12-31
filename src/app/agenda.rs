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
    #[serde(default)]
    pub extra: super::daily::Details,
    pub title: String,
    pub done: bool,
    pub reminder: bool,
    pub day: Option<NaiveDate>,
    pub time: Option<NaiveTime>,
    pub seen: bool,
    #[serde(default)]
    pub repeat: Repeat,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<NaiveDate>,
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
        if self.done || self.seen || self.extra.paused.is_some() {
            return None;
        }
        Some(self.day?.and_time(self.time?))
    }
    pub fn upcoming(&self, at: NaiveDateTime) -> Option<NaiveDateTime> {
        self.repeat
            .after(self.due()?, at)
            .filter(|next| self.until.is_none_or(|end| next.date() <= end))
    }
    pub fn occurs(&self, d: NaiveDate) -> bool {
        if self.until.is_some_and(|end| d > end) {
            return false;
        }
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
            s.push_str(self.repeat.label());
            if let Some(end) = self.until {
                s.push_str(&end.format(" até %d/%m/%Y").to_string());
            }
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
            if due > now || t.until.is_some_and(|end| now.date() > end) {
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
pub(super) fn number(s: &str) -> Option<u32> {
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
    if let Some(request) = parse_request(text, now) {
        return Some(request);
    }
    // A spoken request may follow a greeting or a false start.
    for (index, separator) in text.match_indices(['.', '!', '?', '…', ';']) {
        let sentence = separator.len() + index;
        let rest = text[sentence..].trim_start();
        let lower = rest.to_lowercase();
        if [
            "você pode ",
            "voce pode ",
            "pode criar ",
            "me lembre ",
            "me lembra ",
            "crie ",
            "cria ",
            "sara ",
            "sara,",
            "eu quero criar ",
        ]
        .iter()
        .any(|prefix| lower.starts_with(prefix))
            && let Some(result) = parse_request(rest, now)
        {
            return Some(result);
        }
    }
    None
}

fn one_week(words: &[&str]) -> bool {
    matches!(
        words,
        ["durante" | "por", "uma" | "1", "semana", ..]
            | ["durante" | "por", "sete" | "7", "dias", ..]
    )
}
fn parse_request(text: &str, now: NaiveDateTime) -> Option<Parsed> {
    let raw: Vec<_> = text
        .split_whitespace()
        .map(|s| s.trim_matches([',', '.', '!', '?', ';', '"', '“', '”']))
        .filter(|s| !s.is_empty())
        .collect();
    let normalized = super::commands::fold(text);
    let mut w: Vec<_> = normalized
        .split_whitespace()
        .map(|s| s.trim_matches([',', '.', '!', '?', ';', '"', '“', '”']))
        .filter(|s| !s.is_empty())
        .map(|s| s.trim_end_matches(':'))
        .collect();
    let mut start = 0;
    loop {
        start += match &w[start..] {
            ["por", "favor", ..] | ["voce", "pode", ..] => 2,
            ["eu", "quero" | "gostaria" | "preciso", "que", "voce", ..] => 4,
            ["quero" | "gostaria" | "preciso", "que", "voce", ..] => 3,
            ["eu", "quero" | "gostaria" | "preciso", ..] => 2,
            [
                "oi" | "ola" | "ei" | "sara" | "sarah" | "pode" | "me" | "quero" | "gostaria"
                | "preciso" | "de",
                ..,
            ] => 1,
            _ => break,
        };
    }
    if w[start..].ends_with(&["por", "favor"]) {
        w.truncate(w.len() - 2);
    }
    let mut command = &w[start..];
    let mut creation = false;
    if matches!(
        command.first(),
        Some(
            &("crie"
                | "cri"
                | "criar"
                | "cria"
                | "adicione"
                | "adicionar"
                | "adiciona"
                | "agende"
                | "agendar"
                | "agenda"
                | "faz"
                | "faca"
                | "fazer"
                | "coloca"
                | "anota"
                | "cria-me"
                | "anote"
                | "coloque")
        )
    ) {
        creation = true;
        command = &command[1..];
        if matches!(command, ["para" | "pra", "mim", ..]) {
            command = &command[2..];
        }
        if matches!(command.first(), Some(&("um" | "uma" | "a" | "o"))) {
            command = &command[1..]
        }
    }
    // Only recover the dictation error with both a clock time and a duration.
    // A normal request to create a link must stay in chat.
    let misheard = creation
        && matches!(command.get(2), Some(&("para" | "pra" | "as" | "a")))
        && matches!(command, ["link" | "linque", "deste" | "desse" | "de", ..])
        && command
            .windows(2)
            .any(|pair| matches!(pair[0], "as" | "a") && clock(pair[1]).is_some())
        && command.windows(3).any(one_week);
    let reminder = match *command.first()? {
        _ if misheard => true,
        "avise" | "avisa" | "lembrete" | "lembre" | "lembra" | "lembrar" | "lembre-me"
        | "lembra-me" => true,
        "tarefa" => false,
        _ => return None,
    };
    let mut offset = w.len() - command.len() + 1 + usize::from(misheard);
    if matches!(&w[offset..], ["para" | "pra", "mim", ..]) {
        offset += 2;
    }
    Some(details(&raw[offset..w.len()], &w[offset..], now, reminder))
}
fn details(raw: &[&str], w: &[&str], now: NaiveDateTime, reminder: bool) -> Parsed {
    let today = now.date();
    let mut day = None;
    let mut time = None;
    let mut repeat = Repeat::Once;
    let mut weekday = false;
    let mut week_duration = false;
    let mut relative = None;
    let mut relative_day = false;
    let mut title = Vec::new();
    let mut i = 0;
    while i < w.len() {
        let word = w[i];
        let get = |n| w.get(i + n).copied().unwrap_or("");
        let mut len = 1;
        if one_week(&w[i..]) {
            week_duration = true;
            len = 3;
        } else if matches!(
            &w[i..],
            ["proxima", "semana", ..] | ["semana", "que", "vem", ..] | ["semana", "proxima", ..]
        ) {
            let days = 7 - i64::from(today.weekday().num_days_from_monday());
            day = Some(today + TimeDelta::days(days));
            len = if get(1) == "que" { 3 } else { 2 };
            if get(len) == "que" && get(len + 1) == "vai" && get(len + 2) == "ter" {
                len += 3;
            }
        } else if matches!(
            &w[i..],
            ["eu", "quero", "criar", "esse" | "este", "lembrete", ..]
        ) {
            len = 5;
        } else if week_duration
            && matches!(
                &w[i..],
                [
                    "eu",
                    "quero",
                    "criar",
                    "esse" | "este",
                    "link",
                    "deste" | "desse",
                    ..
                ]
            )
        {
            len = 6;
        } else if word == "diariamente"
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
            || matches!(word, "daqui" | "para" | "pra")
                && number(get(1)).is_some()
                && matches!(
                    get(2),
                    "minutos" | "minuto" | "segundos" | "segundo" | "min"
                )
            || word == "em"
                && number(get(1)).is_some()
                && matches!(
                    get(2),
                    "minutos"
                        | "minuto"
                        | "horas"
                        | "hora"
                        | "segundos"
                        | "segundo"
                        | "min"
                        | "dia"
                        | "dias"
                )
        {
            let pos = if word == "daqui" && matches!(get(1), "a" | "ha") {
                2
            } else {
                1
            };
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
            if relative.is_some() {
                return Err(HELP);
            }
            if matches!(get(pos + 1), "dia" | "dias") && day.is_none() {
                day = Some(today + TimeDelta::days(n));
                relative_day = true;
            } else {
                relative = Some(now + TimeDelta::seconds(secs));
            }
            len = pos + 2;
        } else if word == "a"
            && get(1) == "manha"
            && day.is_none()
            && (i + 2 == w.len() || (matches!(get(2), "as" | "a") && clock(get(3)).is_some()))
        {
            // O reconhecimento pode separar "amanhã" em "a manhã".
            day = Some(today + TimeDelta::days(1));
            len = 2;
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
            || clock(word).is_some() && matches!(get(1), "hora" | "horas")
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
            matches!(
                *s,
                "essa" | "esta" | "para" | "pra" | "na" | "no" | "dia" | "a" | "as" | "em"
            )
        }) {
            title.pop();
        }
        i += len;
    }
    if week_duration {
        if repeat == Repeat::Weekly {
            return Err("Quer um aviso diário por sete dias ou um aviso semanal?");
        }
        repeat = Repeat::Daily;
    }
    if relative_day && time.is_none() {
        time = Some(now.time());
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
    if week_duration
        && title
            .last()
            .is_some_and(|(_, w)| matches!(*w, "chamado" | "chamada"))
    {
        title.pop();
    }
    if week_duration && title.is_empty() && reminder {
        title.push(("Lembrete", "lembrete"));
    }
    if title.is_empty() {
        return Err("O que devo anotar? Inclua o nome da tarefa ou do lembrete.");
    }
    let name = match title.as_slice() {
        // A speaker can give the recipient before naming the subject.
        [(article, "o" | "a"), (who, _), (_, "o" | "a"), (subject, _)] if week_duration => {
            format!("{subject} para {article} {who}")
        }
        _ => title.into_iter().map(|t| t.0).collect::<Vec<_>>().join(" "),
    };
    Ok(Task {
        title: name,
        day,
        time,
        reminder: reminder || repeat != Repeat::Once,
        until: if week_duration {
            Some(day.ok_or(HELP)? + TimeDelta::days(6))
        } else {
            None
        },
        repeat,
        ..Default::default()
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{Event, Pet, data::Data};
    #[test]
    fn conversational_week() {
        let at = NaiveDate::from_ymd_opt(2026, 12, 29)
            .unwrap()
            .and_hms_opt(11, 0, 0)
            .unwrap();
        let mut task = parse(CAPTURE, at).unwrap().unwrap();
        assert_eq!(task.title, "remédio para o bebê");
        assert!(!task.title.contains("link"));
        let monday = NaiveDate::from_ymd_opt(2027, 1, 4)
            .unwrap()
            .and_hms_opt(8, 0, 0)
            .unwrap();
        for i in 0..7 {
            let due = monday + TimeDelta::days(i);
            assert_eq!(task.due(), Some(due));
            assert!(task.occurs(due.date()));
            task.dismiss(due);
        }
        assert!(task.due().is_none());
        assert!(!task.occurs((monday + TimeDelta::days(7)).date()));
        let task = parse("Crie um lembrete para beber água às 8h por uma semana", at)
            .unwrap()
            .unwrap();
        assert_eq!(task.title, "beber água");
        for duration in ["por sete dias", "durante 7 dias"] {
            let other = parse(&format!("Me lembre de beber água às 8h {duration}"), at)
                .unwrap()
                .unwrap();
            assert_eq!(other.until, task.until);
            assert_eq!(other.repeat, Repeat::Daily);
        }
        assert_eq!(
            task.due(),
            Some(at.date().succ_opt().unwrap().and_hms_opt(8, 0, 0).unwrap())
        );
        assert!(task.upcoming(at + TimeDelta::days(7)).is_none());
        assert!(parse("Você pode criar um link deste documento para mim?", at).is_none());
        assert!(parse("Como criar um lembrete às 8h por uma semana?", at).is_none());
    }
    const CAPTURE: &str = "O que você está? Eu quero saber qual é... Não, quero saber uma coisa. Você pode criar um link deste para mim às oito horas da manhã durante uma semana. Essa próxima semana que vai ter, eu quero criar esse link deste para o bebê. O remédio chamado";
    #[test]
    #[ignore = "Requer um WAV de pedido de lembrete de uma semana em SARA_WEEK_WAV"]
    fn week_audio() {
        let mut wav = hound::WavReader::open(std::env::var("SARA_WEEK_WAV").unwrap()).unwrap();
        let rate = wav.spec().sample_rate;
        let samples = wav.samples::<i16>().map(Result::unwrap).collect();
        let text = super::super::audio::transcribe((samples, rate), &Default::default()).unwrap();
        println!("{text}");
        let task = parse(&text, now()).unwrap().unwrap();
        assert_eq!(task.time, clock("08:00"));
        assert_eq!(task.until, Some(task.day.unwrap() + TimeDelta::days(6)));
        assert!(task.title.contains("plantas"));
    }
    #[test]
    fn weekly_request_from_pet_and_chat() {
        let ctx = egui::Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        app.tx.send(Event::Voice(0, Ok(CAPTURE.into()))).unwrap();
        app.events(&ctx);
        assert_eq!(app.status(), "Lembrete criado!");
        app.full = true;
        app.data.chats[0].draft = CAPTURE.replace("link deste", "lembrete");
        app.submit(&ctx);
        let saved = Data::load().unwrap();
        assert_eq!(saved.tasks.len(), 2);
        for task in saved.tasks {
            assert_eq!(task.time, clock("08:00"));
            assert_eq!(task.day.unwrap().weekday(), chrono::Weekday::Mon);
            assert_eq!(task.until, Some(task.day.unwrap() + TimeDelta::days(6)));
        }
        std::fs::remove_file(Data::path().unwrap()).unwrap();
    }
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
    fn spoken_commands() {
        let now = NaiveDate::from_ymd_opt(2026, 12, 1)
            .unwrap()
            .and_hms_opt(8, 0, 0)
            .unwrap();
        let task = parse(
            "Oi Sara, eu quero que você crie uma tarefa pra mim de comprar pão, por favor.",
            now,
        )
        .unwrap()
        .unwrap();
        assert_eq!(task.title, "comprar pão");
        assert!(!task.reminder);
        let split = parse("Cri uma tarefa para comprar pão à manhã.", now)
            .unwrap()
            .unwrap();
        assert_eq!(split.title, "comprar pão");
        assert_eq!(split.day, now.date().succ_opt());
        let reminder = parse(
            "Sara, faz um lembrete para beber água daqui cinco minutos.",
            now,
        )
        .unwrap()
        .unwrap();
        assert_eq!(reminder.title, "beber água");
        assert_eq!(reminder.due(), Some(now + TimeDelta::minutes(5)));
        assert!(parse("Como criar uma tarefa?", now).is_none());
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
            app.full = i == 1;
            app.tx.send(Event::Voice(0, Ok(input))).unwrap();
            app.events(&ctx);
            assert!(app.data.chats[0].working.is_none());
            assert_eq!(app.data.tasks.len(), i + 1);
            if !app.full {
                assert_eq!(app.status(), "Lembrete criado!");
                assert!(
                    app.until
                        .saturating_duration_since(std::time::Instant::now())
                        .as_secs_f32()
                        <= 5.
                );
                app.until = std::time::Instant::now();
                assert!(app.status().is_empty());
            }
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
#[cfg(test)]
#[test]
#[ignore = "medição local"]
fn medir_agenda() {
    use std::{hint::black_box, time::Instant};
    let at = NaiveDate::from_ymd_opt(2026, 12, 30)
        .unwrap()
        .and_hms_opt(10, 0, 0)
        .unwrap();
    let tasks: Vec<_> = (0..1000)
        .map(|i| Task {
            day: Some(at.date() + TimeDelta::days(i - 900)),
            done: i % 3 == 0,
            ..Default::default()
        })
        .collect();
    for _ in 0..5 {
        let t = Instant::now();
        for _ in 0..10000 {
            for s in [
                "Sara, me lembre de beber água daqui a dez minutos.",
                "Crie uma tarefa para comprar pão amanhã.",
                "Me lembre de caminhar toda terça às 8h",
            ] {
                let _ = black_box(parse(black_box(s), at));
            }
        }
        let p = t.elapsed();
        let t = Instant::now();
        for _ in 0..1000 {
            black_box(calendar_days(black_box(&tasks), at.date()));
        }
        println!("pedidos {:?} calendario {:?}", p, t.elapsed());
    }
}
pub fn calendar_days(tasks: &[Task], start: NaiveDate) -> [bool; 42] {
    let mut days = [false; 42];
    for task in tasks {
        if task.done {
            continue;
        }
        let Some(first) = task.day else { continue };
        let mut offset = (first - start).num_days();
        let end = task.until.map_or(41, |d| (d - start).num_days().min(41));
        if let Some(step) = task.repeat.days() {
            if offset < 0 {
                offset = offset.rem_euclid(step);
            }
            while offset <= end {
                days[offset as usize] = true;
                offset += step;
            }
        } else if (0..=end).contains(&offset) {
            days[offset as usize] = true;
        }
    }
    days
}
#[test]
fn calendar_equivalence() {
    let start = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
    for delta in -50..50 {
        for repeat in [Repeat::Once, Repeat::Daily, Repeat::Weekly] {
            for done in [false, true] {
                for until in [
                    None,
                    Some(start + TimeDelta::days(16)),
                    Some(start - TimeDelta::days(1)),
                ] {
                    let t = Task {
                        day: Some(start + TimeDelta::days(delta)),
                        repeat,
                        done,
                        until,
                        ..Default::default()
                    };
                    let actual = calendar_days(std::slice::from_ref(&t), start);
                    for (i, mark) in actual.iter().enumerate() {
                        assert_eq!(*mark, !done && t.occurs(start + TimeDelta::days(i as i64)));
                    }
                }
            }
        }
    }
}
#[test]
fn relative_days() {
    let at = NaiveDate::from_ymd_opt(2026, 12, 30)
        .unwrap()
        .and_hms_opt(11, 0, 0)
        .unwrap();
    for (phrase, hour) in [("em dois dias", 11), ("daqui a dois dias às 8h", 8)] {
        let task = parse(&format!("Me lembre de comprar pão {phrase}"), at)
            .unwrap()
            .unwrap();
        assert_eq!(task.title, "comprar pão");
        assert_eq!(
            task.due(),
            NaiveDate::from_ymd_opt(2027, 1, 1)
                .unwrap()
                .and_hms_opt(hour, 0, 0)
        );
    }
}

#[test]
fn split_tomorrow_before_time() {
    let at = NaiveDate::from_ymd_opt(2026, 12, 31)
        .unwrap()
        .and_hms_opt(7, 0, 0)
        .unwrap();
    for phrase in [
        "Me lembre de ligar para minha mãe a manhã às 9 horas.",
        "Me lembre de ligar para minha mãe amanhã às nove.",
    ] {
        let t = parse(phrase, at).unwrap().unwrap();
        assert_eq!(t.title, "ligar para minha mãe");
        assert_eq!(
            t.due(),
            NaiveDate::from_ymd_opt(2027, 1, 1)
                .unwrap()
                .and_hms_opt(9, 0, 0)
        );
    }
    let t = parse("Me lembre de reservar a manhã inteira hoje às 9h", at)
        .unwrap()
        .unwrap();
    assert_eq!(t.day, Some(at.date()));
    assert_eq!(t.title, "reservar a manhã inteira");
}
