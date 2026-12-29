use super::{daily::Kind, *};
use chrono::{NaiveDate, TimeDelta};
fn at() -> chrono::NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 12, 28)
        .unwrap()
        .and_hms_opt(7, 0, 0)
        .unwrap()
}
fn say(data: &mut Data, s: &str) -> String {
    commands::run(data, s, at()).unwrap_or_else(|| panic!("{s}"))
}
#[test]
fn offline_voice_and_text() {
    let ctx = Context::default();
    let mut pet = Pet::new(&ctx, Data::default());
    pet.tx
        .send(Event::Voice(
            0,
            Ok("Sara, anote comprar café na categoria Mercado.".into()),
        ))
        .unwrap();
    pet.events(&ctx);
    assert_eq!(pet.data.daily.notes[0].group, "Mercado");
    pet.data.chats[0].draft = "Editar nota café para comprar chá".into();
    pet.submit(&ctx);
    assert!(say(&mut pet.data, "Buscar notas Mercado").contains("comprar chá"));
    pet.send(&ctx, 0, "Mover nota chá para Compras".into());
    assert_eq!(pet.data.daily.notes[0].group, "Compras");
    pet.send(&ctx, 0, "Ative o modo companhia".into());
    assert!(pet.data.daily.companion);
    assert!(pet.data.chats[0].working.is_none());
    let saved = Data::load().unwrap();
    assert!(saved.daily.companion);
    assert_eq!(saved.daily.notes[0].text, "comprar chá");
    std::fs::remove_file(Data::path().unwrap()).unwrap();
}
#[test]
fn agenda_habits_summary() {
    let mut d = Data::default();
    say(
        &mut d,
        "Crie uma tarefa de revisar o relatório com prioridade alta na lista Trabalho",
    );
    assert_eq!(d.tasks[0].extra.priority, 2);
    assert_eq!(d.tasks[0].extra.list, "Trabalho");
    assert_eq!(d.tasks[0].title, "revisar o relatório");
    say(&mut d, "Agende um compromisso com Ana hoje às 15h");
    assert!(d.summary(at()).contains("15:00"));
    say(&mut d, "Crie um hábito de caminhar às 8h");
    assert_eq!(d.tasks[2].repeat, agenda::Repeat::Daily);
    assert_eq!(d.tasks[2].title, "caminhar");
    say(&mut d, "Concluí o hábito caminhar");
    assert_eq!(d.tasks[2].extra.days, vec![at().date()]);
    assert!(say(&mut d, "Meus hábitos").contains("1/5"));
    say(&mut d, "Conclua a tarefa revisar");
    assert!(d.tasks[0].done);
    assert!(!d.summary(at()).contains("relatório"));
}
#[test]
fn clocks_and_relaunch() {
    let mut d = Data::default();
    say(&mut d, "Inicie o cronômetro");
    say(&mut d, "Inicie um temporizador de dez minutos");
    say(&mut d, "Crie um alarme às 9h");
    assert_eq!(d.tasks[1].due(), Some(at() + TimeDelta::hours(2)));
    d.save().unwrap();
    let mut d = Data::load().unwrap();
    std::fs::remove_file(Data::path().unwrap()).unwrap();
    let later = at() + TimeDelta::minutes(2);
    assert_eq!(d.daily.watch(later), 120);
    assert_eq!(d.tasks[0].remaining(later), 480);
    d.tasks[0].pause_resume(later);
    assert_eq!(agenda::next(&d.tasks).unwrap().0, 1);
    d.tasks[0].pause_resume(later + TimeDelta::minutes(3));
    assert_eq!(
        agenda::latest(&d.tasks, at() + TimeDelta::minutes(13)),
        Some(0)
    );
    d.acknowledge_task(0, at() + TimeDelta::minutes(13));
    assert!(d.tasks[0].done);
    say(&mut d, "Inicie um Pomodoro");
    let end = at() + TimeDelta::minutes(25);
    assert_eq!(d.tasks[2].due(), Some(end));
    d.acknowledge_task(2, end);
    assert_eq!(d.tasks[2].extra.kind, Kind::Break);
    assert_eq!(d.tasks[2].remaining(end), 300);
    d.acknowledge_task(2, end + TimeDelta::minutes(5));
    assert!(d.tasks[2].done);
}
#[test]
fn old_data() {
    let mut value = serde_json::to_value(Data::default()).unwrap();
    value.as_object_mut().unwrap().remove("daily");
    let d: Data = serde_json::from_value(value).unwrap();
    assert_eq!(d.daily.prefs.focus, 25);
}

#[test]
#[ignore = "Requer arquivos de voz daily0..2 em target e o modelo local"]
fn daily_voice() {
    let ctx = Context::default();
    let mut app = Pet::new(&ctx, Data::default());
    for i in 0..3 {
        let mut wav = hound::WavReader::open(format!("target/daily{i}.wav")).unwrap();
        let rate = wav.spec().sample_rate;
        let samples = wav.samples::<i16>().map(Result::unwrap).collect();
        let text = audio::transcribe((samples, rate), &Default::default()).unwrap();
        println!("{text}");
        let mut trial = Data::default();
        assert!(commands::run(&mut trial, &text, agenda::now()).is_some());
        app.tx.send(Event::Voice(0, Ok(text))).unwrap();
        app.events(&ctx);
    }
    let saved = Data::load().unwrap();
    std::fs::remove_file(Data::path().unwrap()).unwrap();
    assert_eq!(saved.daily.notes.len(), 1);
    assert_eq!(saved.tasks[0].extra.kind, Kind::Timer);
    assert_eq!(saved.tasks[1].extra.kind, Kind::Habit);
    assert_eq!(saved.tasks[1].time, agenda::clock("08:00"));
}
#[test]
fn automatic_summary_and_companion() {
    let ctx = Context::default();
    let mut app = Pet::new(&ctx, Data::default());
    app.data.daily.prefs.morning = true;
    app.data.daily.prefs.morning_time = "00:00".into();
    app.data.daily.companion = true;
    app.check_context(&ctx);
    assert!(app.data.daily.last_summary.is_none());
    app.data.daily.companion = false;
    app.monitor.next = None;
    app.check_context(&ctx);
    assert_eq!(app.data.daily.last_summary, Some(agenda::now().date()));
    app.monitor.next = None;
    app.notice.clear();
    app.check_context(&ctx);
    assert_eq!(app.data.chats[0].messages.len(), 1);
    std::fs::remove_file(Data::path().unwrap()).unwrap();
}

#[test]
fn real_timer_after_reload() {
    let ctx = Context::default();
    {
        let mut app = Pet::new(&ctx, Data::default());
        app.send(&ctx, 0, "Iniciar temporizador de dois segundos".into());
        assert_eq!(app.data.tasks.len(), 1);
    }
    let mut app = Pet::new(&ctx, Data::load().unwrap());
    let deadline = app.data.tasks[0].due().unwrap();
    std::thread::sleep(
        (deadline - agenda::now()).to_std().unwrap_or_default() + Duration::from_millis(80),
    );
    let frame = ctx.run_ui(Default::default(), |ui| app.update(ui));
    assert_eq!(app.alert, Some(0));
    assert!(frame.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Text(t) if t.galley.text().contains("Tempo esgotado"))));
    std::fs::remove_file(Data::path().unwrap()).unwrap();
}
