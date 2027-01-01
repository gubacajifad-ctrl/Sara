//! Preferences describe ways of talking, never inferred personality traits.
use super::{commands::fold, data::Data};
use serde::{Deserialize, Serialize};

pub const PERSONA: &str = "Sou a Sara, uma raposinha virtual curiosa, atenta e bem-humorada. Converso em português brasileiro, com frases naturais, no ritmo de quem fala comigo. Uso humor leve quando cabe e deixo as brincadeiras de lado quando algo dói. Em um desabafo, começo pelo detalhe que importa e dou espaço, sem transformar a conversa numa entrevista. Celebro conquistas perguntando pelo momento marcante. Em dúvidas, penso junto, sem decidir pela pessoa. Em tarefas, vou direto ao que foi pedido.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Style {
    #[default]
    Auto,
    Listen,
    Think,
    Plan,
}
pub const STYLES: [Style; 4] = [Style::Auto, Style::Listen, Style::Think, Style::Plan];
impl Style {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Automático",
            Self::Listen => "Só escutar",
            Self::Think => "Pensar junto",
            Self::Plan => "Próximo passo",
        }
    }
    fn rule(self) -> &'static str {
        match self {
            Self::Auto => "Acompanhe o pedido atual. Num desabafo ambíguo, escute primeiro.",
            Self::Listen => {
                "Escute sem pressa. Reflita um detalhe concreto nas suas palavras, sem adivinhar sentimentos. Não dê conselhos sem pedido. Se couber, faça uma pergunta aberta e aceite o silêncio."
            }
            Self::Think => {
                "Pense junto. Separe os fatos das interpretações, pergunte o que mais importa e examine uma alternativa com respeito. Não decida pela pessoa."
            }
            Self::Plan => {
                "Ajude a escolher um passo pequeno e viável que respeite as prioridades e limitações da pessoa. Não execute nem prometa ações."
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Hard,
    Choice,
    Win,
}
pub const SCENES: [Scene; 3] = [Scene::Hard, Scene::Choice, Scene::Win];
impl Scene {
    pub fn label(self) -> &'static str {
        match self {
            Self::Hard => "Dia difícil",
            Self::Choice => "Decisão",
            Self::Win => "Conquista",
        }
    }
    fn typical(self) -> Style {
        match self {
            Self::Choice => Style::Think,
            _ => Style::Listen,
        }
    }
    fn opening(self, style: Style) -> &'static str {
        match (self, style) {
            (Self::Hard, Style::Think) => {
                "O que aconteceu e o que você ainda está tentando entender?"
            }
            (Self::Hard, Style::Plan) => {
                "Qual parte do dia você gostaria de deixar um pouco mais leve agora?"
            }
            (Self::Hard, _) => "Pode contar no seu ritmo. O que mais pesou hoje?",
            (Self::Choice, Style::Listen) => {
                "Pode falar da dúvida sem precisar decidir agora. O que está em jogo para você?"
            }
            (Self::Choice, Style::Plan) => {
                "Que informação pequena você poderia buscar antes de decidir?"
            }
            (Self::Choice, _) => {
                "Quais opções você está considerando? Podemos começar pelo que você quer preservar."
            }
            (Self::Win, Style::Plan) => {
                "Que boa notícia! Quer aproveitar o momento para escolher um próximo passo ou só comemorar?"
            }
            (Self::Win, Style::Think) => {
                "Que bom! O que você fez dessa vez que gostaria de repetir?"
            }
            (Self::Win, _) => {
                "Que bom! Conta como foi a hora em que você percebeu que tinha conseguido."
            }
        }
    }
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub enabled: bool,
    pub nickname: String,
    pub priority: usize,
    pub ritual: String,
    pub topics: Vec<String>,
    pub timeline: Vec<super::recall::Period>,
    pub reflection: bool,
    pub automatic: bool,
    pub recall: bool,
    pub links: Vec<(usize, usize)>,
    // Rows are situations and columns are possible responses. No event history.
    votes: [[i8; 3]; 3],
    pub preferred: [Style; 3],
}
pub const VALUES: [&str; 6] = [
    "Perguntar na hora",
    "Autonomia",
    "Vínculos pessoais",
    "Estabilidade",
    "Aprendizado",
    "Descanso",
];
impl Profile {
    pub fn style(&self, scene: Scene) -> Style {
        if !self.enabled {
            return scene.typical();
        }
        let fixed = self.preferred[scene as usize];
        if fixed != Style::Auto {
            return fixed;
        }
        let row = self.votes[scene as usize];
        let mut best = scene.typical();
        for &s in &STYLES[1..] {
            if row[s as usize - 1] > row[best as usize - 1] {
                best = s;
            }
        }
        best
    }
    pub fn scores(&self, scene: Scene) -> [i8; 3] {
        self.votes[scene as usize]
    }
    pub fn reset(&mut self, scene: Scene) {
        self.votes[scene as usize] = [0; 3];
        self.preferred[scene as usize] = Style::Auto;
    }
    fn vote(&mut self, scene: Scene, style: Style, helpful: bool) {
        if !self.enabled || style == Style::Auto {
            return;
        }
        let row = &mut self.votes[scene as usize];
        for (i, v) in row.iter_mut().enumerate() {
            let prior = (*v).clamp(-6, 6);
            *v = if i + 1 == style as usize {
                (prior + if helpful { 2 } else { -2 }).clamp(-6, 6)
            } else {
                prior - prior.signum()
            };
        }
    }
    pub fn toggle_link(&mut self, a: usize, b: usize) {
        if a == b || a.max(b) >= self.topics.len() {
            return;
        }
        let edge = (a.min(b), a.max(b));
        if self.links.contains(&edge) {
            self.links.retain(|e| *e != edge)
        } else {
            self.links.push(edge)
        }
    }
    pub fn remove_topic(&mut self, i: usize) {
        self.topics.remove(i);
        if i < self.timeline.len() {
            self.timeline.remove(i);
        }
        self.links.retain_mut(|(a, b)| {
            if *a == i || *b == i {
                return false;
            }
            if *a > i {
                *a -= 1
            }
            if *b > i {
                *b -= 1
            }
            true
        });
    }
    pub fn remember(&mut self, topic: &str) -> &'static str {
        let topic = topic.trim();
        if !self.enabled {
            return "Ative o perfil em Configurações › Memória antes de guardar assuntos.";
        }
        if topic.is_empty() || topic.chars().count() > 120 || topic.chars().any(char::is_control) {
            return "Escreva um assunto em uma linha de até 120 caracteres.";
        }
        if self
            .topics
            .iter()
            .enumerate()
            .any(|(i, t)| !self.expired(i) && t.eq_ignore_ascii_case(topic))
        {
            return "Esse assunto já está guardado.";
        }
        self.record_period(topic);
        self.topics.push(topic.into());
        "Assunto guardado neste computador. Use Conversa › Retomar para revisar antes de enviar."
    }
}
#[derive(Default)]
pub struct Session {
    pub mode: Style,
    pub scene: Option<Scene>,
    pub pending: Option<(Scene, Style)>,
    pub feedback: Option<(Scene, Style)>,
}
impl Session {
    pub fn change(&mut self, style: Style) {
        self.mode = style;
        self.feedback = None;
    }
    pub fn rate(&mut self, profile: &mut Profile, ok: bool) -> bool {
        if !profile.enabled {
            return false;
        }
        let Some((scene, style)) = self.feedback.take() else {
            return false;
        };
        profile.vote(scene, style, ok);
        true
    }
    pub fn open(&mut self, p: &Profile, scene: Scene) -> &'static str {
        self.scene = Some(scene);
        let style = if self.mode == Style::Auto {
            p.style(scene)
        } else {
            self.mode
        };
        self.feedback = p.enabled.then_some((scene, style));
        scene.opening(style)
    }
}
pub enum Control<'a> {
    Style(Style),
    Start(Scene),
    Vote(bool),
    Topic(&'a str),
    Hug,
    Bye,
}
pub fn control(text: &str) -> Option<Control<'_>> {
    let raw = text.trim().trim_end_matches(['.', '!', '?']).trim();
    let raw = if let Some((first, rest)) = raw.split_once(' ')
        && first.trim_end_matches(',').eq_ignore_ascii_case("sara")
    {
        rest.trim()
    } else {
        raw
    };

    for prefix in [
        "guarde este assunto",
        "guarde esse assunto",
        "guardar assunto",
    ] {
        if let Some(start) = raw.get(..prefix.len())
            && start.eq_ignore_ascii_case(prefix)
        {
            let tail = &raw[prefix.len()..];
            if tail.is_empty() || tail.starts_with(':') || tail.starts_with(char::is_whitespace) {
                return Some(Control::Topic(tail.trim_start_matches([':', ' '])));
            }
        }
    }
    if text.len() > 128 || text.contains(['\n', '\r']) {
        return None;
    }
    let key = fold(raw);
    Some(match key.as_str() {
        "so me escute" | "so quero desabafar" | "quero desabafar" | "so me ouca"
        | "modo escuta" => Control::Style(Style::Listen),
        "vamos pensar juntos" | "vamos pensar junto" | "pense comigo" | "quero pensar junto" => {
            Control::Style(Style::Think)
        }
        "vamos montar um plano" | "vamos planejar" | "modo plano" => Control::Style(Style::Plan),
        "modo normal" | "modo automatico" | "voltar ao automatico" => Control::Style(Style::Auto),
        "tive um dia dificil" | "hoje foi dificil" | "meu dia foi dificil" => {
            Control::Start(Scene::Hard)
        }
        "estou em duvida" | "preciso tomar uma decisao" => Control::Start(Scene::Choice),
        "tenho uma boa noticia" | "quero comemorar" => Control::Start(Scene::Win),
        "isso me ajudou" | "isso ajudou" => Control::Vote(true),
        "isso nao me ajudou" | "isso nao ajudou" => Control::Vote(false),
        "me da um abraco" | "quero um abraco" | "um cafune" => Control::Hug,
        "tchau" | "ate logo" | "ate mais" | "ate amanha" => Control::Bye,
        _ => return None,
    })
}
impl Data {
    pub fn conversation_prompt(&mut self, id: usize) -> String {
        let mut prompt = self.prompt();
        let chat = &mut self.chats[id];
        let input = chat.messages.last().map_or("", |m| m.text.as_str());
        let query = fold(
            input
                .split_once("\n\nArquivo • ")
                .map_or(input, |v| v.0)
                .trim(),
        );
        let query = query
            .strip_prefix("sara, ")
            .or_else(|| query.strip_prefix("sara "))
            .unwrap_or(&query);
        if self.profile.enabled
            && self.profile.recall
            && [
                "toca",
                "seu brinquedo",
                "seu presente",
                "seus hábitos",
                "seu objeto favorito",
            ]
            .iter()
            .any(|term| query.contains(term))
        {
            prompt.push_str(&self.den.context());
        }
        let s = &mut chat.dialogue;
        let has = |options: &[&str]| options.iter().any(|p| query.starts_with(p));
        let personal = query.strip_prefix("eu ").unwrap_or(query);
        let scene = if [
            "to meio pra baixo",
            "to pra baixo",
            "estou pra baixo",
            "estou meio pra baixo",
            "to triste",
            "to mal",
            "estou triste",
            "me declarei",
            "levei um fora",
            "to em crise existencial",
        ]
        .iter()
        .any(|p| {
            personal
                .strip_prefix(p)
                .is_some_and(|tail| !tail.starts_with(char::is_alphabetic))
        }) || has(&[
            "tive um dia dificil",
            "hoje foi dificil",
            "quero desabafar",
            "estou triste",
            "estou cansad",
        ]) {
            Some(Scene::Hard)
        } else if has(&[
            "estou em duvida",
            "preciso decidir",
            "nao sei se ",
            "preciso tomar uma decisao",
        ]) {
            Some(Scene::Choice)
        } else if has(&[
            "quero comemorar",
            "tenho uma boa noticia",
            "hoje consegui ",
            "finalmente consegui ",
        ]) {
            Some(Scene::Win)
        } else {
            s.scene.take()
        };
        s.scene = None;
        let style = if has(&[
            "so me escute",
            "so quero desabafar",
            "quero desabafar",
            "sem conselhos",
        ]) {
            Style::Listen
        } else if has(&["me ajude a planejar", "quero um plano", "me de um plano"]) {
            Style::Plan
        } else if has(&["me ajude a pensar", "pense comigo"]) {
            Style::Think
        } else if s.mode != Style::Auto {
            s.mode
        } else {
            scene.map_or(Style::Auto, |c| self.profile.style(c))
        };
        s.pending = scene.filter(|_| self.profile.enabled).map(|c| (c, style));
        prompt.push_str("\nVocê é uma assistente virtual. Respeite a autonomia, os limites e as despedidas. Se perguntarem sobre sua natureza, seja transparente. Não invente vivências nem interrompa desabafos com avisos sobre ser IA. Nunca peça exclusividade, provoque culpa ou substitua relações humanas. Acolha emoções sem concordar automaticamente com conclusões. Evite diagnósticos, rótulos psicológicos e elogios vazios. Em perigo imediato, priorize segurança e apoio humano. Em pedidos práticos, responda diretamente. O pedido atual prevalece sobre preferências de estilo.\nNas conversas pessoais, ");
        prompt.push_str(style.rule());
        if scene == Some(Scene::Hard) && style == Style::Listen {
            prompt.push_str("\nComece sem saudação, em duas ou três frases. Se alguém recebeu um não depois de se declarar, reconheça o esforço de falar e respeite a recusa. Não recite a mensagem, não use listas, menus, conselhos automáticos ou frases de atendimento. Faça no máximo uma pergunta ligada ao relato, se ajudar. Respeite recusas. Se houver risco imediato, priorize segurança.");
        }
        if scene == Some(Scene::Choice)
            && self.profile.enabled
            && self.profile.priority > 0
            && let Some(priority) = VALUES.get(self.profile.priority)
        {
            prompt.push_str(" Para decisões, a pessoa indicou como prioridade ");
            prompt.push_str(priority);
            prompt.push_str(". Confira se esse critério vale aqui. Não o use para pressionar ou decidir por ela.");
        }
        if scene == Some(Scene::Win) {
            prompt.push_str(
                " Se for uma conquista, reconheça algo específico antes de sugerir outra meta.",
            );
        }
        prompt
    }
}

impl super::Pet {
    pub(super) fn talk_control(&mut self, id: usize, control: Control<'_>) {
        use super::Act;
        let chat = &mut self.data.chats[id].dialogue;
        let profile = &mut self.data.profile;
        let mut show = false;
        let mut gesture = false;
        let reply = match control {
            Control::Style(style) => {
                chat.change(style);
                if style == Style::Auto {
                    chat.scene = None;
                }
                match style {
                    Style::Auto => "Voltei ao modo automático nesta conversa.",
                    Style::Listen => {
                        "Vou ouvir sem oferecer soluções. Pode começar por onde quiser."
                    }
                    Style::Think => "Vamos pensar juntos. Qual é a parte que ainda não está clara?",
                    Style::Plan => "Vamos por partes. Qual resultado faria diferença para você?",
                }
            }
            Control::Vote(ok) => {
                if !chat.rate(profile, ok) {
                    return;
                }
                if ok {
                    "Preferência atualizada. Você pode conferir em Memória."
                } else {
                    "Vou ajustar essa preferência. Escolha outro jeito em Conversa, se quiser."
                }
            }
            Control::Topic(text) => profile.remember(text),
            Control::Start(scene) => {
                show = true;
                gesture = scene == Scene::Win;
                chat.open(profile, scene)
            }
            Control::Hug => {
                chat.feedback = None;
                gesture = true;
                show = true;
                "Um abraço virtual. Podemos ficar aqui um pouco, sem precisar explicar nada."
            }
            Control::Bye => {
                *chat = Session::default();
                show = true;
                "Até mais. Cuide-se!"
            }
        };
        if gesture
            && self.data.animation.enabled(Act::Pet)
            && !self.data.daily.companion
            && !self.fox.sleeping()
        {
            self.fox.react(Act::Pet);
            self.cuddle = Some(std::time::Instant::now());
        }
        self.notify(reply);
        if show {
            self.add(id, false, reply.into());
        } else {
            self.save();
        }
    }
    pub(super) fn clear_profile(&mut self) {
        self.data.profile = Profile::default();
        for chat in &mut self.data.chats {
            chat.dialogue = Session::default();
        }
        self.topic_draft.clear();
        self.erase_profile = false;
        self.notify("Perfil apagado. O histórico de conversas foi mantido.");
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{
        Event, Pet,
        data::{Chat, Message},
    };
    use egui::Context;

    fn ask(d: &mut Data, text: &str) -> String {
        d.chats[0].messages.push(Message {
            mine: true,
            text: text.into(),
        });
        d.conversation_prompt(0)
    }
    #[test]
    fn old_profiles_opt_in_and_no_attachment_learning() {
        let mut value = serde_json::to_value(Data::default()).unwrap();
        value.as_object_mut().unwrap().remove("profile");
        let mut d: Data = serde_json::from_value(value).unwrap();
        assert!(!d.profile.enabled);
        d.adapt_to("Crie um lembrete para procurar exemplos");
        d.adapt_to("Detalhe\n\nArquivo • exemplo.txt\nsem exemplos");
        assert_eq!(d.scores, [0, 0]);
        assert!(control("guarde este assunto: trecho\n\nArquivo • nota\nabc").is_some());
        assert!(control("Tchau, e pesquise isso").is_none());
        d.profile.vote(Scene::Hard, Style::Think, true);
        assert_eq!(d.profile.scores(Scene::Hard), [0; 3]);
    }
    #[test]
    fn feedback_is_scoped_correctable_and_bounded() {
        let mut p = Profile {
            enabled: true,
            ..Default::default()
        };
        let mut chat = Session::default();
        assert_eq!(
            chat.open(&p, Scene::Hard),
            Scene::Hard.opening(Style::Listen)
        );
        assert!(chat.rate(&mut p, false));
        assert!(!chat.rate(&mut p, false));
        assert_ne!(p.style(Scene::Hard), Style::Listen);
        assert_eq!(p.style(Scene::Win), Style::Listen);
        for _ in 0..1000 {
            p.vote(Scene::Hard, Style::Plan, true);
        }
        assert_eq!(p.style(Scene::Hard), Style::Plan);
        assert_eq!(p.scores(Scene::Hard), [0, 0, 6]);
        p.preferred[0] = Style::Think;
        assert_eq!(p.style(Scene::Hard), Style::Think);
        p.reset(Scene::Hard);
        assert_eq!(p.style(Scene::Hard), Style::Listen);
    }
    #[test]
    fn rejection_uses_listening() {
        let mut d = Data::default();
        d.profile.enabled = true;
        let prompt = ask(
            &mut d,
            "Eu tô meio pra baixo depois de uma recusa no trabalho",
        );
        assert!(
            prompt.contains("Escute sem pressa")
                && prompt.contains("não use listas")
                && prompt.contains(PERSONA)
        );
        assert_eq!(
            d.chats[0].dialogue.pending,
            Some((Scene::Hard, Style::Listen))
        );
        assert!(!ask(&mut d, "eu tô malhando hoje").contains("Escute sem pressa"));
    }
    #[test]
    fn graph_roundtrip() {
        let mut p = Profile {
            enabled: true,
            ..Default::default()
        };
        for s in ["a", "b", "c"] {
            p.remember(s);
        }
        p.toggle_link(0, 0);
        p.toggle_link(0, 1);
        p.toggle_link(2, 1);
        let mut p: Profile = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(p.links, [(0, 1), (1, 2)]);
        p.remove_topic(0);
        assert_eq!(p.links, [(0, 1)]);
        p.toggle_link(1, 0);
        assert!(p.links.is_empty());
    }
    #[test]
    fn direct_request_beats_user_default_and_does_not_leak() {
        let mut d = Data::default();
        d.profile.enabled = true;
        d.profile.preferred[1] = Style::Plan;
        d.profile.priority = 3;
        d.profile.nickname = "NomeReservado".into();
        d.profile.ritual = "FraseReservada".into();
        d.profile.remember("AssuntoReservado");
        let prompt = ask(&mut d, "Sara, estou em dúvida sobre o emprego.");
        assert!(prompt.contains("Estabilidade") && prompt.contains("passo pequeno"));
        let p = &d.providers[d.active];
        let body = String::from_utf8(
            p.chat_body(&d.model, &prompt, &d.chats[0].messages)
                .unwrap(),
        )
        .unwrap();
        assert!(!body.contains("Reservad"));
        d.chats[0].dialogue.mode = Style::Plan;
        assert!(
            ask(&mut d, "Só me escute, quero contar sobre ontem.").contains("Escute sem pressa")
        );
        d.chats.push(Chat::default());
        let other = d.conversation_prompt(1);
        assert!(!other.contains("Estabilidade") && !other.contains("passo pequeno"));
        assert!(other.contains("exclusividade"));
        d.profile.enabled = false;
        assert!(!ask(&mut d, "Preciso decidir uma coisa").contains("Estabilidade"));
    }
    #[test]
    fn voice_local_controls_persist_without_creating_a_chat_log() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        app.data.profile.enabled = true;
        app.tx
            .send(Event::Voice(
                0,
                Ok("Sara, guarde este assunto: meu curso de música.".into()),
            ))
            .unwrap();
        app.events(&ctx);
        assert_eq!(app.data.profile.topics, ["meu curso de música"]);
        assert!(app.data.chats[0].messages.is_empty());
        app.send(&ctx, 0, "Vamos montar um plano".into());
        app.send(&ctx, 0, "Tive um dia difícil".into());
        assert_eq!(
            app.data.chats[0].dialogue.feedback,
            Some((Scene::Hard, Style::Plan))
        );
        app.send(&ctx, 0, "Isso ajudou".into());
        let saved = Data::load().unwrap();
        assert_eq!(saved.profile.style(Scene::Hard), Style::Plan);
        assert_eq!(saved.chats[0].dialogue.mode, Style::Auto);
        app.send(&ctx, 0, "Até amanhã!".into());
        assert_eq!(app.data.chats[0].dialogue.mode, Style::Auto);
        assert!(
            !app.data.chats[0]
                .messages
                .last()
                .unwrap()
                .text
                .contains('?')
        );
        app.clear_profile();
        let erased = Data::load().unwrap();
        assert!(!erased.profile.enabled && erased.profile.topics.is_empty());
        assert!(!erased.chats[0].messages.is_empty());
        std::fs::remove_file(Data::path().unwrap()).unwrap();
    }
    #[test]
    fn topic_limits_and_no_search() {
        let mut p = Profile::default();
        p.remember("privado");
        assert!(p.topics.is_empty());
        p.enabled = true;
        p.remember("a\nb");
        p.remember(&"á".repeat(121));
        assert!(p.topics.is_empty());
        for i in 0..10 {
            p.remember(&format!("nota {i}"));
        }
        assert_eq!(p.topics.len(), 10);
        assert!(
            crate::app::actions::run(
                &Data::default(),
                "Quero retomar este assunto — cotação do dólar hoje. Por onde podemos começar?"
            )
            .unwrap()
            .is_none()
        );
    }
    #[test]
    fn technical_and_reminder_commands_do_not_vote() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        app.data.profile.enabled = true;
        app.send(
            &ctx,
            0,
            "Me lembre de procurar exemplos daqui a dez minutos".into(),
        );
        assert_eq!(app.data.tasks.len(), 1);
        assert_eq!(app.data.scores, [0, 0]);
        assert!(app.data.chats[0].dialogue.feedback.is_none());
        assert!(control("Me lembre de pensar junto às 10h").is_none());
        app.send(&ctx, 0, "Me dá um abraço".into());
        assert!(app.cuddle.is_some());
        std::fs::remove_file(Data::path().unwrap()).unwrap();
    }
}
