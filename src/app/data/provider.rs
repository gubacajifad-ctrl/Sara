use super::*;
pub fn chat_model(id: &str) -> bool {
    let id = id.trim().to_ascii_lowercase();
    !id.is_empty()
        && ![
            "whisper",
            "transcrib",
            "transcript",
            "speech-to-text",
            "speech_to_text",
            "-tts",
            "tts-",
            "-stt",
            "/stt",
            "parakeet",
            "canary-",
            "-asr",
            "/asr",
            "-speech",
            "voice-",
            "voxtral-mini-trans",
            "audio-preview",
            "gpt-audio",
            "realtime",
            "embedding",
            "rerank",
            "moderation",
        ]
        .iter()
        .any(|tag| id.contains(tag))
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Provider {
    pub name: String,
    pub url: String,
    pub key: String,
    pub auth: usize,
    pub models: Vec<String>,
    pub enabled: Vec<String>,
}
impl Provider {
    pub fn connection(&self, model: Option<&str>) -> Self {
        Self {
            name: self.name.clone(),
            url: self.url.clone(),
            key: self.key.clone(),
            auth: self.auth,
            models: Vec::new(),
            enabled: model
                .filter(|id| self.enabled.iter().any(|m| m == id))
                .map(str::to_owned)
                .into_iter()
                .collect(),
        }
    }
    pub(super) fn new(name: &str, url: &str, model: &str) -> Self {
        Self {
            name: name.into(),
            url: url.into(),
            key: String::new(),
            auth: 0,
            models: vec![model.into()],
            enabled: vec![model.into()],
        }
    }
    pub fn ready(&self) -> bool {
        self.name == "Local • Ollama" || !self.key.is_empty() || self.auth == 2
    }
    fn request(&self, path: &str, body: Option<Vec<u8>>) -> Result<Value> {
        let url =
            reqwest::Url::parse(&format!("{}/{path}", self.url.trim().trim_end_matches('/')))?;
        ensure!(
            url.scheme() == "https"
                || (url.scheme() == "http"
                    && matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))),
            "Use HTTPS ou um endereço local."
        );
        let c = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(120))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        let mut req = if let Some(v) = body {
            c.post(url)
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(v)
        } else {
            c.get(url)
        };
        if !self.key.is_empty() {
            req = match self.auth {
                0 => req.bearer_auth(self.key.trim()),
                1 => req.header("x-api-key", self.key.trim()),
                _ => req,
            };
        }
        let response = req
            .send()
            .context("Sem conexão. Confira o endereço e se o provedor está rodando.")?;
        ensure!(
            response.status().is_success(),
            "{} • HTTP {}. Verifique a chave e o modelo.",
            self.name,
            response.status()
        );
        Ok(response.json()?)
    }
    pub fn fetch(&self) -> Result<Vec<String>> {
        let r = self.request("models", None)?;
        let mut models: Vec<_> = r["data"]
            .as_array()
            .context("Lista de modelos inválida.")?
            .iter()
            .filter(|m| {
                m.pointer("/architecture/output_modalities")
                    .and_then(Value::as_array)
                    .is_none_or(|outputs| outputs.iter().any(|v| v == "text"))
            })
            .filter_map(|m| m["id"].as_str().filter(|s| chat_model(s)).map(String::from))
            .collect();
        models.sort();
        models.dedup();
        ensure!(!models.is_empty(), "Nenhum modelo de conversa encontrado.");
        Ok(models)
    }
    pub fn chat_body(&self, model: &str, prompt: &str, messages: &[Message]) -> Result<Vec<u8>> {
        ensure!(self.ready(), "Configure um provedor em Configurações.");
        ensure!(
            self.enabled.iter().any(|id| id == model),
            "Selecione um modelo."
        );
        #[derive(Serialize)]
        struct Entry<'a> {
            role: &'static str,
            content: &'a str,
        }
        #[derive(Serialize)]
        struct Body<'a> {
            model: &'a str,
            messages: Vec<Entry<'a>>,
            stream: bool,
        }
        let mut list = Vec::with_capacity(messages.len().min(32) + 1);
        list.push(Entry {
            role: "system",
            content: prompt,
        });
        for m in messages.iter().skip(messages.len().saturating_sub(32)) {
            if !m.mine && m.text.starts_with(super::super::search::HEADER) {
                continue;
            }
            list.push(Entry {
                role: if m.mine { "user" } else { "assistant" },
                content: &m.text,
            });
        }
        Ok(serde_json::to_vec(&Body {
            model,
            messages: list,
            stream: false,
        })?)
    }
    pub fn reply(&self, body: Vec<u8>) -> Result<String> {
        let response = self.request("chat/completions", Some(body))?;
        Ok(response["choices"][0]["message"]["content"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .context("Resposta vazia do modelo.")?
            .into())
    }
}
