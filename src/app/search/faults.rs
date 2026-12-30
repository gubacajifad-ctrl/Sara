use super::*;
use std::{io::Write, net::TcpListener, time::Instant};
fn simulate(code: u16) {
    let start = Instant::now();
    let c = Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(2))
        .build()
        .unwrap();
    let make = |code: u16| {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", socket.local_addr().unwrap());
        if code != 0 {
            std::thread::spawn(move || {
                let (mut stream, _) = socket.accept().unwrap();
                let mut buf = [0; 2048];
                stream.read(&mut buf).unwrap();
                write!(stream,"HTTP/1.1 {code} test\r\nRetry-After: 60\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok").unwrap();
            });
        }
        url
    };
    let primary = make(code);
    let alt = make(200);
    let err = fetch(&c, &primary, &[]).unwrap_err();
    if code != 0 {
        assert!(err.to_string().contains(&code.to_string()))
    }
    if code == 429 {
        assert!(
            fetch(&c, &primary, &[])
                .unwrap_err()
                .to_string()
                .contains("Pausa")
        )
    }
    let (provider, body) = fallback(Err(err), true, || {
        fetch(&c, &alt, &[]).map(|s| {
            vec![Hit {
                url: alt,
                title: "controle".into(),
                summary: s,
            }]
        })
    });
    assert_eq!(provider, "Wikipédia");
    assert_eq!(body.unwrap()[0].summary, "ok");
    eprintln!("fault {code} {} us", start.elapsed().as_micros());
}
#[test]
fn disconnected() {
    simulate(0)
}
#[test]
fn missing() {
    simulate(404)
}
#[test]
fn unavailable() {
    simulate(503)
}
#[test]
fn throttled() {
    simulate(429)
}
#[test]
fn disagreement() {
    let start = Instant::now();
    let hits = [8, 12].map(|v| Hit {
        title: "Boletim".into(),
        url: format!("https://{v}.example.org/"),
        summary: format!("Em maio a taxa da cidade foi de {v}%."),
    });
    let a = digest::render("Qual a taxa?", "Documentos", &hits, None);
    assert!(
        a.contains("divergem")
            && a.contains("[1]")
            && a.contains("[2]")
            && a.contains("8%")
            && a.contains("12%")
    );
    eprintln!("fault conflict {} us", start.elapsed().as_micros());
}
