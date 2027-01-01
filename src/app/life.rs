use super::{
    Pet,
    daily::Kind,
    data::Data,
    dialogue::{Scene, Style},
    ui::motion::Act,
};
use chrono::Local;
use serde::{Deserialize, Serialize};

pub const NAMES: [&str; 8] = [
    "Cama",
    "Estante",
    "Samambaia",
    "Bola",
    "Telescópio",
    "Piano",
    "Chá",
    "Fliperama",
];
pub const USES: [&str; 16] = [
    "Descansar",
    "Dormir",
    "Ler um livro",
    "Procurar histórias",
    "Cheirar as folhas",
    "Regar a planta",
    "Rolar a bola",
    "Pular com a bola",
    "Observar o céu",
    "Buscar estrelas",
    "Tocar uma tecla",
    "Improvisar",
    "Tomar chá",
    "Sentir o aroma",
    "Jogar uma partida",
    "Bater o recorde",
];
pub const ACTIONS: [Act; 16] = [
    Act::Stretch,
    Act::Sleep,
    Act::Gaze,
    Act::Stretch,
    Act::Gaze,
    Act::Pet,
    Act::Stretch,
    Act::Jump,
    Act::Gaze,
    Act::Pet,
    Act::Gaze,
    Act::Jump,
    Act::Pet,
    Act::Gaze,
    Act::Gaze,
    Act::Jump,
];
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Den {
    pub owned: [bool; 8],
    pub layout: [Option<[f32; 2]>; 16],
    pub fox: [f32; 2],
    pub records: [u32; 4],
    pub theme: usize,
    pub energy: i16,
    pub mood: i16,
    pub curiosity: i16,
    pub autonomy: bool,
    pub learn: bool,
    pub journal: Vec<String>,
    pub last: Option<usize>,
    pub visits: [u16; 16],
    pub likes: [i8; 16],
    pub habits: [[u8; 16]; 4],
    pub last_time: i64,
    pub lit: bool,
    pub rated: bool,
    pub when: usize,
    pub gesture: Option<usize>,
    pub garland: bool,
    pub pairs: [[u8; 16]; 16],
    pub last_use: i64,
    pub previous: Option<usize>,
}
impl Default for Den {
    fn default() -> Self {
        Self {
            owned: [true, true, true, true, false, false, false, false],
            layout: [None; 16],
            fox: [200., 138.],
            records: [0; 4],
            theme: 0,
            energy: 78,
            mood: 70,
            curiosity: 68,
            autonomy: true,
            learn: true,
            journal: vec![],
            last: None,
            visits: [0; 16],
            likes: [0; 16],
            habits: [[0; 16]; 4],
            last_time: 0,
            lit: true,
            rated: false,
            when: 0,
            gesture: None,
            garland: false,
            pairs: [[0; 16]; 16],
            previous: None,
            last_use: 0,
        }
    }
}
pub fn period(hour: u32) -> usize {
    match hour {
        6..=11 => 0,
        12..=17 => 1,
        18..=21 => 2,
        _ => 3,
    }
}
impl Den {
    pub fn validate(&mut self) {
        for point in self
            .layout
            .iter_mut()
            .flatten()
            .chain(std::iter::once(&mut self.fox))
        {
            point[0] = point[0].clamp(12., 388.);
            point[1] = point[1].clamp(24., 185.);
        }
        self.theme %= 3;
        self.when %= 4;
        self.previous = self.previous.filter(|&i| i < 16);
        self.energy = self.energy.clamp(0, 100);
        self.curiosity = self.curiosity.clamp(0, 100);
        self.mood = self.mood.clamp(0, 100);
        self.gesture = self.gesture.filter(|&i| i < 16);
        self.last = self.last.filter(|&i| i < 16 && self.owned[i / 2]);
        self.owned[0] = true;
    }
    pub fn note(&mut self, event: String) {
        self.journal.insert(
            0,
            format!("{}   {}", Local::now().format("%d/%m  %H:%M"), event),
        );
        self.journal.truncate(32);
    }
    pub fn gift(&mut self, id: usize) {
        if self.owned[id] {
            return;
        }
        self.owned[id] = true;
        self.mood = (self.mood + 9).min(100);
        self.note(format!("Presente recebido • {}", NAMES[id]));
    }
    pub fn favorite(&self) -> Option<usize> {
        (0..16)
            .filter(|&a| self.owned[a / 2] && self.visits[a] > 0 && self.likes[a] >= 0)
            .max_by_key(|&a| self.likes[a] as i32 * 8 + self.visits[a].min(30) as i32)
    }
    pub fn context(&self) -> String {
        let items: Vec<_> = NAMES
            .iter()
            .enumerate()
            .filter(|(i, _)| self.layout[*i].is_some())
            .map(|(_, v)| *v)
            .collect();
        format!(
            "\nNa simulação local da Toca há {}. Última atividade registrada: {}. Preferência observada: {}. Use só se pertinente e sem alegar experiências humanas.",
            if items.is_empty() {
                "apenas a Fox".into()
            } else {
                items.join(", ")
            },
            self.last.map_or("nenhuma", |i| USES[i]),
            self.favorite().map_or("ainda indefinida", |i| USES[i])
        )
    }
    pub fn recover(&mut self, now: i64) {
        if self.last_time > 0 {
            let minutes = now.saturating_sub(self.last_time).clamp(0, 86400) / 60;
            self.energy = (self.energy + (minutes / 4) as i16).min(100);
            self.curiosity = (self.curiosity + (minutes / 6) as i16).min(100);
            if minutes >= 60 {
                self.mood = (self.mood + 65) / 2;
            }
        }
        self.last_time = now;
    }
    pub fn experience(&mut self, a: usize, period: usize, manual: bool, desktop: bool) {
        if desktop {
            self.gesture = Some(a);
            self.mood = (self.mood + 1).min(100);
            self.note(format!(
                "Na área de trabalho • {}",
                match ACTIONS[a] {
                    Act::Stretch => "Espreguiçou-se",
                    Act::Gaze => "Olhou ao redor",
                    Act::Pet => "Ficou contente",
                    _ => "Descansou",
                }
            ));
            return;
        }
        // Only linked, recent choices by the user teach a transition.
        let now = Local::now().timestamp();
        self.previous = self
            .last
            .filter(|_| self.learn && (0..=600).contains(&(now.saturating_sub(self.last_use))));
        if manual
            && let Some(i) = self.previous
            && i != a
        {
            let row = &mut self.pairs[i];
            if row[a] >= 12 {
                for n in row.iter_mut() {
                    *n /= 2;
                }
            }
            row[a] += 2;
        }
        self.last_use = now;
        self.when = period;
        self.last = Some(a);
        self.rated = false;
        let tired = self.energy < 30;
        self.energy = (self.energy
            + match a {
                0 => 13,
                1 => 28,
                12 | 13 => 5,
                6 | 7 | 11 | 14 | 15 => -12,
                _ => -4,
            })
        .clamp(0, 100);
        self.mood = (self.mood
            + if tired && a > 1 {
                -6
            } else if manual {
                6
            } else {
                2
            })
        .clamp(0, 100);
        self.curiosity =
            (self.curiosity + if matches!(a, 2..=5 | 8 | 9) { -12 } else { 6 }).clamp(0, 100);
        if self.learn {
            self.visits[a] = self.visits[a].saturating_add(1);
            let row = &mut self.habits[period];
            if row[a] >= 16 {
                for n in row.iter_mut() {
                    *n /= 2;
                }
            }
            row[a] += if manual { 3 } else { 1 };
            let delta = if tired && a > 1 {
                -1
            } else if manual || self.visits[a] % 3 == 0 {
                1
            } else {
                0
            };
            self.likes[a] = (self.likes[a] + delta).clamp(-10, 10);
        }
        self.note(format!("{} • {}", NAMES[a / 2], USES[a]));
    }
    pub fn rate(&mut self, good: bool) {
        if self.rated || !self.learn {
            return;
        }
        if let Some(a) = self.last {
            self.likes[a] = (self.likes[a] + if good { 3 } else { -5 }).clamp(-10, 10);
            if !good {
                self.habits[self.when][a] = self.habits[self.when][a].saturating_sub(3);
            }
            if let Some(i) = self.previous.filter(|&i| i < 16) {
                let n = &mut self.pairs[i][a];
                *n = if good {
                    n.saturating_add(2).min(16)
                } else {
                    n.saturating_sub(4)
                };
            }
            self.rated = true;
        }
    }
}
impl Data {
    pub fn choice(&self, hour: u32, roll: u64, desktop: bool) -> Option<usize> {
        let d = &self.den;
        let block = period(hour);
        let persona = self.persona.to_lowercase();
        let profile = &self.profile;
        let calm = persona.contains("tranquila")
            || persona.contains("calma")
            || profile.enabled
                && (profile.priority == 5 || profile.style(Scene::Choice) == Style::Listen);
        let curious = persona.contains("curiosa") || profile.enabled && profile.priority == 4;
        let playful = persona.contains("brincalhona") || persona.contains("divertida");
        let mut weights = [0u64; 16];
        let recent = d
            .last
            .filter(|_| (0..=600).contains(&(Local::now().timestamp().saturating_sub(d.last_use))));
        for a in 0..16 {
            let act = ACTIONS[a];
            if (!desktop && d.layout[a / 2].is_none())
                || !d.owned[a / 2]
                || !self.animation.enabled(act)
                || (!desktop && d.last == Some(a))
            {
                continue;
            }
            if desktop
                && (matches!(act, Act::Jump | Act::Sleep)
                    || d.gesture.is_some_and(|i| ACTIONS[i] == act))
            {
                continue;
            }
            let rest = matches!(a, 0 | 1 | 12 | 13);
            let play = matches!(a, 6 | 7 | 10 | 11 | 14 | 15);
            let mut score = 10i32;
            if rest {
                score += (100 - d.energy) as i32 / 3 + if calm { 15 } else { 0 };
                if block == 3 {
                    score += 40;
                }
            } else if play {
                if d.energy < 22 || block == 3 {
                    continue;
                }
                score += (d.mood + d.energy - 100) as i32 / 4 + if playful { 18 } else { 0 };
            } else {
                score += d.curiosity as i32 / 4 + if curious { 15 } else { 0 };
            }
            if profile.enabled && profile.recall {
                let key = match a / 2 {
                    0 => "descans",
                    1 => "livr",
                    2 => "plant",
                    3 => "bola",
                    4 => "astronom",
                    5 => "músic",
                    6 => "chá",
                    _ => "jog",
                };
                if profile
                    .topics
                    .iter()
                    .take(128)
                    .any(|t| t.to_lowercase().contains(key))
                {
                    score += 18;
                }
            }
            if d.learn {
                score += d.likes[a] as i32 * 4 + d.habits[block][a] as i32 * 2;
                if let Some(last) = recent {
                    score += d.pairs[last][a] as i32 * 5;
                }
                if d.visits[a] == 0 {
                    score += d.curiosity as i32 / 3;
                }
            }
            if d.last.is_some_and(|v| v / 2 == a / 2) {
                score /= 4;
            }
            weights[a] = score.max(1) as u64;
        }
        let mut ticket = roll.checked_rem(weights.iter().sum())?;
        for (i, w) in weights.into_iter().enumerate() {
            if ticket < w {
                return Some(i);
            }
            ticket -= w;
        }
        None
    }
}
impl Pet {
    pub(super) fn quiet_life(&self) -> bool {
        self.data.daily.companion
            || self.data.daily.prefs.quiet
            || self.alert.is_some()
            || self.mic.is_some()
            || self
                .data
                .tasks
                .iter()
                .any(|t| !t.done && !t.seen && matches!(t.extra.kind, Kind::Focus | Kind::Break))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn choices_and_habits() {
        let mut data = Data::default();
        data.den.owned = [true; 8];
        data.den.layout = [Some([145., 106.]); 16];
        data.den.energy = 10;
        for i in 0..512 {
            let a = data.choice(23, i, false).unwrap();
            assert!(!matches!(a, 6 | 7 | 10 | 11 | 14 | 15));
        }
        data.den.energy = 85;
        let count = |data: &Data| {
            (0..4096)
                .filter(|&r| data.choice(11, r, false) == Some(2))
                .count()
        };
        let base = count(&data);
        data.profile.enabled = true;
        data.profile.recall = true;
        data.profile.topics.push("livros de aventura".into());
        assert!(count(&data) > base);
        for _ in 0..5 {
            data.den.experience(2, 0, true, false);
        }
        data.den.experience(7, 0, true, false);
        assert!(count(&data) > base);
        data.den.rate(false);
        let score = data.den.likes[7];
        data.den.rate(false);
        assert_eq!(score, data.den.likes[7]);
        assert_eq!(data.den.favorite(), Some(2));
        let visits = data.den.visits;
        data.den.learn = false;
        data.den.experience(4, 1, false, false);
        assert_eq!(visits, data.den.visits);
        let last = data.den.last;
        data.den.experience(2, 0, false, true);
        assert_eq!(last, data.den.last);
        data.animation.frequency = 0;
        assert_eq!(data.choice(12, 42, false), None);
    }
    #[test]
    fn learned_pairs_are_contextual() {
        let mut d = Den::default();
        for _ in 0..3 {
            d.experience(2, 0, true, false);
            d.experience(4, 0, true, false);
        }
        assert!(d.pairs[2][4] >= 6);
        let before = d.pairs[2][4];
        d.rate(false);
        assert!(d.pairs[2][4] < before);
        d.last_use = 0;
        d.experience(7, 0, true, false);
        assert_eq!(d.pairs[4][7], 0);
    }
    #[test]
    fn save_and_recall() {
        let mut data = Data::default();
        data.den.gift(5);
        data.den.layout[5] = Some([72.25, 125.]);
        data.den.theme = 2;
        data.den.experience(10, 1, true, false);
        data.save().unwrap();
        let mut data = Data::load().unwrap();
        std::fs::remove_file(Data::path().unwrap()).unwrap();
        assert_eq!(data.den.layout[5], Some([72.25, 125.]));
        assert_eq!(data.den.theme, 2);
        assert_eq!(data.den.journal.len(), 2);
        data.chats = vec![Default::default()];
        data.chats[0].messages.push(super::super::data::Message {
            mine: true,
            text: "O que tem na sua toca?".into(),
        });
        data.profile.enabled = true;
        data.profile.recall = true;
        assert!(data.conversation_prompt(0).contains("Piano"));
        data.profile.recall = false;
        assert!(!data.conversation_prompt(0).contains("Piano"));
    }
}
