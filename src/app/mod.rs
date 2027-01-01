mod actions;
mod agenda;
mod audio;
mod calendar;
mod commands;
mod context;
mod daily;
#[cfg(test)]
mod daily_tests;
mod dialogue;
mod life;
mod recall;
mod reflection;
mod rhythm;
mod search;
pub(crate) mod wake;
#[cfg(feature = "bench-voice")]
pub(crate) use audio::bench::benchmark;
pub(crate) mod data;
pub(crate) use ui::fox::window_icon;
use ui::{fox, motion::Act};
mod ui;
use anyhow::Result;
use data::{Chat, Data, Message};
use egui::*;
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    time::{Duration, Instant},
};
pub(crate) use ui::play;
pub(crate) const MINI: [f32; 2] = [414., 166.];
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Chat,
    History,
    Tasks,
    Den,
    Daily,
    Settings,
}
enum Event {
    Downloads(context::Downloads, Option<String>),
    Weather(String, Result<daily::Forecast>),
    Voice(usize, Result<String>),
    Answer(usize, Result<String>),
    Models(usize, Result<Vec<String>>),
}
pub(crate) struct Pet {
    data: Data,
    den_ui: ui::den::State,
    rhythm: rhythm::Rhythm,
    page: Page,
    full: bool,
    compact_chat: bool,
    graph_open: bool,
    styling: bool,
    wardrobe_slot: usize,
    return_compact: bool,
    exit_requested: bool,
    sidebar: bool,
    fox: fox::Fox,
    pub(crate) wardrobe: bool,
    pub(crate) playroom: Option<ui::play::Room>,
    pub(crate) perched: bool,
    pub(crate) dragged_pet: bool,
    wake_on_drop: bool,
    pending_click: Option<(Instant, Option<Act>)>,
    mic: Option<audio::Mic>,
    fetching: bool,
    notice: String,
    until: Instant,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    history_search: String,
    reveal_tab: bool,
    planner: ui::planner::Planner,
    dashboard: ui::dashboard::Dashboard,
    monitor: context::Monitor,
    alert: Option<usize>,
    alarm: wake::Alarm,
    popup: Option<Instant>,

    section: usize,
    search: String,
    devices: Vec<String>,
    expanded: Option<usize>,
    custom: String,
    position: Option<Pos2>,
    scroll: bool,
    topic_draft: String,
    erase_profile: bool,
    cuddle: Option<Instant>,
}
impl Pet {
    pub(crate) fn new(ctx: &Context, mut data: Data) -> Self {
        data.den.validate();
        data.den.recover(chrono::Local::now().timestamp());
        if data.chats.is_empty() {
            data.chats.push(Chat::default());
        }
        data.current = data.current.min(data.chats.len() - 1);
        let mut seen = std::collections::HashSet::new();
        data.tabs
            .retain(|&id| id < data.chats.len() && seen.insert(id));
        if !data.tabs.contains(&data.current) {
            data.tabs.push(data.current);
        }
        ui::style(ctx);
        let (tx, rx) = mpsc::channel();
        let popup = std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--alert"));
        let mut alarm = wake::Alarm::new(popup);
        alarm.sync(&data.tasks);
        let mut fox = fox::Fox::new(ctx);
        fox.restore_walk(data.animation.next_walk_ms);
        Self {
            data,
            den_ui: Default::default(),
            rhythm: Default::default(),
            page: Page::Chat,
            full: false,
            compact_chat: false,
            return_compact: false,
            exit_requested: false,
            sidebar: false,
            fox,
            graph_open: false,
            styling: false,
            wardrobe_slot: 0,
            wardrobe: false,
            playroom: None,
            perched: false,
            dragged_pet: false,
            wake_on_drop: false,
            pending_click: None,
            mic: None,
            fetching: false,
            notice: String::new(),
            until: Instant::now(),
            tx,
            rx,
            history_search: String::new(),
            reveal_tab: true,
            planner: Default::default(),
            dashboard: Default::default(),
            monitor: Default::default(),
            alert: None,
            alarm,
            popup: popup.then(Instant::now),

            section: 0,
            search: String::new(),
            devices: Vec::new(),
            expanded: None,
            custom: String::new(),
            position: None,
            scroll: false,
            topic_draft: String::new(),
            erase_profile: false,
            cuddle: None,
        }
    }
    pub(crate) fn finished(&self) -> bool {
        self.exit_requested
            || self.popup.is_some_and(|since| {
                since.elapsed() >= Duration::from_secs(90)
                    || agenda::next(&self.data.tasks).is_none_or(|(_, d)| d > agenda::now())
            })
    }
    pub(crate) fn grab_pet(&mut self) {
        self.dragged_pet = true;
        self.wake_on_drop = self.perched || self.fox.sleeping();
        self.fox.reset();
        self.perched = false;
        self.pending_click = None;
    }
    pub(crate) fn dropped(&mut self) {
        if !self.perched && self.wake_on_drop {
            self.fox.wake(&self.data.animation);
        }
        self.wake_on_drop = false;
    }
    pub(crate) fn corner(&self) -> u8 {
        if self.full {
            0
        } else {
            self.data.animation.corner
        }
    }
    pub(crate) fn tracking(&self) -> bool {
        !self.full
            && !self.fox.sleeping()
            && !self.perched
            && !self.wardrobe
            && self.data.animation.enabled(Act::Gaze)
            && !self.data.daily.companion
    }
    pub(crate) fn gaze(&mut self, x: f32, y: f32) -> bool {
        self.fox.gaze.update(x + 13., y + 10.)
    }
    fn notify(&mut self, s: impl ToString) {
        self.notice = s.to_string();
        self.until = Instant::now() + Duration::from_secs(9)
    }
    fn status(&self) -> &str {
        if self.mic.is_some() {
            "Ouvindo…"
        } else if let Some(s) = self.data.chats[self.data.current].working {
            s
        } else if Instant::now() < self.until {
            &self.notice
        } else {
            ""
        }
    }
    pub(crate) fn save_session(&self) -> anyhow::Result<()> {
        self.data.save()
    }
    fn save(&mut self) {
        if let Err(e) = self.save_session() {
            self.notify(format!("Erro ao salvar • {e}"))
        } else {
            self.alarm.sync(&self.data.tasks);
            if self.alarm.failed {
                self.notify("O Windows não agendou o aviso. Deixe a Sara aberta.")
            }
        }
    }
    pub(crate) fn has_bubble(&self) -> bool {
        !self.status().is_empty() || self.alert.is_some()
    }
    pub(crate) fn floating(&self) -> bool {
        self.full && self.compact_chat
    }
    pub(crate) fn is_pet(&self) -> bool {
        !self.full && !self.wardrobe
    }
    pub(crate) fn window_edges(&self) -> bool {
        self.data.animation.edges && !self.data.animation.locked && !self.perched
    }
    pub(crate) fn step(&mut self) -> Vec2 {
        let delta = std::mem::take(&mut self.fox.step);
        if self.is_pet() && !self.perched && !self.data.animation.locked {
            delta
        } else {
            Vec2::ZERO
        }
    }
    pub(crate) fn turn(&mut self, x: bool, y: bool) {
        self.fox.turn(x, y)
    }
    fn resize_chat(&mut self, ctx: &Context, small: bool) {
        self.compact_chat = small;
        self.scroll = true;
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if small {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        }));
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(!small));
        if small {
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(442., 488.)));
            ctx.memory_mut(|m| m.request_focus(Id::new(("draft", self.data.current))));
        }
        ctx.request_repaint();
    }
    fn expand(&mut self, ctx: &Context, full: bool) {
        self.den_ui.lock();
        self.popup = None;
        self.full = full;
        self.compact_chat = full;
        self.return_compact = false;
        self.wardrobe = false;
        self.playroom = None;
        self.pending_click = None;
        if !full {
            self.save();
        }
        self.fox.reset();
        if full {
            self.position = ctx.input(|i| i.viewport().outer_rect.map(|r| r.min));
            self.page = Page::Chat;
            self.scroll = true;
        }
        if full {
            self.resize_chat(ctx, true);
        } else {
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(MINI.into()));
            if let Some(p) = self.position {
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(p))
            }
        }
    }
    fn job(&self, ctx: &Context, work: impl FnOnce() -> Event + Send + 'static) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(work());
            ctx.request_repaint();
        });
    }
    fn record(&mut self, ctx: &Context) {
        self.popup = None;
        if self.data.chats[self.data.current].working.is_some() {
            return;
        }
        if let Some(mic) = self.mic.take() {
            self.data.chats[self.data.current].working = Some("Transcrevendo…");
            let id = self.data.current;
            let samples = mic.finish();
            let voice = self.data.voice.clone();
            self.job(ctx, move || {
                Event::Voice(id, samples.and_then(|s| audio::transcribe(s, &voice)))
            });
        } else {
            match audio::Mic::open(self.data.voice.device.as_deref()) {
                Ok(m) => self.mic = Some(m),
                Err(e) => self.notify(e),
            }
        }
    }
    fn add(&mut self, id: usize, mine: bool, text: String) {
        self.data.chats[id].messages.push(Message { mine, text });
        self.scroll |= id == self.data.current;
        self.save();
    }
    fn send(&mut self, ctx: &Context, id: usize, mut text: String) {
        text.truncate(text.trim_end().len());
        let leading = text.len() - text.trim_start().len();
        if leading != 0 {
            text.drain(..leading);
        }
        if text.is_empty() {
            return;
        }
        self.data.current = id;
        if let Some(control) = dialogue::control(&text) {
            let session = &self.data.chats[id].dialogue;
            if !matches!(control, dialogue::Control::Vote(_))
                || (self.data.profile.enabled && session.feedback.is_some())
            {
                self.talk_control(id, control);
                return;
            }
        }
        let session = &mut self.data.chats[id].dialogue;
        session.feedback = None;
        session.pending = None;
        if let Some(reply) = calendar::reply(&text, agenda::now()) {
            self.add(id, true, text);
            if !self.full {
                self.notify(&reply);
            }
            self.add(id, false, reply);
            return;
        }
        match actions::run(&self.data, &text) {
            Ok(None) => {}
            action => {
                self.add(id, true, text);
                match action {
                    Ok(Some(actions::Action::Search { wiki, query })) => {
                        let default_city = self.data.daily.prefs.city.clone();
                        let allow_wiki = self.data.allowed[1];
                        let model = self.data.model.clone();
                        let provider =
                            self.data.providers[self.data.active].connection(Some(&model));
                        self.data.chats[id].working = Some("Pesquisando…");
                        self.job(ctx, move || {
                            Event::Answer(
                                id,
                                Ok(if !wiki && search::direct::weather(&query) {
                                    search::direct::forecast(&query, &default_city)
                                } else {
                                    search::answer(
                                        &query,
                                        wiki,
                                        allow_wiki,
                                        Some((&provider, &model)),
                                    )
                                    .unwrap_or_else(|e| format!("Não consegui pesquisar. {e}"))
                                }),
                            )
                        });
                    }
                    other => {
                        let reply = match other {
                            Ok(Some(actions::Action::Reply(s))) => s,
                            Err(e) => e.to_string(),
                            _ => return,
                        };
                        self.notify(&reply);
                        self.add(id, false, reply);
                    }
                }
                return;
            }
        }

        let local = commands::run(&mut self.data, &text, agenda::now());
        self.add(id, true, text);
        if let Some(reply) = local {
            if reply.starts_with("Hoje •") {
                self.request_weather(ctx, Some(id));
            }
            self.notify(&reply);
            self.until = Instant::now() + Duration::from_secs(5);
            self.add(id, false, reply);
            return;
        }
        let sent = self.data.chats[id]
            .messages
            .last()
            .expect("mensagem recém-inserida");
        if let Some(command) = agenda::parse(&sent.text, agenda::now()) {
            let reply = match command {
                Ok(mut item) => {
                    if !item.reminder {
                        item.extra.list = self.data.daily.prefs.task_list.clone();
                    }
                    let message = item.confirmation();
                    self.planner.show_all();
                    if !self.full {
                        self.notify(if item.reminder {
                            "Lembrete criado!"
                        } else {
                            "Tarefa criada!"
                        });
                        self.until = Instant::now() + Duration::from_secs(5);
                    }
                    self.data.tasks.push(item);
                    message
                }
                Err(message) => {
                    self.notify(message);
                    message.to_owned()
                }
            };
            self.add(id, false, reply);
            return;
        }
        let message = &self.data.chats[id].messages.last().unwrap().text;
        let learned = self.data.profile.learn(message);
        let memories = self.data.profile.relevant(message);
        if self.data.adapt && message.len() <= 256 {
            let signal = message.clone();
            self.data.adapt_to(&signal);
        }
        if learned {
            self.save();
            self.notify("Memória atualizada • veja em Configurações → Memória");
        }
        let body = self.data.reply_body(id, &memories);
        let p = self.data.providers[self.data.active].connection(Some(&self.data.model));
        self.data.chats[self.data.current].working = Some("Pensando…");
        self.job(ctx, move || {
            Event::Answer(id, body.and_then(|bytes| p.reply(bytes)))
        });
    }
    fn submit(&mut self, ctx: &Context) {
        let chat = &mut self.data.chats[self.data.current];
        let mut text = std::mem::take(&mut chat.draft);
        if let Some(path) = &chat.attachment {
            use std::io::Read;
            let contents = std::fs::File::open(path).and_then(|f| {
                let mut value = String::new();
                f.take(65537).read_to_string(&mut value)?;
                Ok(value)
            });
            match contents {
                Ok(s) if s.len() <= 65536 => text.push_str(&format!(
                    "\n\nArquivo • {}\n{s}",
                    path.file_name().unwrap_or_default().to_string_lossy()
                )),
                _ => {
                    chat.draft = text;
                    self.notify("Selecione um arquivo de texto UTF-8 de até 64 KB.");
                    return;
                }
            }
        }
        chat.attachment = None;
        self.send(ctx, self.data.current, text);
    }
    fn request_weather(&mut self, ctx: &Context, reply: Option<usize>) {
        let city = self.data.daily.prefs.city.clone();
        if city.trim().is_empty() || self.data.daily.weather(agenda::now()).is_some() {
            return;
        }
        if self.monitor.loading {
            if reply.is_some() {
                self.monitor.reply = reply;
            }
            return;
        }
        if self.monitor.retry.is_some_and(|t| t > Instant::now()) {
            return;
        }
        self.monitor.reply = reply;
        self.monitor.loading = true;
        self.monitor.retry = Some(Instant::now() + Duration::from_secs(600));
        self.job(ctx, move || {
            Event::Weather(city.clone(), context::forecast(&city))
        });
    }
    fn check_context(&mut self, ctx: &Context) {
        let at = Instant::now();
        let p = &self.data.daily.prefs;
        if !p.breaks {
            self.monitor.rest = None;
        }
        if !p.downloads {
            self.monitor.downloads = None;
        }
        if !p.battery && !p.breaks && !p.downloads && !p.morning {
            return;
        }
        if let Some(next) = self.monitor.next
            && next > at
        {
            ctx.request_repaint_after(next - at);
            return;
        }
        let delay = Duration::from_secs(if p.downloads { 8 } else { 30 });
        self.monitor.next = Some(at + delay);
        ctx.request_repaint_after(delay);
        if p.downloads && !self.monitor.scanning {
            self.monitor.scanning = true;
            let mut files = self.monitor.downloads.take().unwrap_or_default();
            self.job(ctx, move || {
                let notice = files.scan();
                Event::Downloads(files, notice)
            });
        }
        let messages = self.monitor.check(p, at);
        if self.data.daily.companion || p.quiet || self.alert.is_some() || !self.status().is_empty()
        {
            return;
        }
        let now = agenda::now();
        if p.morning
            && self.data.daily.last_summary != Some(now.date())
            && agenda::clock(&p.morning_time).is_some_and(|t| t <= now.time())
        {
            self.data.daily.last_summary = Some(now.date());
            let id = self.data.current;
            let summary = self.data.summary(now);
            self.notify(&summary);
            self.add(id, false, summary);
            self.request_weather(ctx, Some(id));
        } else if !messages.is_empty() {
            self.notify(messages.join(" • "));
        }
    }
    fn events(&mut self, ctx: &Context) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Event::Downloads(files, notice) => {
                    self.monitor.scanning = false;
                    let prefs = &self.data.daily.prefs;
                    if prefs.downloads {
                        self.monitor.downloads = Some(files);
                        if !prefs.quiet
                            && !self.data.daily.companion
                            && self.alert.is_none()
                            && self.status().is_empty()
                            && let Some(text) = notice
                        {
                            self.notify(text);
                        }
                    }
                }
                Event::Weather(city, result) => {
                    self.monitor.loading = false;
                    if self.data.daily.prefs.city != city {
                        self.monitor.reply = None;
                        continue;
                    }
                    let message = match result {
                        Ok(f) => {
                            let msg = f.text.clone();
                            self.data.daily.weather = Some(f);
                            self.monitor.status.clear();
                            self.save();
                            msg
                        }
                        Err(_) => {
                            self.monitor.status =
                                "Previsão indisponível. Confira a cidade e a conexão.".into();
                            self.monitor.status.clone()
                        }
                    };
                    if let Some(id) = self.monitor.reply.take() {
                        self.add(id, false, message);
                    }
                }
                Event::Voice(id, res) => {
                    self.data.chats[id].working = None;
                    match res {
                        Ok(text) => self.send(ctx, id, text),
                        Err(e) => {
                            self.notify(e);
                        }
                    }
                }
                Event::Answer(id, res) => {
                    let d = &mut self.data.chats[id].dialogue;
                    let sent = d.pending.take();
                    d.feedback = if res.is_ok() && self.data.profile.enabled {
                        sent
                    } else {
                        None
                    };
                    self.data.chats[id].working = None;
                    match res {
                        Ok(text) => {
                            if self.data.current == id {
                                if self.full {
                                    self.notice.clear()
                                } else {
                                    self.notify(search::preview(&text))
                                }
                            }
                            self.add(id, false, text)
                        }
                        Err(e) => {
                            self.notify(e);
                        }
                    }
                }
                Event::Models(i, res) => {
                    self.fetching = false;
                    match res {
                        Ok(models) => {
                            let p = &mut self.data.providers[i];
                            p.enabled.retain(|m| models.binary_search(m).is_ok());
                            if p.enabled.is_empty() {
                                p.enabled = models.clone();
                            }
                            p.models = models;
                            self.notify("Modelos encontrados. Selecione os desejados.");
                        }
                        Err(e) => {
                            self.notify(e);
                        }
                    }
                }
            }
        }
        if self.mic.as_ref().is_some_and(|m| {
            m.failed()
                || m.start.elapsed().as_secs() >= 120
                || m.finished_speaking(self.data.voice.sensitivity)
        }) {
            self.record(ctx)
        }
    }
    fn can_switch(&self) -> bool {
        self.mic.is_none()
            && !matches!(
                self.data.chats[self.data.current].working,
                Some("Transcrevendo…")
            )
    }
    fn chat(&mut self, id: usize) {
        if !self.can_switch() {
            return;
        }
        if !self.data.tabs.contains(&id) {
            self.data.tabs.push(id);
        }
        self.data.current = id;
        self.page = Page::Chat;
        self.scroll = true;
        self.reveal_tab = true;
        self.save()
    }
    fn new_chat(&mut self, folder: Option<PathBuf>) {
        if !self.can_switch() {
            return;
        }
        let id = self
            .data
            .chats
            .iter()
            .enumerate()
            .position(|(id, c)| {
                !self.data.tabs.contains(&id)
                    && c.messages.is_empty()
                    && c.draft.is_empty()
                    && c.folder == folder
            })
            .unwrap_or_else(|| {
                self.data.chats.push(Chat {
                    folder,
                    ..Default::default()
                });
                self.data.chats.len() - 1
            });
        self.data.chats[id].dialogue = Default::default();
        self.chat(id);
    }
    fn close_tab(&mut self, pos: usize) {
        if !self.can_switch() {
            return;
        }
        let id = self.data.tabs.remove(pos);
        if self.data.tabs.is_empty() {
            self.new_chat(None);
        } else if id == self.data.current {
            self.chat(self.data.tabs[pos.min(self.data.tabs.len() - 1)]);
        } else {
            self.save();
        }
    }
}
impl Pet {
    pub(crate) fn update(&mut self, root: &mut Ui) {
        let ctx = &root.ctx().clone();
        #[cfg(feature = "bench-voice")]
        if audio::bench::running() {
            self.data.chats[self.data.current].working = Some("Transcrevendo…");
            root.disable();
            self.mini(root);
            return;
        }
        if ctx.input(|i| {
            i.events
                .iter()
                .any(|e| matches!(e, egui::Event::WindowFocused(false)))
        }) {
            self.den_ui.lock();
        }
        if !self.is_pet() || self.playroom.is_some() {
            self.rhythm.stop();
        }
        self.fox.dress(ctx, self.data.animation.look);
        self.events(ctx);
        if self.full {
            if self.compact_chat && self.page != Page::Chat {
                self.return_compact = true;
                self.resize_chat(ctx, false);
            } else if self.return_compact && self.page == Page::Chat {
                self.return_compact = false;
                self.resize_chat(ctx, true);
            }
        }
        self.check_context(ctx);
        let previous = self.alert.take();
        if !self.data.tasks.is_empty() {
            let now = agenda::now();
            if self.alarm.deadline().is_some_and(|d| d <= now) {
                self.alarm.sync(&self.data.tasks);
            }
            if let Some(next) = self.alarm.deadline() {
                ctx.request_repaint_after(
                    (next - now)
                        .to_std()
                        .unwrap_or_default()
                        .min(Duration::from_secs(30)),
                );
            }
            if let Some(i) = agenda::latest(&self.data.tasks, now) {
                self.alert = Some(i);
                let kind = self.data.tasks[i].extra.kind;
                if previous != self.alert && !self.full {
                    self.notice.clear();
                }
                if previous != self.alert
                    && self.data.daily.prefs.chime
                    && !cfg!(test)
                    && (kind == daily::Kind::Alarm || kind.countdown())
                {
                    context::chime();
                }
                if self.popup.is_some() && previous != self.alert {
                    self.popup = Some(Instant::now())
                }
                if self.full {
                    self.alert_panel(root, i)
                }
            }
        }
        if self.full
            && ctx.input(|i| i.key_pressed(Key::Escape))
            && !ctx.data(|d| {
                d.get_temp::<String>(Id::new("picker-active"))
                    .is_some_and(|s| !s.is_empty())
            })
        {
            if self.graph_open {
                self.graph_open = false;
            } else {
                self.expand(ctx, false)
            }
        }
        if self.full {
            if matches!(self.page, Page::Tasks | Page::History) && !self.status().is_empty() {
                Panel::bottom("activity")
                    .frame(Frame::NONE.fill(Color32::from_gray(32)).inner_margin(8))
                    .show_inside(root, |ui| {
                        ui.add(Label::new(self.status()).truncate())
                            .on_hover_text(self.status());
                    });
            }
            self.desktop(root)
        } else {
            self.mini(root)
        }
        // Wake on interaction, background results and explicit deadlines only.
        if self.mic.is_some() {
            let interval = if self.full
                && self.page == Page::Chat
                && self.data.chats[self.data.current].messages.is_empty()
            {
                125
            } else {
                500
            };
            ctx.request_repaint_after(Duration::from_millis(interval));
        }
        if let Some(d) = self.until.checked_duration_since(Instant::now()) {
            ctx.request_repaint_after(d);
        }
    }
}

#[cfg(test)]
impl Pet {
    pub(crate) fn test_popup(&mut self) {
        self.popup = Some(Instant::now());
    }
}
#[cfg(test)]
#[test]
#[ignore = "Abre uma janela de teste por até 90 segundos com dados sintéticos"]
fn popup_memory() {
    if std::env::var_os("SARA_TEST_POPUP").is_none() {
        return;
    }
    let mut data = Data::default();
    let t = agenda::now() - chrono::TimeDelta::seconds(2);
    data.tasks.push(agenda::Task {
        title: "Teste do aviso da Sara".into(),
        day: Some(t.date()),
        time: Some(t.time()),
        reminder: true,
        ..Default::default()
    });
    crate::platform::run(data).unwrap();
    let _ = std::fs::remove_file(Data::path().unwrap());
}

#[cfg(test)]
#[test]
#[ignore = "busca ao vivo com o mesmo caminho do áudio transcrito"]
fn web_from_voice() {
    let ctx = Context::default();
    let mut pet = Pet::new(
        &ctx,
        Data {
            approval: 1,
            ..Default::default()
        },
    );
    pet.tx
        .send(Event::Voice(
            0,
            Ok("Fox, pesquise na Wikipédia Machado de Assis".into()),
        ))
        .unwrap();
    pet.events(&ctx);
    assert_eq!(pet.data.chats[0].working, Some("Pesquisando…"));
    let deadline = Instant::now() + Duration::from_secs(15);
    while pet.data.chats[0].working.is_some() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
        pet.events(&ctx);
    }
    let msgs = &pet.data.chats[0].messages;
    assert_eq!(msgs.len(), 2);
    assert!(
        msgs[1].text.contains("https://pt.wikipedia.org/"),
        "{}",
        msgs[1].text
    );
}

#[cfg(test)]
#[test]
#[ignore = "rede real, texto e voz transcrita"]
fn real_research_chat() {
    let ctx = Context::default();
    let mut pet = Pet::new(
        &ctx,
        Data {
            approval: 1,
            ..Default::default()
        },
    );
    let mut failed = Vec::new();
    for (n, q) in [
        "Notícias recentes do Brasil",
        "Compare iPhone 15 e iPhone 16",
        "Compare no GitHub assafelovic/gpt-researcher e assafelovic/gptr-mcp",
        "Analise a fundo energia solar no Brasil",
        "Artigos no PubMed sobre diabetes",
        "Modelos no Hugging Face sobre whisper",
        "Documentação oficial Python asyncio",
        "Discussões no Stack Overflow sobre Rust",
    ]
    .into_iter()
    .enumerate()
    {
        if n % 2 == 1 {
            pet.tx.send(Event::Voice(0, Ok(q.into()))).unwrap();
            pet.events(&ctx);
        } else {
            pet.send(&ctx, 0, q.into());
        }
        let deadline = Instant::now() + Duration::from_secs(90);
        while pet.data.chats[0].working.is_some() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
            pet.events(&ctx);
        }
        let msgs = &pet.data.chats[0].messages;
        let text = &msgs.last().unwrap().text;
        println!("{q}\n{text}");
        if msgs.len() != 2 * (n + 1)
            || !text.contains("### Fontes")
            || text.matches("https://").count() < 2
            || !text.split("### Fontes").next().unwrap().contains('[')
        {
            failed.push(q);
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[cfg(test)]
#[test]
#[ignore = "consulta Open-Meteo pela conversa"]
fn weather_chat() {
    let ctx = Context::default();
    let mut pet = Pet::new(
        &ctx,
        Data {
            approval: 1,
            ..Default::default()
        },
    );
    pet.data.daily.prefs.city = "Manaus".into();
    for (i, (q, expected)) in [
        ("qual a capital da camboja", "Phnom Penh"),
        (
            "Qual o clima agora em São João dos Patos?",
            "São João dos Patos, Maranhão",
        ),
        ("vai chover em Curitiba amanhã?", "Curitiba"),
        ("Qual a temperatura agora?", "Manaus"),
        ("Qual a capital de Portugal?", "Lisboa"),
    ]
    .into_iter()
    .enumerate()
    {
        if i % 2 == 1 {
            pet.tx.send(Event::Voice(0, Ok(q.into()))).unwrap();
            pet.events(&ctx)
        } else {
            pet.send(&ctx, 0, q.into())
        }
        let deadline = Instant::now() + Duration::from_secs(25);
        while pet.data.chats[0].working.is_some() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(30));
            pet.events(&ctx);
        }
        let messages = &pet.data.chats[0].messages;
        assert_eq!(messages.len(), 2 * (i + 1));
        let a = &messages.last().unwrap().text;
        println!("{q} => {a}");
        assert!(
            search::preview(a).contains(expected)
                && a.contains("https://")
                && !a.contains("### Fontes"),
            "{a}"
        );
    }
}

#[cfg(test)]
mod battery;
