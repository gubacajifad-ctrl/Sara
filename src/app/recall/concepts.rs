// Semantic cues for Brazilian Portuguese. No remote requests or full-chat indexing.
pub(super) fn concept(w: &str) -> Option<&'static str> {
    direct(w).or_else(|| {
        let singular = w.strip_suffix('s').unwrap_or(w);
        if singular != w
            && let Some(group) = direct(singular)
        {
            return Some(group);
        }
        for suffix in ["zinho", "zinha", "inho", "inha"] {
            if let Some(root) = singular.strip_suffix(suffix) {
                return direct(root)
                    .or_else(|| direct(&format!("{root}o")))
                    .or_else(|| direct(&format!("{root}a")));
            }
        }
        None
    })
}
fn direct(w: &str) -> Option<&'static str> {
    Some(match w {
        "banda" | "ensaio" | "violao" | "violoes" | "guitarra" | "guitarrista" | "piano" | "pianista" | "musica"
        | "musicas" | "musico" | "musical" | "musicais" | "cantar" | "bateria" | "teclado"
        | "instrumento" | "instrumentos" | "acordes" | "acorde" | "partitura" | "melodia"
        | "ukulele" | "violino" | "flauta" | "saxofone" | "solfejo" | "riff" | "cifras" => {
            "#musica"
        }
        "rust" | "python" | "programar" | "programacao" | "javascript" | "software" | "codigo"
        | "compilador" | "algoritmos" | "programador" | "programadora" | "desenvolvedor"
        | "desenvolvedora" | "debug" | "typescript" | "java" | "backend" | "frontend" => "#codigo",
        "fotos" | "foto" | "fotografar" | "fotografia" | "fotografo" | "fotografa"
        | "fotografias" | "camera" | "retratos" | "retrato" | "enquadramento" | "obturador"
        | "lentes" => "#foto",
        "cachorro" | "cachorra" | "cao" | "cadela" | "canino" | "caes" | "cachorrinho"
        | "cachorrinha" | "latir" | "latindo" | "late" | "latido" | "latidos" => "#cao",
        "gato" | "gata" | "felino" | "felina" | "gatinho" | "gatinha" | "gatos" | "mia"
        | "miado" | "miando" | "ronronar" => "#gato",
        "corrida" | "corridas" | "correr" | "maratona" | "corredora" | "trote" | "pace"
        | "quilometros" | "jogging" => "#corrida",
        "livros" | "livro" | "leitura" | "ler" | "leitor" | "leitora" | "literatura"
        | "romances" | "romance" | "biblioteca" | "literario" => "#leitura",
        "cozinhar" | "cozinha" | "cozinheiro" | "cozinheira" | "culinaria" | "receitas"
        | "receita" | "jantar" | "almoco" | "gastronomia" | "confeitaria" | "assado" | "assar"
        | "pratos" | "bolo" | "sobremesa" | "biscoito" | "torta" | "paes" | "panificacao"
        | "confeitar" | "massas" => "#cozinha",
        "viajar" | "viagem" | "viagens" | "viajando" | "turismo" | "viajo" | "viajante"
        | "passagens" | "mochilao" => "#viagem",
        "idioma" | "idiomas" | "linguas" | "pronuncia" | "ingles" | "frances" | "espanhol"
        | "italiano" | "alemao" | "mandarim" | "japones" | "fluencia" | "vocabulario"
        | "conversacao" => "#idioma",
        "profissao" | "ocupacao" | "emprego" | "carreira" | "oficio" => "#trabalho",
        "jardinagem" | "jardim" | "horta" | "plantas" | "vasos" | "plantar" | "mudas" | "regar"
        | "cultivar" | "adubo" | "suculentas" => "#jardim",
        "xadrez" | "enxadrista" | "roque" | "xeque" | "peoes" => "#xadrez",
        "desenhar" | "desenho" | "desenhos" | "esboco" | "esbocos" | "ilustrar" | "ilustracao"
        | "desenhista" | "croqui" | "rabiscos" => "#desenho",
        "poupar" | "economizar" | "poupanca" | "grana" | "dinheiro" | "financas" | "orcamento" => {
            "#poupar"
        }
        "skate" | "skateboard" | "skatista" | "ollie" | "kickflip" | "manobra" => "#skate",
        "pedalar" | "ciclismo" | "bike" | "bicicleta" | "ciclista" => "#bike",
        "nadar" | "natacao" | "nado" | "piscina" => "#natacao",
        "academia" | "musculacao" | "hipertrofia" | "halteres" => "#academia",
        "filme" | "filmes" | "cinema" | "cinefilo" => "#cinema",
        "pintura" | "pintar" | "aquarela" | "pinceis" | "tintas" => "#pintura",
        _ => return None,
    })
}

pub(super) fn ambiguous(s: &str, w: &str) -> bool {
    let has = |options: &[&str]| options.iter().any(|x| s.contains(x));
    match w {
        "manobra" | "manobras" => !has(&["trein", "pratic", "skate", "pista", "rampa"]),
        "teclado" | "bateria" | "camera" => has(&[
            "celular",
            "notebook",
            "computador",
            "laptop",
            "smartphone",
            "carregador",
            "iphone",
            "mouse",
            "usb",
            "parou de funcionar",
            "do carro",
            "descarreg",
            "webcam",
            "de seguranca",
        ]),
        "corrida" => has(&[
            "eleitoral",
            "politica",
            "presidencial",
            "espacial",
            "armamentista",
            "de taxi",
            "de uber",
        ]),
        "gato" => has(&["eletric", "de energia", "de luz", "de internet"]),
        "codigo" => has(&[
            "postal",
            "de barras",
            "penal",
            "civil",
            "de defesa",
            "de verificacao",
            "de seguranca",
            "de acesso",
            "de transito",
        ]),
        "receita" => has(&["federal", "medica", "imposto", "tribut"]),
        "romance" => has(&["relacionamento", "namor", "amoroso"]),
        "ler" => has(&["arquivo", "mensagem", "erro", "email", "documento", "tela"]),
        _ => false,
    }
}
