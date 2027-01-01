pub(super) fn sensitive(value: &str) -> anyhow::Result<reqwest::header::HeaderValue> {
    anyhow::ensure!(
        !value.trim().is_empty() && value.len() <= 8192 && !value.chars().any(char::is_control),
        "Formato de chave inválido."
    );
    let mut header = reqwest::header::HeaderValue::from_str(value.trim())
        .map_err(|_| anyhow::anyhow!("Formato de chave inválido."))?;
    header.set_sensitive(true);
    Ok(header)
}
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    ptr::{null, null_mut},
    time::Duration,
};
use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*};
#[derive(Serialize, Deserialize, Clone, Copy, Default, PartialEq, Eq)]
pub enum Quality {
    Quick,
    #[default]
    Balanced,
    Precise,
}
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Voice {
    pub unlimited_ram: bool,
    pub quality: Quality,
    pub language: usize,
    pub sensitivity: usize,
    pub device: Option<String>,
}

mod provider;
pub use provider::{Provider, chat_model};
#[derive(Default, Serialize, Deserialize, Clone)]
pub struct Message {
    pub mine: bool,
    pub text: String,
}
#[derive(Default, Serialize, Deserialize)]
pub struct Chat {
    #[serde(skip)]
    pub dialogue: super::dialogue::Session,
    #[serde(skip)]
    pub working: Option<&'static str>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub draft: String,
    #[serde(skip)]
    pub attachment: Option<PathBuf>,
    pub messages: Vec<Message>,
    pub folder: Option<PathBuf>,
}
impl Chat {
    pub fn title(&self) -> &str {
        self.messages
            .first()
            .map(|m| {
                let end = m
                    .text
                    .char_indices()
                    .enumerate()
                    .find(|(n, (_, c))| *n == 65 || *c == '\n')
                    .map_or(m.text.len(), |(_, (i, _))| i);
                m.text[..end].trim_end_matches('\r')
            })
            .unwrap_or("Sessão")
    }
}
#[derive(Serialize, Deserialize)]
pub struct Data {
    #[serde(default)]
    pub den: super::life::Den,
    #[serde(default)]
    pub profile: super::dialogue::Profile,
    #[serde(default)]
    pub animation: super::ui::motion::Preferences,
    #[serde(default)]
    pub daily: super::daily::Daily,
    #[serde(default)]
    pub voice: Voice,
    pub chats: Vec<Chat>,
    pub current: usize,
    #[serde(default)]
    pub tabs: Vec<usize>,
    #[serde(default, deserialize_with = "super::agenda::load")]
    pub tasks: Vec<super::agenda::Task>,
    pub folders: Vec<PathBuf>,
    pub providers: Vec<Provider>,
    pub active: usize,
    pub model: String,
    #[serde(default)]
    pub recent_models: Vec<(String, String)>,
    #[serde(default)]
    pub detail: Option<usize>,
    pub persona: String,
    pub adapt: bool,
    pub scores: [i8; 2],
    pub approval: usize,
    pub allowed: [bool; 3],
}
impl Default for Data {
    fn default() -> Self {
        Self {
            profile: Default::default(),
            den:Default::default(),
            animation: Default::default(),
            daily: Default::default(),
            voice: Voice::default(),
            chats: vec![Chat::default()],
            current: 0,
            tabs: vec![0],
            tasks: vec![],
            folders: vec![],
            providers: vec![
                Provider::new(
                    "NVIDIA NIM",
                    "https://integrate.api.nvidia.com/v1",
                    "meta/llama-3.3-70b-instruct",
                ),
                Provider::new("OpenAI", "https://api.openai.com/v1", "gpt-4o-mini"),
                Provider::new("DeepSeek", "https://api.deepseek.com/v1", "deepseek-chat"),
                Provider::new(
                    "Google Gemini",
                    "https://generativelanguage.googleapis.com/v1beta/openai",
                    "gemini-2.5-flash",
                ),
                Provider::new(
                    "OpenRouter",
                    "https://openrouter.ai/api/v1",
                    "openrouter/auto",
                ),
                Provider::new("Local • Ollama", "http://127.0.0.1:11434/v1", "llama3.2"),
            ],
            active: 5,
            model: "llama3.2".into(),
            recent_models: Vec::new(),
            detail: None,
            persona: super::dialogue::PERSONA.into(),
            adapt: true,
            scores: [0, 0],
            approval: 0,
            allowed: [true; 3],
        }
    }
}
impl Data {
    pub fn adapt_to(&mut self, text: &str) {
        if !self.adapt || text.len() > 256 || text.contains(['\n', '\r']) {
            return;
        }
        let t = super::commands::fold(text);
        let t = t
            .trim_start_matches("sara, ")
            .trim_start_matches("por favor, ");
        if ![
            "detalhe",
            "explique",
            "resuma",
            "seja mais",
            "mais detalhes",
            "menos detalhes",
            "prefiro",
            "com exemplo",
            "sem exemplo",
            "de exemplo",
            "mostre exemplo",
            "use exemplo",
            "quero mais detalhes",
        ]
        .iter()
        .any(|k| t.starts_with(k))
        {
            return;
        }
        for (i, (more, less)) in [("detalh", "resum"), ("exemplo", "sem exemplo")]
            .iter()
            .enumerate()
        {
            let s = &mut self.scores[i];
            *s = (*s
                + if t.contains(less)
                    || (i == 0 && (t.contains("menos detalhes") || t.contains("mais breve")))
                {
                    -1
                } else if t.contains(more) {
                    1
                } else {
                    0
                })
            .clamp(-3, 3);
        }
    }
    pub fn prompt(&self) -> String {
        let mut p = format!("Seu nome é Sara.\n{}", self.persona);
        if self.adapt {
            for (s, more, less) in [
                (self.scores[0], "Dê mais detalhes.", "Seja breve."),
                (self.scores[1], "Inclua exemplos.", "Evite exemplos."),
            ] {
                if s != 0 {
                    p.push('\n');
                    p.push_str(if s > 0 { more } else { less })
                }
            }
        }
        match self.detail {
            Some(0) => p.push_str("\nResponda de forma breve e direta."),
            Some(1) => p.push_str("\nExplique os pontos principais e inclua detalhes úteis."),
            Some(2) => {
                p.push_str("\nDê uma resposta aprofundada, com exemplos e etapas quando úteis.")
            }
            _ => {}
        }
        p
    }
    pub(super) fn path() -> Result<PathBuf> {
        if cfg!(test) {
            return Ok(std::env::temp_dir().join(format!(
                "sara-test-{}-{:?}.bin",
                std::process::id(),
                std::thread::current().id()
            )));
        }
        Ok(
            PathBuf::from(std::env::var_os("LOCALAPPDATA").context("Sem pasta de dados.")?)
                .join("SaraRust")
                .join("dados.bin"),
        )
    }
    pub fn load() -> Result<Self> {
        let path = Self::path()?;
        let legacy = path
            .parent()
            .and_then(|p| p.parent())
            .context("Caminho de dados inválido.")?
            .join("PipaRust")
            .join("dados.bin");
        let migrate = !cfg!(test) && !path.try_exists()? && legacy.try_exists()?;
        if !migrate && !path.try_exists()? {
            return Ok(Self::default());
        }
        let mut data: Self = serde_json::from_slice(&protect(
            fs::read(if migrate { legacy } else { path })?,
            false,
        )?)?;
        if data.persona.trim() == "Responda em português, com simpatia e brevidade." {
            data.persona = super::dialogue::PERSONA.into();
        }
        for provider in &mut data.providers {
            provider.models.retain(|m| chat_model(m));
            provider.enabled.retain(|m| chat_model(m));
        }
        if !chat_model(&data.model) {
            data.model = data.providers[data.active]
                .enabled
                .first()
                .cloned()
                .unwrap_or_default();
        }
        if migrate {
            data.save()?
        }
        Ok(data)
    }
    pub fn save(&self) -> Result<()> {
        let path = Self::path()?;
        fs::create_dir_all(path.parent().context("Caminho inválido.")?)?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, protect(serde_json::to_vec(self)?, true)?)?;
        fs::rename(tmp, path)?;
        Ok(())
    }
}
fn protect(mut bytes: Vec<u8>, encrypt: bool) -> Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len().try_into()?,
        pbData: bytes.as_mut_ptr(),
    };
    let mut out = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };
    // SAFETY: input lives through the synchronous call. DPAPI owns the output
    // allocation until we copy its reported byte count and free it with LocalFree.
    unsafe {
        let ok = if encrypt {
            CryptProtectData(&input, null(), null(), null(), null(), 1, &mut out)
        } else {
            CryptUnprotectData(&input, null_mut(), null(), null(), null(), 1, &mut out)
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        let result = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData.cast());
        Ok(result)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let raw = serde_json::to_vec(&Data::default()).unwrap();
        let sealed = protect(raw.clone(), true).unwrap();
        assert_ne!(raw, sealed);
        assert_eq!(raw, protect(sealed, false).unwrap())
    }
    #[test]
    fn memory_preference_migrates_without_changing_the_model() {
        let mut voice: Voice =
            serde_json::from_str(r#"{"quality":"Precise","language":2}"#).unwrap();
        assert!(!voice.unlimited_ram && voice.quality == Quality::Precise && voice.language == 2);
        voice.unlimited_ram = true;
        let saved: Voice = serde_json::from_value(serde_json::to_value(voice).unwrap()).unwrap();
        assert!(saved.unlimited_ram && saved.quality == Quality::Precise);
    }
    #[test]
    fn voice_migration() {
        let mut legacy = serde_json::to_value(Data::default()).unwrap();
        legacy.as_object_mut().unwrap().remove("voice");
        let data: Data = serde_json::from_value(legacy).unwrap();
        assert!(data.voice.quality == Quality::Balanced);
        for id in [
            "whisper-1",
            "gpt-4o-mini-transcribe",
            "openai/whisper-large-v3",
            "tts-1",
            "nvidia/parakeet-ctc",
        ] {
            assert!(!chat_model(id));
        }
        assert!(chat_model("gpt-4o-mini"));
    }
    #[test]
    fn adaptation() {
        let mut d = Data::default();
        d.adapt_to("detalhe sem exemplos");
        assert_eq!(d.scores, [1, -1]);
    }
}

#[cfg(test)]
pub(crate) mod http_tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };
    #[test]
    fn list_and_chat() {
        exercise("Oi".into());
    }
    pub fn exercise(text: String) {
        exercise_chat(text, None);
    }
    #[test]
    fn voice_recall_after_restart() {
        exercise_chat(
            "O que eu poderia fazer para relaxar hoje?".into(),
            Some("Estou aprendendo a tocar violão"),
        );
    }
    fn exercise_chat(text: String, memory: Option<&'static str>) {
        use crate::app::{Event, Pet};
        let ctx = egui::Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        if let Some(fact) = memory {
            app.data.profile.enabled = true;
            app.data.profile.recall = true;
            app.data.profile.automatic = true;
            app.add(0, true, fact.into());
            assert!(app.data.profile.learn(fact));
            app.data.profile.remember("Anotação reservada");
            app.save();
            app = Pet::new(&ctx, Data::load().unwrap());
            app.new_chat(None);
            assert_ne!(app.data.current, 0);
        }
        let id = app.data.current;
        let expected = text.clone();
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut p = Provider::new(
            "teste",
            &format!("http://{}/v1", server.local_addr().unwrap()),
            "modelo",
        );
        p.key = "teste".into();
        let worker = std::thread::spawn(move || {
            for (route, body) in [
                ("GET /v1/models", r#"{"data":[{"id":"modelo"}]}"#),
                (
                    "POST /v1/chat/completions",
                    r#"{"choices":[{"message":{"content":"Olá!"}}]}"#,
                ),
            ] {
                let (mut conn, _) = server.accept().unwrap();
                conn.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                let mut buf = vec![0; 8192];
                let mut n = 0;
                loop {
                    let read = conn.read(&mut buf[n..]).unwrap();
                    assert_ne!(read, 0);
                    n += read;
                    let s = String::from_utf8_lossy(&buf[..n]);
                    if let Some((headers, data)) = s.split_once("\r\n\r\n") {
                        assert!(headers.starts_with(route));
                        assert!(
                            headers
                                .to_lowercase()
                                .contains("authorization: bearer teste")
                        );
                        if route.starts_with("GET") {
                            break;
                        }
                        if let Ok(v) = serde_json::from_str::<Value>(data) {
                            if let Some(fact) = memory {
                                let content = v["messages"][1]["content"].as_str().unwrap();
                                assert!(content.contains(fact) && content.ends_with(&expected));
                                assert!(!data.contains("Anotação reservada"));
                                assert_eq!(v["messages"].as_array().unwrap().len(), 2);
                            } else {
                                assert_eq!(v["messages"][1]["content"], expected);
                            }
                            break;
                        }
                    }
                }
                write!(conn,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
            }
        });
        assert_eq!(p.fetch().unwrap(), ["modelo"]);
        app.data.providers[app.data.active] = p;
        app.data.model = "modelo".into();
        if memory.is_some() {
            assert!(
                crate::app::actions::run(&app.data, &text)
                    .unwrap()
                    .is_none(),
                "personal question routed away from chat"
            );
        }
        app.tx.send(Event::Voice(id, Ok(text.clone()))).unwrap();
        let start = std::time::Instant::now();
        loop {
            app.events(&ctx);
            if app.data.chats[id].working.is_none() {
                break;
            }
            assert!(start.elapsed() < Duration::from_secs(10));
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(app.status(), "Olá!");
        worker.join().unwrap();
        let saved = Data::load().unwrap();
        assert_eq!(saved.chats[id].messages[0].text, text);
        assert_eq!(saved.chats[id].messages[1].text, "Olá!");
        fs::remove_file(Data::path().unwrap()).unwrap();
    }
}
