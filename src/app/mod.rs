mod actions;
mod agenda;
mod audio;
mod repository;
mod skills;
pub(crate) mod wake;
#[cfg(feature = "bench-voice")]
pub(crate) use audio::bench::benchmark;
pub(crate) mod data;
use ui::fox;
pub(crate) use ui::fox::window_icon;
mod ui;
use anyhow::Result;
use data::{Chat, Data, Message};
use egui::*;
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    time::{Duration, Instant},
};
pub(crate) const MINI: [f32; 2] = [414., 166.];
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Chat,
    History,
    Tasks,
    Settings,
}
enum Event {
    Research(usize, Result<String>),
    Voice(usize, Result<String>),
    Answer(usize, Box<skills::Goal>, Result<String>),
    Models(usize, Result<Vec<String>>),
}
pub(crate) struct Pet {
    data: Data,
    page: Page,
    full: bool,
    sidebar: bool,
    fox: fox::Fox,
    mic: Option<audio::Mic>,
    pending: Option<Instant>,
    working: Option<&'static str>,
    running: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    fetching: bool,
    notice: String,
    until: Instant,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    draft: String,
    planner: ui::planner::Planner,
    alert: Option<usize>,
    alarm: wake::Alarm,
    popup: Option<Instant>,
    attachment: Option<PathBuf>,
    section: usize,
    search: String,
    devices: Vec<String>,
    expanded: Option<usize>,
    custom: String,
    position: Option<Pos2>,
    scroll: bool,
}
impl Pet {
    pub(crate) fn new(ctx: &Context, data: Data) -> Self {
        ui::style(ctx);
        let (tx, rx) = mpsc::channel();
        let popup = std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--alert"));
        let mut alarm = wake::Alarm::new(popup);
        alarm.sync(&data.tasks);
        Self {
            data,
            page: Page::Chat,
            full: false,
            sidebar: true,
            fox: fox::Fox::new(ctx),
            mic: None,
            pending: None,
            working: None,
            running: None,
            fetching: false,
            notice: String::new(),
            until: Instant::now(),
            tx,
            rx,
            draft: String::new(),
            planner: Default::default(),
            alert: None,
            alarm,
            popup: popup.then(Instant::now),
            attachment: None,
            section: 0,
            search: String::new(),
            devices: Vec::new(),
            expanded: None,
            custom: String::new(),
            position: None,
            scroll: false,
        }
    }
    pub(crate) fn finished(&self) -> bool {
        self.popup.is_some_and(|since| {
            since.elapsed() >= Duration::from_secs(90)
                || agenda::next(&self.data.tasks).is_none_or(|(_, d)| d > agenda::now())
        })
    }
    fn notify(&mut self, s: impl ToString) {
        self.notice = s.to_string();
        self.until = Instant::now() + Duration::from_secs(9)
    }
    fn status(&self) -> &str {
        if self.mic.is_some() {
            "Ouvindo…"
        } else if let Some(s) = self.working {
            s
        } else if Instant::now() < self.until {
            &self.notice
        } else {
            ""
        }
    }
    fn save(&mut self) {
        if let Err(e) = self.data.save() {
            self.notify(format!("Erro ao salvar • {e}"))
        } else {
            self.alarm.sync(&self.data.tasks);
            if self.alarm.failed {
                self.notify("O Windows não agendou o aviso. Deixe a Sara aberta.")
            }
        }
    }
    fn expand(&mut self, ctx: &Context, full: bool) {
        self.pending = None;
        self.popup = None;
        self.full = full;
        self.fox.wake();
        if full {
            self.position = ctx.input(|i| i.viewport().outer_rect.map(|r| r.min));
            self.page = Page::Chat;
            self.scroll = true;
        }
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if full {
            WindowLevel::Normal
        } else {
            WindowLevel::AlwaysOnTop
        }));
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(full));
        if !full {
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
        if self.working.is_some() {
            return;
        }
        if let Some(mic) = self.mic.take() {
            self.working = Some("Transcrevendo…");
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
        self.data.chats[id].messages.push(Message {
            mine,
            text,
            local: false,
        });
        self.scroll = true;
        self.save();
    }
    fn local_reply(&mut self, id: usize, r: Result<String>) {
        let text = r.unwrap_or_else(|e| e.to_string());
        self.notify(&text);
        self.data.chats[id].messages.push(Message {
            mine: false,
            text,
            local: true,
        });
        self.scroll = true;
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
        if let Some(name) = text.strip_prefix("/clonar ") {
            let name = name.trim().to_owned();
            let dest = self.data.chats[id]
                .folder
                .as_deref()
                .ok_or_else(|| anyhow::anyhow!("Selecione uma pasta de projeto."))
                .and_then(|root| {
                    anyhow::ensure!(
                        self.data.allowed[0] && self.data.allowed[2],
                        "Acesso web ou à pasta bloqueado."
                    );
                    repository::target(root, &name)
                });
            let path = match dest {
                Ok(v) => v,
                Err(e) => {
                    self.notify(e);
                    return;
                }
            };
            if rfd::MessageDialog::new().set_title("Sara • Clonar repositório público?")
                .set_description(format!("Baixar https://github.com/{name} em {}? O Git criará uma pasta nova, sem checkout nem execução do projeto.",path.display()))
                .set_buttons(rfd::MessageButtons::YesNo).show()!=rfd::MessageDialogResult::Yes{
                self.notify("Clone cancelado.");return
            }
            self.data.chats[id].messages.push(Message {
                mine: true,
                text,
                local: true,
            });
            self.working = Some("Clonando…");
            self.job(ctx, move || {
                Event::Research(id, repository::download(&path, &name))
            });
            return;
        }
        if text == "/esquecer-estrategias" {
            self.data.chats[id].scores = Default::default();
            self.save();
            self.notify("Prioridades locais reiniciadas.");
            return;
        }
        let route = skills::route(&text);
        if text == "/encerrar" || text == "/retomar" || text.starts_with("/retomar ") {
            if self.working.is_some() {
                return;
            }
            let Some(mut goal) = self.data.chats[id].goal.take() else {
                self.notify("Não há tarefa pausada nesta conversa.");
                return;
            };
            if text == "/encerrar" {
                self.save();
                self.notify("Tarefa encerrada.");
                return;
            }
            if let Some(extra) = text.strip_prefix("/retomar ") {
                goal.clarify(extra)
            }
            self.run_goal(ctx, id, goal);
            return;
        }
        if let Some((i, arg)) = route {
            if i == 0 || arg.starts_with("pares ") {
                let result = if i == 0 {
                    skills::allowed(self.data.allowed[0],arg,||rfd::MessageDialog::new()
                        .set_title("Sara • Pesquisa pública")
                        .set_description(format!("Enviar o termo abaixo ao Microsoft Learn, GitHub e Stack Overflow? Confira se não contém dados privados.\n{arg}"))
                        .set_buttons(rfd::MessageButtons::YesNo).show()==rfd::MessageDialogResult::Yes)
                        .map(|_|None)
                } else {
                    skills::local(i, arg, &mut self.data.chats[id].scores)
                };
                let term = arg.to_owned();
                self.data.chats[id].messages.push(Message {
                    mine: true,
                    text,
                    local: true,
                });
                match result {
                    Ok(None) => {
                        self.working = Some("Pesquisando…");
                        self.job(ctx, move || Event::Research(id, skills::research(&term)));
                    }
                    other => self.local_reply(id, other.map(|v| v.unwrap_or_default())),
                }
                return;
            }
        }
        if self.data.chats[id].goal.is_some() {
            self.notify("Existe uma tarefa pausada. Use /retomar, /encerrar ou abra outro chat.");
            self.draft = text;
            return;
        }
        self.data.adapt_to(&text);
        self.add(id, true, text);
        let sent = self.data.chats[id]
            .messages
            .last()
            .expect("mensagem recém-inserida");
        if let Some(command) = agenda::parse(&sent.text, agenda::now()) {
            let reply = match command {
                Ok(item) => {
                    let message = item.confirmation();
                    self.planner.show_all();
                    self.data.tasks.push(item);
                    message
                }
                Err(message) => message.to_owned(),
            };
            self.notify(&reply);
            self.add(id, false, reply);
            return;
        }
        match actions::run(&self.data, &sent.text) {
            Ok(Some(s)) => {
                self.notify(&s);
                self.add(id, false, s);
                return;
            }
            Err(e) => {
                self.notify(e);
                return;
            }
            _ => {}
        }
        self.run_goal(
            ctx,
            id,
            skills::Goal::new(self.data.chats[id].messages.len() - 1),
        );
    }
    fn run_goal(&mut self, ctx: &Context, id: usize, mut goal: skills::Goal) {
        let chat = &self.data.chats[id];
        let Some(sent) = chat
            .messages
            .get(goal.message)
            .filter(|m| m.mine && !m.local)
        else {
            self.notify("Pedido original indisponível.");
            return;
        };
        let skill = skills::route(&sent.text).map(|x| x.0);
        if sent.text.starts_with("/persistir ") && goal.attempts == 0 {
            goal.extended=rfd::MessageDialog::new().set_title("Sara • Execução estendida")
                .set_description("Autorizar até 32 chamadas ao modelo por lote, por até 10 minutos entre verificações? Pode haver custo no provedor. Escolha Não para manter o limite normal de 8 chamadas.")
                .set_buttons(rfd::MessageButtons::YesNo).show()==rfd::MessageDialogResult::Yes;
        }
        let checks = skills::criteria(&sent.text);
        let p = self.data.providers[self.data.active].connection(Some(&self.data.model));
        let question =
            (self.data.allowed[0] && sent.text.len() <= 200 && !sent.text.contains(['\n', '\r']))
                .then(|| sent.text.clone());
        let body = p.chat_body(
            &self.data.model,
            &(self.data.prompt() + &skills::prompt(skill)),
            &chat.messages[..=goal.message],
        );
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.running = Some(stop.clone());
        self.working = Some("Pensando…");
        self.job(ctx,move||{
            let stopped=||stop.load(std::sync::atomic::Ordering::Relaxed);
            let result=body.and_then(|bytes|goal.run(skill,&checks,|_|stopped(),|feedback|{
                if feedback.is_empty(){return p.reply(bytes.clone())}
                let mut request:serde_json::Value=serde_json::from_slice(&bytes)?;
                request["messages"].as_array_mut().unwrap().push(serde_json::json!({"role":"user","content":feedback}));
                p.reply(serde_json::to_vec(&request)?)
            },||{
                let q=question.as_deref().ok_or_else(||anyhow::anyhow!("pesquisa desativada ou pergunta longa"))?;
                skills::allowed(true,q,||rfd::MessageDialog::new()
                    .set_title("Sara • Consultar fontes externas?")
                    .set_description(format!("Enviar a pergunta ao Microsoft Learn, GitHub e Stack Overflow e os resultados ao provedor {}? Recuse se houver dados privados.\n{q}",p.name))
                    .set_buttons(rfd::MessageButtons::YesNo).show()==rfd::MessageDialogResult::Yes)?;
                anyhow::ensure!(!stopped(),"Pausa solicitada");
                skills::research(q)
            }));
            Event::Answer(id,Box::new(goal),result)
        });
    }
    fn submit(&mut self, ctx: &Context) {
        let mut text = std::mem::take(&mut self.draft);
        if let Some(path) = &self.attachment {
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
                    self.draft = text;
                    self.notify("Selecione um arquivo de texto UTF-8 de até 64 KB.");
                    return;
                }
            }
        }
        self.attachment = None;
        self.send(ctx, self.data.current, text);
    }
    fn events(&mut self, ctx: &Context) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Event::Voice(id, res) => {
                    self.working = None;
                    match res {
                        Ok(text) => self.send(ctx, id, text),
                        Err(e) => self.notify(e),
                    }
                }
                Event::Research(id, res) => {
                    self.working = None;
                    self.local_reply(id, res);
                }
                Event::Answer(id, goal, res) => {
                    self.running = None;
                    if goal.paused || (res.is_err() && goal.attempts > 0) {
                        self.working = None;
                        self.data.chats[id].goal = Some(*goal);
                        self.local_reply(
                            id,
                            res.map_err(|e| {
                                anyhow::anyhow!("{e} • use /retomar após corrigir o problema.")
                            }),
                        );
                        continue;
                    }
                    self.working = None;
                    match res {
                        Ok(text) => {
                            if !self.full {
                                self.notify(&text)
                            } else {
                                self.notice.clear()
                            }
                            self.add(id, false, text)
                        }
                        Err(e) => self.notify(e),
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
                        Err(e) => self.notify(e),
                    }
                }
            }
        }
        if self.pending.is_some_and(|t| Instant::now() >= t) {
            self.pending = None;
            self.record(ctx)
        }
        if self
            .mic
            .as_ref()
            .is_some_and(|m| m.failed() || m.start.elapsed().as_secs() >= 120)
        {
            self.record(ctx)
        }
    }
    fn chat(&mut self, id: usize) {
        self.data.current = id;
        self.page = Page::Chat;
        self.scroll = true;
        self.draft.clear();
        self.attachment = None;
        self.save()
    }
    fn new_chat(&mut self, folder: Option<PathBuf>) {
        if let Some(id) = self
            .data
            .chats
            .iter()
            .position(|c| c.folder == folder && c.messages.is_empty())
        {
            self.chat(id)
        } else {
            self.data.chats.push(Chat {
                folder,
                ..Default::default()
            });
            self.chat(self.data.chats.len() - 1)
        }
    }
}
impl Pet {
    pub(crate) fn update(&mut self, root: &mut Ui) {
        let ctx = &root.ctx().clone();
        #[cfg(feature = "bench-voice")]
        if audio::bench::running() {
            self.working = Some("Transcrevendo…");
            root.disable();
            self.mini(root);
            return;
        }
        self.events(ctx);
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
                if self.popup.is_some() && previous != self.alert {
                    self.popup = Some(Instant::now())
                }
                if self.full {
                    self.alert_panel(root, i)
                }
            }
        }
        if self.full && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.expand(ctx, false)
        }
        if self.full {
            self.desktop(root)
        } else {
            self.mini(root)
        }
        // Wake on interaction, background results and explicit deadlines only.
        if let Some(deadline) = self.pending {
            ctx.request_repaint_after(deadline.saturating_duration_since(Instant::now()));
        }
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
