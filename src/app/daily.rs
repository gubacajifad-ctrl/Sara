use super::{
    agenda::{Repeat, Task},
    data::Data,
};
use chrono::{Datelike, NaiveDate, NaiveDateTime, TimeDelta};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Kind {
    #[default]
    Regular,
    Appointment,
    Alarm,
    Timer,
    Focus,
    Break,
    Habit,
}
impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Regular => "Tarefa",
            Self::Appointment => "Compromisso",
            Self::Alarm => "Alarme",
            Self::Timer => "Temporizador",
            Self::Focus => "Foco",
            Self::Break => "Pausa",
            Self::Habit => "Hábito",
        }
    }
    pub fn countdown(self) -> bool {
        matches!(self, Self::Timer | Self::Focus | Self::Break)
    }
}
#[derive(Default, Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Details {
    pub kind: Kind,
    pub list: String,
    pub priority: u8,
    pub days: Vec<NaiveDate>,
    pub goal: u8,
    pub paused: Option<i64>,
}
#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Note {
    pub text: String,
    pub group: String,
}
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub focus: u32,
    pub rest: u32,
    pub timer: u32,
    pub goal: u8,
    pub city: String,
    pub battery: bool,
    pub threshold: u8,
    pub downloads: bool,
    pub breaks: bool,
    pub interval: u32,
    pub quiet: bool,
    pub chime: bool,
    pub morning: bool,
    pub morning_time: String,
    pub note_group: String,
    pub task_list: String,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            focus: 25,
            rest: 5,
            timer: 10,
            goal: 5,
            city: String::new(),
            battery: false,
            threshold: 20,
            downloads: false,
            breaks: false,
            interval: 50,
            quiet: false,
            chime: true,
            morning: false,
            morning_time: "08:00".into(),
            note_group: "Geral".into(),
            task_list: String::new(),
        }
    }
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Daily {
    pub prefs: Preferences,
    pub notes: Vec<Note>,
    pub watch_start: Option<NaiveDateTime>,
    pub elapsed: i64,
    pub companion: bool,
    pub last_summary: Option<NaiveDate>,
    pub weather: Option<Forecast>,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Forecast {
    pub city: String,
    pub at: NaiveDateTime,
    pub text: String,
}
pub fn duration(secs: i64) -> String {
    let s = secs.max(0);
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}
impl Daily {
    pub fn watch(&self, now: NaiveDateTime) -> i64 {
        self.elapsed
            + self
                .watch_start
                .map_or(0, |at| (now - at).num_seconds().max(0))
    }
    pub fn weather(&self, now: NaiveDateTime) -> Option<&str> {
        self.weather
            .as_ref()
            .filter(|f| {
                f.city == self.prefs.city
                    && f.at.date() == now.date()
                    && (now - f.at).num_minutes() < 180
            })
            .map(|f| f.text.as_str())
    }
}
impl Task {
    pub fn set_deadline(&mut self, at: NaiveDateTime) {
        self.day = Some(at.date());
        self.time = Some(at.time());
        self.extra.paused = None;
        self.seen = false;
    }
    pub fn remaining(&self, now: NaiveDateTime) -> i64 {
        self.extra
            .paused
            .or_else(|| {
                self.due()
                    .map(|at| (at - now).num_milliseconds().saturating_add(999).max(0) / 1000)
            })
            .unwrap_or(0)
    }
    pub fn pause_resume(&mut self, now: NaiveDateTime) {
        if let Some(s) = self.extra.paused {
            self.set_deadline(now + TimeDelta::seconds(s));
        } else if self.remaining(now) > 0 {
            self.extra.paused = Some(self.remaining(now));
        }
    }
    pub fn mark_today(&mut self, today: NaiveDate) {
        if self.extra.days.contains(&today) {
            self.extra.days.retain(|d| *d != today);
        } else {
            self.extra.days.push(today);
            if self.day.is_some_and(|d| d <= today) && self.repeat == Repeat::Daily {
                self.day = today.succ_opt();
            }
        }
    }
    pub fn progress(&self, day: NaiveDate) -> String {
        let monday = day - TimeDelta::days(day.weekday().num_days_from_monday().into());
        let count = self
            .extra
            .days
            .iter()
            .filter(|&&d| d >= monday && d <= day)
            .count();
        format!("{count}/{} dias nesta semana", self.extra.goal.max(1))
    }
}
impl Data {
    pub fn countdown(&mut self, kind: Kind, seconds: i64, now: NaiveDateTime) -> String {
        if !(1..=604800).contains(&seconds) {
            return "Use um tempo de um segundo a sete dias.".into();
        }
        if matches!(kind, Kind::Focus | Kind::Break)
            && self
                .tasks
                .iter()
                .any(|t| matches!(t.extra.kind, Kind::Focus | Kind::Break) && !t.done && !t.seen)
        {
            return "Já há um Pomodoro em andamento.".into();
        }
        let mut task = Task {
            title: match kind {
                Kind::Focus => "Foco concluído. Hora da pausa!",
                Kind::Break => "Pausa concluída. Vamos retomar?",
                _ => "Tempo esgotado!",
            }
            .into(),
            reminder: true,
            ..Default::default()
        };
        task.extra.kind = kind;
        task.set_deadline(now + TimeDelta::seconds(seconds));
        self.tasks.push(task);
        format!("{} • {}", kind.label(), duration(seconds))
    }
    pub fn acknowledge_task(&mut self, i: usize, now: NaiveDateTime) {
        let task = &mut self.tasks[i];
        let kind = task.extra.kind;
        if kind == Kind::Focus {
            task.extra.kind = Kind::Break;
            task.title = "Pausa concluída. Vamos retomar?".into();
            task.set_deadline(now + TimeDelta::minutes(self.daily.prefs.rest.into()));
        } else {
            task.dismiss(now);
            if kind.countdown() {
                task.done = true;
            }
        }
    }
    pub fn summary(&self, now: NaiveDateTime) -> String {
        let today = now.date();
        let mut events = Vec::new();
        let mut pending = Vec::new();
        for task in self
            .tasks
            .iter()
            .filter(|t| !t.done && !t.extra.kind.countdown())
        {
            if task.occurs(today) && !task.seen {
                events.push(format!(
                    "{}  {}",
                    task.time
                        .map(|t| t.format("%H:%M").to_string())
                        .unwrap_or_else(|| "Dia todo".into()),
                    task.title
                ));
            }
            if !task.reminder && task.extra.kind == Kind::Regular {
                pending.push(format!(
                    "{}{}",
                    if task.extra.priority == 2 { "! " } else { "" },
                    task.title
                ));
            }
        }
        events.sort();
        pending.sort();
        let section = |items: Vec<String>| {
            if items.is_empty() {
                "Nenhum item".into()
            } else {
                items.join("\n")
            }
        };
        let weather =
            self.daily
                .weather(now)
                .unwrap_or(if self.daily.prefs.city.trim().is_empty() {
                    "Defina sua cidade em Configurações › Dia a dia."
                } else {
                    "Previsão indisponível."
                });
        format!(
            "Hoje • {}\n{}\n\nPendentes\n{}\n\nTempo • {weather}",
            today.format("%d/%m"),
            section(events),
            section(pending)
        )
    }
}
