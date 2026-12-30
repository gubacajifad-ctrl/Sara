use super::{
    agenda::{self, Repeat},
    daily::{Kind, Note, duration},
    data::Data,
};
use chrono::NaiveDateTime;

pub(super) fn fold(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        result.push(match c {
            'ã' | 'â' | 'á' | 'à' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            other => other,
        });
    }
    result
}
fn split<'a>(text: &'a str, pattern: &str) -> Option<(&'a str, &'a str)> {
    let normalized = fold(text);
    let pos = normalized.find(pattern)?;
    let mut it = text.char_indices();
    let start = it.nth(normalized.get(..pos)?.chars().count())?.0;
    let end = text[start..]
        .char_indices()
        .nth(pattern.chars().count())
        .map_or(text.len(), |(i, _)| start + i);
    Some((text[..start].trim(), text[end..].trim()))
}
fn seconds(s: &str) -> Option<i64> {
    let words = s.split_whitespace();
    for (value, unit) in words.clone().zip(words.skip(1)) {
        if let Some(n) = agenda::number(value) {
            let scale = match unit {
                "segundo" | "segundos" | "s" => 1,
                "minuto" | "minutos" | "min" => 60,
                "hora" | "horas" => 3600,
                _ => continue,
            };
            return Some(if value == "meia" && scale == 3600 {
                1800
            } else {
                i64::from(n) * scale
            });
        }
    }
    None
}
fn after_words(mut text: &str, n: usize) -> &str {
    for _ in 0..n {
        let Some((_, tail)) = text.split_once(char::is_whitespace) else {
            return "";
        };
        text = tail.trim_start();
    }
    text
}
fn find_one<'a>(
    items: impl Iterator<Item = (usize, &'a str)>,
    query: &str,
) -> Result<usize, String> {
    let key = fold(query);
    let found: Vec<_> = items
        .filter(|(_, v)| !key.is_empty() && fold(v).contains(&key))
        .collect();
    match found.as_slice() {
        [(i, _)] => Ok(*i),
        [] => Err("Não encontrei esse item.".into()),
        _ => Err("Encontrei mais de um item. Use um nome mais específico.".into()),
    }
}
pub fn run(data: &mut Data, text: &str, now: NaiveDateTime) -> Option<String> {
    if text.contains('\n') || text.len() > 4096 {
        return None;
    }
    let mut raw = text.trim().trim_end_matches(['.', '?', '!']);
    let mut key = fold(raw);
    for prefix in [
        "oi",
        "sara",
        "por favor",
        "eu quero",
        "voce pode",
        "pode",
        "quero",
        "me",
        "mostre",
        "mostra",
        "o",
    ] {
        if key
            .strip_prefix(prefix)
            .is_some_and(|tail| tail.starts_with([' ', ',']))
        {
            let n = prefix.split_whitespace().count();
            raw = after_words(raw, n);
            let consumed = key.len() - after_words(&key, n).len();
            key.drain(..consumed);
        }
    }
    // Whisper sometimes splits “anote” into “a nota” before a category.
    if key.starts_with("a nota ") && key.contains(" na categoria ") {
        raw = after_words(raw, 1);
        key.drain(..2);
    }
    let today = now.date();
    let daily = &mut data.daily;
    if matches!(
        key.as_str(),
        "resumo diario"
            | "resumo do dia"
            | "meu dia"
            | "como esta meu dia"
            | "agenda de hoje"
            | "previsao do tempo"
            | "qual a previsao do tempo"
    ) {
        return Some(data.summary(now));
    }
    for (label, value) in [
        ("modo companhia", &mut daily.companion),
        ("avisos de bateria", &mut daily.prefs.battery),
        ("avisos de downloads", &mut daily.prefs.downloads),
        ("lembretes de descanso", &mut daily.prefs.breaks),
    ] {
        for (prefix, on) in [
            ("ative", true),
            ("ativar", true),
            ("ligar", true),
            ("desative", false),
            ("desativar", false),
            ("desligar", false),
        ] {
            if key == format!("{prefix} {label}")
                || key == format!("{prefix} o {label}")
                || key == format!("{prefix} os {label}")
            {
                *value = on;
                return Some(format!(
                    "{label} • {}",
                    if on { "ativado" } else { "desativado" }
                ));
            }
        }
    }
    if key.starts_with("mover nota ") || key.starts_with("mova a nota ") {
        let Some((query, category)) = split(
            after_words(raw, if key.starts_with("mova ") { 3 } else { 2 }),
            " para ",
        )
        .filter(|(_, v)| !v.is_empty()) else {
            return Some("Diga “mover nota café para Mercado”.".into());
        };
        let index = find_one(
            daily
                .notes
                .iter()
                .enumerate()
                .map(|(i, n)| (i, n.text.as_str())),
            query,
        );
        return Some(
            index
                .map(|i| {
                    daily.notes[i].group = category.into();
                    format!("Nota movida para {category}.")
                })
                .unwrap_or_else(|e| e),
        );
    }
    if let Some((_, v)) = split(raw, "editar nota ")
        .filter(|(before, _)| before.is_empty())
        .or_else(|| split(raw, "edite a nota ").filter(|(a, _)| a.is_empty()))
    {
        let Some((old, new)) = split(v, " para ").filter(|(_, n)| !n.is_empty()) else {
            return Some("Diga “editar nota café para comprar café”.".into());
        };
        let index = find_one(
            daily
                .notes
                .iter()
                .enumerate()
                .map(|(i, n)| (i, n.text.as_str())),
            old,
        );
        return Some(
            index
                .map(|i| {
                    daily.notes[i].text = new.into();
                    "Nota atualizada.".into()
                })
                .unwrap_or_else(|e| e),
        );
    }
    if matches!(
        key.as_str(),
        "minhas notas" | "listar notas" | "minhas anotacoes" | "listar anotacoes"
    ) || key.starts_with("buscar nota")
        || key.starts_with("consultar nota")
    {
        let q = after_words(&key, 2);
        let lines: Vec<_> = daily
            .notes
            .iter()
            .filter(|n| fold(&format!("{} {}", n.group, n.text)).contains(q))
            .map(|n| format!("{} • {}", n.group, n.text))
            .collect();
        return Some(if lines.is_empty() {
            "Nenhuma nota encontrada.".into()
        } else {
            lines.join("\n")
        });
    }
    let verb = key.split_whitespace().next()?;
    if matches!(
        verb,
        "iniciar"
            | "inicie"
            | "inici"
            | "comece"
            | "agendar"
            | "comecar"
            | "crie"
            | "cri"
            | "criar"
            | "cria"
            | "adicione"
            | "adicionar"
            | "marque"
            | "agende"
            | "defina"
            | "coloque"
            | "ligue"
            | "inicia"
            | "faca"
            | "registre"
            | "registrar"
    ) {
        raw = after_words(raw, 1);
        if matches!(
            fold(raw).split_whitespace().next(),
            Some("um" | "uma" | "o" | "a")
        ) {
            raw = after_words(raw, 1);
        }
        key = fold(raw);
    }
    let first = key.split_whitespace().next()?.trim_end_matches(':');
    let rest = after_words(raw, 1);
    if matches!(first, "nota" | "anotacao" | "anote" | "anota") {
        if matches!(
            fold(rest).split_whitespace().next(),
            Some("tarefa" | "lembrete" | "uma" | "um")
        ) && first.starts_with("anot")
            && agenda::parse(text, now).is_some()
        {
            return None;
        }
        let (body, group) =
            split(rest, " na categoria ").unwrap_or((rest, &daily.prefs.note_group));
        if body.is_empty() {
            return Some("O que devo anotar?".into());
        }
        daily.notes.push(Note {
            text: body.strip_prefix("de ").unwrap_or(body).into(),
            group: group.into(),
        });
        return Some(format!("Anotei em {group}."));
    }
    if matches!(
        first,
        "cronometro"
            | "pausar"
            | "pause"
            | "parar"
            | "pare"
            | "zerar"
            | "zere"
            | "retomar"
            | "retome"
            | "consultar"
    ) && key.split_whitespace().last() == Some("cronometro")
    {
        match first {
            "pausar" | "pause" | "parar" | "pare" => {
                daily.elapsed = daily.watch(now);
                daily.watch_start = None;
            }
            "zerar" | "zere" => {
                daily.elapsed = 0;
                daily.watch_start = None;
            }
            "consultar" => {}
            _ => {
                daily.watch_start.get_or_insert(now);
            }
        }
        return Some(format!("Cronômetro • {}", duration(daily.watch(now))));
    }
    if matches!(
        first,
        "pausar" | "pause" | "retomar" | "retome" | "cancelar" | "cancele" | "parar" | "pare"
    ) && matches!(
        key.split_whitespace().last(),
        Some("pomodoro" | "temporizador" | "timer")
    ) {
        let timer = key.ends_with("temporizador") || key.ends_with("timer");
        let mut items = data.tasks.iter_mut().filter(|t| {
            !t.seen && !t.done && t.extra.kind.countdown() && (t.extra.kind == Kind::Timer) == timer
        });
        let Some(t) = items.next() else {
            return Some("Não há contagem ativa.".into());
        };
        if items.next().is_some() {
            return Some("Escolha a contagem em Dia a dia › Foco.".into());
        }
        if matches!(first, "cancelar" | "cancele" | "parar" | "pare") {
            t.done = true;
            return Some("Contagem cancelada.".into());
        }
        if first.starts_with("ret") == t.extra.paused.is_some() {
            t.pause_resume(now);
        }
        return Some(format!(
            "{} • {}",
            t.extra.kind.label(),
            duration(t.remaining(now))
        ));
    }
    if matches!(first, "timer" | "temporizador" | "pomodoro") {
        let kind = if first == "pomodoro" {
            Kind::Focus
        } else {
            Kind::Timer
        };
        let secs = if rest.is_empty() {
            i64::from(if kind == Kind::Focus {
                daily.prefs.focus
            } else {
                daily.prefs.timer
            }) * 60
        } else if let Some(s) = seconds(&key) {
            s
        } else {
            return Some("Informe a duração, por exemplo, cinco minutos.".into());
        };
        return Some(data.countdown(kind, secs, now));
    }
    if matches!(
        first,
        "concluir" | "conclua" | "conclui" | "completei" | "concluido"
    ) {
        let name = rest.trim_start_matches("a ").trim_start_matches("o ");
        let kind = fold(name);
        let habit = kind.starts_with("habito ");
        if habit || kind.starts_with("tarefa ") {
            let index = find_one(
                data.tasks
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| {
                        !t.done
                            && if habit {
                                t.extra.kind == Kind::Habit
                            } else {
                                t.extra.kind == Kind::Regular && !t.reminder
                            }
                    })
                    .map(|(i, t)| (i, t.title.as_str())),
                after_words(name, 1),
            );
            return Some(
                index
                    .map(|i| {
                        let t = &mut data.tasks[i];
                        if habit {
                            if !t.extra.days.contains(&today) {
                                t.mark_today(today);
                            }
                            t.progress(today)
                        } else {
                            t.done = true;
                            "Tarefa concluída.".into()
                        }
                    })
                    .unwrap_or_else(|e| e),
            );
        }
    }
    if key == "meus habitos" || key == "minhas tarefas" {
        let rows: Vec<_> = data
            .tasks
            .iter()
            .filter(|t| {
                !t.done
                    && if key == "meus habitos" {
                        t.extra.kind == Kind::Habit
                    } else {
                        t.extra.kind == Kind::Regular && !t.reminder
                    }
            })
            .map(|t| {
                format!(
                    "{} • {}",
                    t.title,
                    if t.extra.kind == Kind::Habit {
                        t.progress(today)
                    } else {
                        t.when()
                    }
                )
            })
            .collect();
        return Some(if rows.is_empty() {
            "Nenhum item pendente.".into()
        } else {
            rows.join("\n")
        });
    }
    let kind = match first {
        "alarme" | "despertador" => Kind::Alarm,
        "compromisso" | "reuniao" => Kind::Appointment,
        "habito" | "rotina" => Kind::Habit,
        "tarefa" if key.contains("prioridade ") || key.contains(" na lista ") => Kind::Regular,
        _ => return None,
    };
    let mut body = rest.to_owned();
    let mut priority = 0;
    for (pattern, level) in [
        ("prioridade alta", 2),
        ("alta prioridade", 2),
        ("prioridade media", 1),
        ("prioridade baixa", 0),
    ] {
        if let Some((a, b)) = split(&body, pattern) {
            body = format!(
                "{} {}",
                a.trim_end_matches(" com").trim_end_matches(" de"),
                b
            );
            priority = level;
            break;
        }
    }
    let (body, list) =
        split(body.trim(), " na lista ").unwrap_or((body.trim(), &daily.prefs.task_list));
    let prefix = match kind {
        Kind::Alarm => "lembrete Alarme",
        Kind::Appointment => "lembrete Compromisso",
        Kind::Habit => "tarefa Hábito",
        _ => "tarefa",
    };
    let input = if kind == Kind::Alarm && agenda::clock(body).is_some() {
        format!("{prefix} às {body}")
    } else {
        format!("{prefix} {body}")
    };
    let mut task = match agenda::parse(&input, now)? {
        Ok(t) => t,
        Err(e) => return Some(e.into()),
    };
    if kind != Kind::Regular {
        task.title = task
            .title
            .strip_prefix(kind.label())
            .unwrap_or(&task.title)
            .trim()
            .trim_start_matches("para ")
            .trim_start_matches("de ")
            .trim()
            .to_string();
        if task.title.is_empty() {
            if kind == Kind::Habit {
                return Some("Qual hábito deseja acompanhar?".into());
            }
            task.title = kind.label().into();
        }
    }
    task.extra.kind = kind;
    task.extra.list = list.into();
    task.extra.priority = priority;
    if kind == Kind::Habit {
        task.extra.goal = daily.prefs.goal;
        task.repeat = Repeat::Daily;
        task.reminder = task.time.is_some();
        task.day.get_or_insert(today);
    }
    let reply = format!("{} • {} • {}", kind.label(), task.title, task.when());
    data.tasks.push(task);
    Some(reply)
}
#[test]
#[ignore = "medição local"]
fn medir_comandos() {
    let mut d = Data::default();
    let at = agenda::now();
    for _ in 0..5 {
        let t = std::time::Instant::now();
        for _ in 0..10000 {
            for s in [
                "Sara, me lembre de beber água daqui a dez minutos.",
                "Crie uma tarefa para comprar pão amanhã.",
                "Qual é a capital do Brasil?",
            ] {
                let _ = std::hint::black_box(run(&mut d, std::hint::black_box(s), at));
            }
        }
        println!("comandos {:?}", t.elapsed());
    }
}

#[test]
fn half_hour_timer() {
    assert_eq!(seconds("temporizador de meia hora"), Some(1800));
}
