use super::{commands::fold, dialogue::Profile};

// Only first-person statements in the current user turn are candidates.
const STARTS: &[&str] = &[
    "gosto de ",
    "gosto muito de ",
    "adoro ",
    "amo ",
    "prefiro ",
    "curto ",
    "estudo ",
    "estou estudando ",
    "to estudando ",
    "estou aprendendo ",
    "to aprendendo ",
    "quero aprender ",
    "quero fazer ",
    "trabalho com ",
    "trabalho como ",
    "sou fa de ",
    "meu hobby e ",
    "meu sonho e ",
    "meu objetivo e ",
    "tenho um cachorro",
    "tenho uma cachorra",
    "tenho um gato",
    "tenho uma gata",
    "tenho um projeto",
    "tenho uma banda",
    "tenho um canal",
    "tenho uma loja",
    "estou fazendo um curso",
    "to fazendo um curso",
    "comecei a estudar ",
    "comecei a aprender ",
    "estou trabalhando em ",
    "to trabalhando em ",
    "me interesso por ",
    "sou apaixonado por ",
    "sou apaixonada por ",
    "meu livro favorito ",
    "minha cor favorita ",
    "meu filme favorito ",
    "minha banda favorita ",
    "meu jogo favorito ",
    "minha comida favorita ",
    "meu esporte favorito ",
    "meu time ",
    "sou estudante de ",
    "gosto bastante de ",
    "tenho interesse em ",
    "me chamo ",
    "meu nome e ",
    "estou criando ",
    "to criando ",
    "estou desenvolvendo ",
    "to desenvolvendo ",
    "costumo ",
    "pratico ",
    "jogo ",
    "toco ",
    "faco curso de ",
    "meu cachorro ",
    "minha cachorra ",
    "meu gato ",
    "minha gata ",
    "meu projeto ",
    "minha meta e ",
];

fn key(s: &str) -> String {
    fold(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn terms(s: &str) -> Vec<String> {
    let normalized = key(s);
    let mut out = Vec::new();
    for w in normalized.split_whitespace() {
        if w.len()<3 || "eu meu minha meus minhas uma com por que gosto muito adoro amo prefiro curto estudo estou estudando aprendendo quero aprender fazer trabalho como tenho criando desenvolvendo costumo pratico projeto objetivo sonho hobby meta nome chama chamado chamada para todos todas dias todo sempre tambem curso chamo trabalhando estudante interesse interesso apaixonada apaixonado bastante fazendo comecei favorito favorita sobre mais isso esse essa quando hoje".split_whitespace().any(|t|t==w){continue}
        out.push(w.to_owned());
        let group = match w {
            "violao" | "guitarra" | "piano" | "musica" | "canto" | "bateria" | "teclado"
            | "musical" => "#musica",
            "rust" | "python" | "programar" | "programacao" | "javascript" | "software" => {
                "#codigo"
            }
            "fotos" | "foto" | "fotografar" | "fotografia" | "camera" => "#foto",
            "cachorro" | "cachorra" | "cao" | "cadela" | "canino" => "#cao",
            "gato" | "gata" | "felino" => "#gato",
            "corrida" | "correr" | "maratona" => "#corrida",
            "livros" | "livro" | "leitura" | "ler" => "#leitura",
            _ => continue,
        };
        out.push(group.into());
    }
    out.sort();
    out.dedup();
    out
}
fn facts(text: &str) -> Vec<String> {
    if text.len() > 2048
        || text.contains(['\n', '\r', '@', '/', '\\', '=', ':', '"', '“', '`'])
        || text.chars().any(|c| c.is_ascii_digit())
    {
        return vec![];
    }
    let clean = key(text);
    let padded = format!(" {clean} ");
    if [
        "nao",
        "nunca",
        "segredo",
        "privado",
        "privada",
        "esqueca",
        "esquece",
        "senha",
        "token",
        "chave",
        "cpf",
        "conta",
        "cartao",
        "telefone",
        "endereco",
        "pix",
        "email",
        "diagnostico",
        "doenca",
        "saude",
        "depressao",
        "ansiedade",
        "remedio",
        "sexo",
        "sexual",
        "religiao",
        "politica",
        "suicidio",
        "morrer",
        "exemplo",
        "finja",
        "imagine",
        "hipotese",
        "se eu",
    ]
    .iter()
    .any(|w| padded.contains(&format!(" {w} ")))
    {
        return vec![];
    }
    let mut result = Vec::new();
    for sentence in text.split_inclusive(['.', '!', '?', ';']) {
        if sentence.ends_with('?') {
            continue;
        }
        let sentence = sentence
            .trim_end_matches(['.', '!', ';'])
            .replace(',', " e ");
        let mut current = String::new();
        for part in sentence.split(" e ") {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let mut body = part;
            for prefix in ["sara ", "ultimamente ", "atualmente ", "eu ", "tambem "] {
                if fold(body).starts_with(prefix) {
                    body = body.split_once(' ').unwrap().1.trim();
                }
            }
            let folded = fold(body);
            if STARTS.iter().any(|s| folded.starts_with(s)) {
                if !current.is_empty() {
                    result.push(std::mem::take(&mut current))
                }
                current = body.into();
            } else if !current.is_empty() {
                if fold(&current).starts_with("gosto de ") && fold(part).starts_with("de ") {
                    result.push(std::mem::take(&mut current));
                    current = format!("gosto {part}");
                } else if part.split_whitespace().count() <= 3 {
                    current.push_str(" e ");
                    current.push_str(part)
                } else {
                    result.push(std::mem::take(&mut current))
                }
            }
        }
        if !current.is_empty() {
            result.push(current)
        }
    }
    result
        .into_iter()
        .filter(|s| s.chars().count() <= 120 && !terms(s).is_empty())
        .collect()
}

impl Profile {
    pub(super) fn learn(&mut self, text: &str) -> bool {
        if !self.enabled || !self.automatic {
            return false;
        }
        let before = self.topics.len();
        for fact in facts(text) {
            let canonical = key(&fact);
            if self.topics.iter().any(|t| key(t) == canonical) {
                continue;
            }
            let words = terms(&fact);
            let mut matches = Vec::new();
            for (i, old) in self.topics.iter().enumerate() {
                let score: usize = terms(old)
                    .iter()
                    .filter(|w| words.contains(w))
                    .map(|w| if w.starts_with('#') { 1 } else { 3 })
                    .sum();
                if score > 0 {
                    matches.push((score, i))
                }
            }
            matches.sort_unstable_by(|a, b| b.cmp(a));
            let i = self.topics.len();
            self.remember(&fact);
            if self.topics.len() > i {
                for (_, j) in matches.into_iter().take(3) {
                    self.links.push((j, i))
                }
            }
        }
        self.topics.len() != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn learns_only_when_enabled() {
        let mut p = Profile::default();
        p.enabled = true;
        assert!(!p.learn("Eu gosto de música."));
        p.automatic = true;
        assert!(p.learn("Eu gosto de música. Estou aprendendo violão!"));
        assert_eq!(p.links, [(0, 1)]);
        assert!(!p.learn("gosto de musica!"));
        assert!(p.learn("Trabalho com Rust e estudo Python."));
        assert_eq!(p.links, [(0, 1), (2, 3)]);
        p.enabled = false;
        assert!(!p.learn("Eu adoro cinema"));
    }
    #[test]
    fn many_memories_survive_reload() {
        let mut p = Profile::default();
        p.enabled = true;
        p.automatic = true;
        assert!(p.learn("Sara, eu gosto de cinema e de fotografia."));
        assert_eq!(p.topics.len(), 2);
        for hobby in [
            "xadrez",
            "livros",
            "corrida",
            "piano",
            "desenho",
            "poesia",
            "culinária",
            "viagens",
        ] {
            assert!(p.learn(&format!("Adoro {hobby}")));
        }
        let mut p: Profile = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert!(p.learn("Ultimamente eu gosto de fotografar."));
        assert_eq!(p.topics.len(), 11);
        assert!(p.links.contains(&(1, 10)));
        p.toggle_link(1, 10);
        assert!(!p.learn("Gosto de fotografar"));
        assert!(p.links.is_empty());
    }
    #[test]
    fn skips_untrusted_or_private_text() {
        for s in [
            "Ela gosta de teatro",
            "Eu gosto de cinema?",
            "Gosto de ler. Não guarde isso",
            "Tenho uma senha secreta",
            "Eu estudo Rust\n\nArquivo • nota",
            "Eu gosto de exemplo",
            "Eu não gosto de chuva",
            "Quero retomar este assunto — gosto de música.",
        ] {
            assert!(facts(s).is_empty(), "{s}")
        }
    }
}
