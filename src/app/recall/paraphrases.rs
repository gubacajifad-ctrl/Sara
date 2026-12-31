use crate::app::data::{Chat, Data, Message};
const FACTS: &[&str] = &[
    "Estou aprendendo violão",
    "Meu cachorro se chama Bento",
    "Estou estudando Python",
    "Gosto de fotografia",
    "Pratico corrida",
    "Adoro livros",
    "Gosto de cozinhar",
    "Meu sonho é conhecer o Japão",
    "Estou aprendendo inglês",
    "Trabalho como professor",
    "Meu gato se chama Nino",
    "Gosto de jardinagem",
    "Jogo xadrez",
    "Gosto de desenhar",
    "Minha meta é economizar dinheiro",
    "Me chamo Bia",
];
const CASES: &[(usize, &str)] = &[
    (0, "Como faço para trocar as cordas do meu instrumento?"),
    (0, "Quero praticar uns acordes, por onde começo?"),
    (1, "Qual o nome do meu cão?"),
    (1, "Como se chama meu amigo de quatro patas que late?"),
    (2, "Como praticar programação em casa?"),
    (2, "Quero melhorar meu código, o que devo treinar?"),
    (3, "Alguma ideia de enquadramento para retratos?"),
    (3, "Queria tirar fotos melhores"),
    (4, "Como melhorar meu ritmo nos cinco quilômetros?"),
    (4, "Vou correr amanhã, alguma sugestão?"),
    (5, "Que romance você me recomenda para ler?"),
    (5, "Quero voltar ao hábito da leitura"),
    (6, "O que posso preparar para o jantar?"),
    (6, "Tem alguma receita simples pra mim?"),
    (7, "Lembra pra onde eu queria viajar?"),
    (8, "Como praticar a pronúncia no idioma que estudo?"),
    (9, "Qual era a minha profissão?"),
    (10, "Quem é o bichinho que mia aqui em casa?"),
    (11, "Preciso de ideias pra cuidar das plantas"),
    (12, "Como evitar um xeque-mate rápido?"),
    (13, "Queria melhorar meus esboços a lápis"),
    (14, "Lembra do meu plano de poupar grana?"),
    (15, "Como eu me chamo?"),
    (15, "Lembra de como me chamo?"),
];
const NEG: &[&str] = &[
    "Qual a capital da Austrália?",
    "A bateria do meu celular acabou",
    "Meu teclado parou de funcionar",
    "Como limpar a câmera do notebook?",
    "Tenho uma dúvida",
    "Como está o tempo?",
    "O que é uma corrida eleitoral?",
    "Tem um gato na rede elétrica",
    "O que é uma linguagem corporal?",
    "Pode me explicar juros compostos?",
    "Quais são as cores do arco-íris?",
    "Como fechar um programa travado?",
    "Sem memória, vamos falar de Python",
    "Não guarde, quero ver fotos",
    "Me ajuda com essa tarefa?",
    "Qual o código postal de Lisboa?",
];
#[test]
fn cross_chat_battery() {
    let mut d = Data::default();
    d.profile.enabled = true;
    d.profile.automatic = true;
    d.profile.recall = true;
    for &f in FACTS {
        d.chats[0].messages.push(Message {
            mine: true,
            text: f.into(),
        });
        assert!(d.profile.learn(f), "{f}");
    }
    let mut d: Data = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    let mut ok = 0;
    let mut extra = 0;
    let mut wrong = 0;
    for (expected, q) in CASES
        .iter()
        .copied()
        .chain(NEG.iter().map(|q| (usize::MAX, *q)))
    {
        let id = d.chats.len();
        d.chats.push(Chat::default());
        d.chats[id].messages.push(Message {
            mine: true,
            text: q.into(),
        });
        let hits = d.profile.relevant(q);
        let payload: serde_json::Value =
            serde_json::from_slice(&d.reply_body(id, &hits).unwrap()).unwrap();
        let msgs = payload["messages"].as_array().unwrap();
        assert_eq!(msgs.len(), 2);
        let content = msgs[1]["content"].as_str().unwrap();
        assert!(content.ends_with(q));
        for h in &hits {
            assert!(content.contains(h))
        }
        if expected == usize::MAX {
            if !hits.is_empty() {
                wrong += 1;
                println!("FP {q} {hits:?}")
            }
        } else {
            let found = hits.iter().any(|h| h == FACTS[expected]);
            ok += usize::from(found);
            extra += hits.len() - usize::from(found);
            if !found || hits.len() > 1 {
                println!("CASE {expected} {q} {hits:?}")
            }
        }
    }
    println!(
        "BATTERY {ok}/{} extra={extra} false={wrong}/{}",
        CASES.len(),
        NEG.len()
    );
    assert_eq!((ok, extra, wrong), (CASES.len(), 0, 0));
}

#[test]
fn additional_associations() {
    let cases = [
        (
            "Estou aprendendo a tocar violão",
            "O que eu poderia fazer para relaxar hoje?",
        ),
        (
            "Gosto de fotografar pássaros",
            "Me dá dicas para escolher lentes?",
        ),
        ("Toco piano", "Consigo treinar com partitura?"),
        ("Gosto de pedalar", "Quais acessórios levo na bicicleta?"),
        ("Pratico natação", "Alguma dica pra treinar na piscina?"),
        ("Gosto de pintar", "Que pincéis seriam bons pra mim?"),
        ("Estudo francês", "Como posso praticar conversação?"),
        (
            "Tenho uma gata chamada Mel",
            "Você se lembra da minha felina?",
        ),
        (
            "Meu cachorro se chama Tito",
            "Você sabe o nome do meu cãozinho?",
        ),
        (
            "Adoro andar de skate",
            "Alguma sugestão de manobra pra treinar?",
        ),
        ("Gosto de preparar bolos", "Alguma receita pra mim?"),
        ("Gosto de ler ficção", "Me sugere um livro?"),
    ];
    for (fact, q) in cases {
        let mut p = super::Profile::default();
        p.enabled = true;
        p.recall = true;
        p.remember(fact);
        p.remember("Assunto reservado");
        assert_eq!(p.relevant(q), [fact], "{q}");
    }
}
