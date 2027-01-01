use super::{commands::fold, data::Data};

// Only exact requests can affect style. Never copy arbitrary text into instructions.
fn signal(text: &str) -> Option<(usize, i8)> {
    if text.len() > 100 || text.contains(['\n', '\r']) {
        return None;
    }
    let t = fold(text);
    let t = t
        .trim_matches(|c: char| !c.is_alphanumeric())
        .trim_start_matches("sara, ")
        .trim_start_matches("por favor, ");
    Some(match t {
        "sem listas"
        | "sem lista"
        | "nao use listas"
        | "prefiro texto corrido"
        | "responda em texto corrido" => (0, -1),
        "use listas" | "em topicos" | "prefiro topicos" | "responda em topicos" => (0, 1),
        "menos emojis" | "sem emojis" | "nao use emojis" | "sem emoji" => (1, -1),
        "use emojis" | "mais emojis" => (1, 1),
        "mais informal" | "fale mais informalmente" | "pode usar girias" => (2, 1),
        "sem girias" | "mais formal" | "seja mais formal" => (2, -1),
        _ => return None,
    })
}
impl Data {
    pub(super) fn reflect(&self, id: usize) -> Option<String> {
        let p = &self.profile;
        if !(self.adapt && p.enabled && p.reflection && p.recall) {
            return None;
        }
        let chat = self.chats.get(id)?;
        let last = &chat.messages.last()?.text;
        if last.len() > 4096 || last.contains('\n') {
            return None;
        }
        let current = fold(last);
        if [
            "sem memoria",
            "nao use",
            "nao guarde",
            "nao lembre",
            "sem usar memoria",
        ]
        .iter()
        .any(|s| current.contains(s))
        {
            return None;
        }
        let mut votes = [0i16; 3];
        let mut recent = [0i8; 3];
        for c in std::iter::once(chat)
            .chain(self.chats.iter().rev().filter(|c| !std::ptr::eq(*c, chat)))
            .take(8)
        {
            for m in c.messages.iter().rev().take(32).filter(|m| m.mine) {
                if let Some((i, d)) = signal(&m.text) {
                    if recent[i] == 0 {
                        recent[i] = d;
                    }
                    votes[i] += d as i16;
                }
            }
        }
        let mut out = String::new();
        for (i, (yes, no)) in [
            ("Use tópicos.", "Prefira texto corrido."),
            ("Use emojis com moderação.", "Evite emojis."),
            ("Use linguagem informal.", "Evite gírias."),
        ]
        .iter()
        .enumerate()
        {
            if votes[i] * recent[i] as i16 >= 2 {
                out.push_str(if recent[i] > 0 { yes } else { no });
                out.push(' ');
            }
        }
        (!out.is_empty()).then(||format!("\nPreferências recorrentes de estilo, somente se compatíveis com o pedido atual: {out}"))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::data::Message;
    #[test]
    fn repeated_requests_only() {
        let mut d = Data::default();
        d.profile.enabled = true;
        d.profile.recall = true;
        d.profile.reflection = true;
        let msg = |mine, text: &str| Message {
            mine,
            text: text.into(),
        };
        d.chats[0].messages = vec![
            msg(true, "sem listas"),
            msg(false, "sem listas"),
            msg(true, "texto privado sem listas"),
        ];
        assert!(d.reflect(0).is_none());
        d.chats.push(Default::default());
        d.chats[1].messages = vec![msg(true, "Prefiro texto corrido!"), msg(true, "oi")];
        let rule = d.reflect(1).unwrap();
        assert!(rule.contains("texto corrido") && !rule.contains("privado"));
        d.profile.recall = false;
        assert!(d.reflect(1).is_none());
        d.profile.recall = true;
        for t in ["sem memória", "use listas"] {
            d.chats[1].messages.push(msg(true, t));
            assert!(d.reflect(1).is_none());
        }
    }
    #[test]
    fn time_travel() {
        let mut d = Data::default();
        let p = &mut d.profile;
        p.enabled = true;
        p.recall = true;
        p.automatic = true;
        assert!(p.learn("Eu moro em Recife."));
        assert!(p.learn("Agora eu moro em Salvador."));
        assert_eq!(p.relevant("Onde eu moro?"), ["moro em Salvador"]);
        assert!(p.relevant("Onde eu morava antes?")[0].contains("Recife"));
        assert!(p.relevant("Fale sobre Recife").is_empty());
        assert!(p.learn("Moro em Recife"));
        assert_eq!(p.relevant("Onde moro?"), ["Moro em Recife"]);
        p.remove_topic(0);
        let p: super::super::dialogue::Profile =
            serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert!(p.expired(0) && !p.expired(1));
        assert!(p.relevant("Onde eu morava antes?")[0].contains("Salvador"));
    }
}
#[cfg(test)]
mod integration {
    use super::*;
    use crate::app::data::Message;
    #[test]
    fn restart_and_cost() {
        let mut d = Data::default();
        d.profile.enabled = true;
        d.profile.recall = true;
        d.profile.reflection = true;
        d.profile.automatic = true;
        for text in [
            "Estou aprendendo violão",
            "Entrei numa banda",
            "Minha cor favorita é azul",
            "Minha cor favorita é verde",
        ] {
            assert!(d.profile.learn(text));
        }
        assert!(d.profile.links.contains(&(0, 1)));
        assert!(!d.profile.learn("não guarde, moro em Santos"));
        assert!(
            d.profile
                .relevant("Como posso praticar para o ensaio?")
                .len()
                >= 2
        );
        d.chats = (0..8)
            .map(|_| {
                let mut chat = super::super::data::Chat::default();
                chat.messages = vec![
                    Message {
                        mine: true,
                        text: "Sem emojis".into()
                    };
                    32
                ];
                chat
            })
            .collect();
        let mut d: Data = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert!(d.profile.expired(2));
        let hits = d.profile.relevant("Qual minha cor favorita?");
        assert_eq!(hits, ["Minha cor favorita é verde"]);
        d.chats[0].messages.push(Message {
            mine: true,
            text: "Bom dia".into(),
        });
        assert!(
            String::from_utf8(d.reply_body(0, &[]).unwrap())
                .unwrap()
                .contains("Evite emojis")
        );
        let at = std::time::Instant::now();
        for _ in 0..1000 {
            std::hint::black_box(d.reflect(0));
        }
        println!(
            "256 mensagens, média por reflexão {:?}",
            at.elapsed() / 1000
        );
    }
}
