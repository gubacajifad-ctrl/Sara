use super::*;
use std::fs;
#[test]
#[ignore = "consulta a internet e usa o modelo real, requer FOX_TEST_PROVIDER=1"]
fn battery() {
    assert_eq!(std::env::var("FOX_TEST_PROVIDER").as_deref(), Ok("1"));
    let dir = PathBuf::from("target/qa").join(std::env::var("FOX_ROUND").unwrap());
    fs::create_dir_all(&dir).unwrap();
    let path = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("SaraRust/dados.bin");
    let test = Data::path().unwrap();
    assert!(!test.exists());
    fs::copy(path, &test).unwrap();
    let config = Data::load();
    fs::remove_file(&test).unwrap();
    let config = config.unwrap();
    let ctx = Context::default();
    let mut active = Vec::new();
    let only = std::env::var("FOX_ONLY").unwrap_or_default();
    let mut cases = include_str!("battery.txt")
        .lines()
        .enumerate()
        .map(|(i, q)| (i + 1, q))
        .filter(|(i, _)| only.is_empty() || only.split(',').any(|s| s == i.to_string()))
        .peekable();
    while !active.is_empty() || cases.peek().is_some() {
        while active.len() < 3 {
            let Some((i, q)) = cases.next() else { break };
            if dir.join(format!("{i:02}.json")).exists() {
                continue;
            }
            let mut pet = Pet::new(
                &ctx,
                Data {
                    approval: 1,
                    providers: config.providers.clone(),
                    active: config.active,
                    model: config.model.clone(),
                    ..Default::default()
                },
            );
            let at = chrono::Local::now().to_rfc3339();
            let start = Instant::now();
            pet.send(&ctx, 0, q.into());
            let route = pet.data.chats[0].working.unwrap_or("local");
            active.push((i, q, pet, start, at, route));
        }
        active.retain_mut(|(i,q,pet,start,at,route)|{
 pet.events(&ctx);let chat=&pet.data.chats[0];
 if chat.working.is_some()&&start.elapsed()<Duration::from_secs(170){return true}
 let ms=start.elapsed().as_millis();
 let a=chat.messages.last().filter(|m|!m.mine).map(|m|m.text.as_str()).unwrap_or("SEM RESPOSTA");
 let row=serde_json::json!({"n":i,"q":q,"a":a,"ms":ms,"at":at,"route":route,"model":config.model});
 fs::write(dir.join(format!("{i:02}.json")),row.to_string()).unwrap();
 eprintln!("{i}: {ms} ms");false
 });
        std::thread::sleep(Duration::from_millis(30));
    }
}
