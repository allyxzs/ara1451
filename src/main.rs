use ara1451::*;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(hours: f64, dist: f64, lang: &str) -> Result<(), String> {
    let t = track(hours, dist)?;
    let title = match lang { "pt" => "Rastreador das Luas de Júpiter", "es" => "Rastreador de las Lunas de Júpiter", _ => "Jupiter Moons Tracker" };
    println!("ARA 1451 · {} — {:.1} AU", title, dist);
    for s in &t.states {
        println!("  {:9} {:+.2} Rj  {}", s.name, s.x_rj, s.event);
    }
    println!("  transit {} · occulted {} · span {:.2} arcmin", t.in_transit, t.occulted, t.span_arcmin);
    Ok(())
}

fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind");
    println!("ARA 1451 at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { handle(&mut s); }
    }
}
fn reply(s: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let _ = write!(s, "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}
fn handle(s: &mut std::net::TcpStream) {
    let mut buf = [0u8; 16384];
    let n = s.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let mut parts = req.split_whitespace();
    let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    match (method, path) {
        ("GET", "/") => reply(s, 200, "text/html; charset=utf-8", PAGE),
        ("GET", "/api/health") => reply(s, 200, "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara1451\",\"porta\":{}}}", PORT)),
        ("GET", "/api/demo") => reply(s, 200, "application/json", &demo_json()),
        ("POST", "/api/track") => {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            let hours = json_string(body, "datetime").and_then(|d| hours_since_epoch(&d));
            let dist = json_number(body, "distance_au").unwrap_or(4.9);
            match hours.and_then(|h| track_json(h, dist).ok()) {
                Some(j) => reply(s, 200, "application/json", &j),
                None => reply(s, 400, "application/json", "{\"error\":\"bad input\"}"),
            }
        }
        _ => reply(s, 404, "application/json", "{\"error\":\"not found\"}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    let mut clean: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--lang" && i + 1 < args.len() { lang = args[i+1].clone(); i += 2; }
        else { clean.push(args[i].clone()); i += 1; }
    }
    let cmd = clean.first().map(|s| s.as_str()).unwrap_or("demo");
    let code = match cmd {
        "--version" => { println!("1.0.0"); 0 }
        "demo" => { show(hours_since_epoch("2026-12-18T21:00").unwrap(), 4.9, &lang).unwrap(); 0 }
        "track" => {
            let src = std::fs::read_to_string(&clean[1]).expect("read example");
            let hours = json_string(&src, "datetime").and_then(|d| hours_since_epoch(&d)).expect("datetime");
            let dist = json_number(&src, "distance_au").unwrap_or(4.9);
            show(hours, dist, &lang).unwrap(); 0
        }
        "grafico" => {
            let path = clean.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(path, grafico_svg()).expect("write grafico");
            println!("{}", path); 0
        }
        "serve" => { serve(); 0 }
        _ => { eprintln!("usage: ara1451 [demo|track FILE|grafico [PATH]|serve|--version] [--lang en|pt|es]"); 2 }
    };
    std::process::exit(code);
}
