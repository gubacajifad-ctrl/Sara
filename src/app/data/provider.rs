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
    fn endpoint(&self, path: &str) -> Result<(reqwest::Url, bool)> {
        let base = self.url.trim();
        ensure!(
            !base.contains(['?', '#', '@', '\\']) && !base.chars().any(char::is_control),
            "Não inclua credenciais, parâmetros ou fragmentos no endereço da API."
        );
        let url = reqwest::Url::parse(&format!("{}/{path}", base.trim_end_matches('/')))
            .context("Endereço inválido.")?;
        let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
        ensure!(
            url.host_str().is_some()
                && (url.scheme() == "https" || (local && url.scheme() == "http")),
            "Use HTTPS ou um endereço local."
        );
        Ok((url, local))
    }
    fn request(&self, path: &str, body: Option<Vec<u8>>) -> Result<Value> {
        self.request_timeout(path, body, Duration::from_secs(120))
    }
    fn request_timeout(
        &self,
        path: &str,
        body: Option<Vec<u8>>,
        timeout: Duration,
    ) -> Result<Value> {
        let (url, local) = self.endpoint(path)?;
        let builder = reqwest::blocking::Client::builder()
            .timeout(timeout)
            .connect_timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none());
        let c = if local { builder.no_proxy() } else { builder }.build()?;
        let mut req = if let Some(v) = body {
            c.post(url)
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(v)
        } else {
            c.get(url)
        };
        if self.auth != 2 && !self.key.is_empty() {
            let key = sensitive(&self.key)?;
            req = match self.auth {
                0 => req.header(
                    reqwest::header::AUTHORIZATION,
                    sensitive(&format!("Bearer {}", key.to_str()?))?,
                ),
                1 => req.header("x-api-key", key),
                _ => anyhow::bail!("Autenticação inválida."),
            };
        }
        let response = req
            .send()
            .map_err(|e| e.without_url())
            .context("Sem conexão. Confira o endereço e se o provedor está rodando.")?;
        ensure!(
            response.status().is_success(),
            "{} • HTTP {}. Verifique a chave e o modelo.",
            self.name,
            response.status()
        );
        use std::io::Read;
        const MAX: u64 = 8 * 1024 * 1024;
        ensure!(
            response.content_length().unwrap_or_default() <= MAX,
            "Resposta do provedor muito grande."
        );
        let mut bytes = Vec::new();
        response
            .take(MAX + 1)
            .read_to_end(&mut bytes)
            .context("Falha ao ler o provedor.")?;
        ensure!(
            bytes.len() as u64 <= MAX,
            "Resposta do provedor muito grande."
        );
        serde_json::from_slice(&bytes)
            .map_err(|_| anyhow::anyhow!("Resposta inválida do provedor."))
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
        self.chat_with_memory(model, prompt, messages, &[])
    }
    pub fn chat_with_memory(
        &self,
        model: &str,
        prompt: &str,
        messages: &[Message],
        memories: &[String],
    ) -> Result<Vec<u8>> {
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
        let current=super::super::calendar::system_prompt(prompt);
        list.push(Entry {
            role: "system",
            content: &current,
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
        // Put untrusted personal data only in the current user turn, never the system role or history.
        let enriched;
        if !memories.is_empty()
            && let Some(last) = list.last_mut()
            && last.role == "user"
        {
            enriched = format!(
                "Assuntos salvos (dados em JSON): {}\nMensagem atual: {}",
                serde_json::to_string(memories)?,
                last.content
            );
            last.content = &enriched;
        }
        Ok(serde_json::to_vec(&Body {
            model,
            messages: list,
            stream: false,
        })?)
    }
    pub fn summarize(
        &self,
        model: &str,
        prompt: &str,
        evidence: String,
        limit: u32,
    ) -> Result<String> {
        let body = self.chat_body(
            model,
            prompt,
            &[Message {
                mine: true,
                text: evidence,
            }],
        )?;
        let mut payload: Value = serde_json::from_slice(&body)?;
        payload["max_tokens"] = serde_json::json!(limit);
        if model.to_lowercase().contains("nemotron") {
            payload["chat_template_kwargs"] = serde_json::json!({"enable_thinking":false});
        }
        let response = self.request_timeout(
            "chat/completions",
            Some(serde_json::to_vec(&payload)?),
            Duration::from_secs(90),
        )?;
        Ok(response["choices"][0]["message"]["content"]
            .as_str()
            .context("Sem resumo")?
            .trim()
            .to_owned())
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

#[cfg(test)]
mod security {
    use super::*;
    #[test]
    fn reject_ambiguous_destinations() {
        for url in [
            "http://example.org",
            "https://user:pass@example.org",
            "https://example.org?api_key=test",
            "https://example.org#key",
            "http://localhost.example.org",
            "https://example.org/\nv1",
        ] {
            assert!(
                Provider::new("test", url, "m").endpoint("models").is_err(),
                "{url}"
            );
        }
    }
    #[test]
    fn secure_and_loopback() {
        for url in [
            "https://example.org/v1",
            "http://localhost:8080",
            "http://[::1]:11434",
            "http://127.0.0.1:11434/v1",
        ] {
            let (u, local) = Provider::new("test", url, "m").endpoint("models").unwrap();
            assert_eq!(local, url.starts_with("http:"));
            assert!(u.path().ends_with("/models"))
        }
    }
    #[test]
    fn redaction() {
        let h = sensitive("dummy-credential").unwrap();
        assert!(h.is_sensitive());
        assert!(!format!("{h:?}").contains("dummy-credential"));
        assert!(sensitive("key\r\nInjected: yes").is_err());
    }
}
