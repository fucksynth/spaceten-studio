//! Spaceten Studio: редактор тем для профиля.
//! Запуск без параметров открывает редактор в браузере на этом компьютере.
//! `--host 0.0.0.0 --port 8080 --no-open` — режим сервера (живые карточки и редактор для всех).

mod art;
mod collect;
mod fetch;
mod theme;
mod widgets;

use serde_json::{json, Value};
use std::io::Read;
use std::sync::Arc;
use tiny_http::{Header, Method, Request, Response, Server};

const INDEX: &str = include_str!("../web/index.html");
const APP: &str = include_str!("../web/app.js");
const STYLE: &str = include_str!("../web/app.css");
const PREVIEW: &str = include_str!("../web/preview.html");
const PREVIEW_JS: &str = include_str!("../web/preview.js");
/// Каталог обновляется на GitHub раз в неделю. Второй адрес — зеркало, если первый не открывается.
const CATALOG: &str = "https://raw.githubusercontent.com/fucksynth/spaceten-studio/main/catalog|https://cdn.jsdelivr.net/gh/fucksynth/spaceten-studio@main/catalog";
const PRESETS: &str = include_str!("../web/presets.json");

fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let hex = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    let mut o = vec![];
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => o.push(b' '),
            b'%' if i + 2 < b.len() => match (hex(b[i + 1]), hex(b[i + 2])) {
                (Some(h), Some(l)) => {
                    o.push(h * 16 + l);
                    i += 2;
                }
                _ => o.push(b'%'),
            },
            c => o.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&o).into_owned()
}

fn send(rq: Request, code: u16, ct: &str, cache: &str, body: Vec<u8>) {
    let h = |k: &str, v: &str| Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap();
    let r = Response::from_data(body)
        .with_status_code(code)
        .with_header(h("Content-Type", ct))
        .with_header(h("Cache-Control", cache))
        .with_header(h("X-Content-Type-Options", "nosniff"))
        .with_header(h("Content-Security-Policy", "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob: https:; font-src https:; frame-src 'self' https:; object-src 'none'; base-uri 'none'"));
    let _ = rq.respond(r);
}

fn reply(rq: Request, r: Result<Value, String>) {
    let v = match r {
        Ok(v) => json!({"ok": true, "data": v}),
        Err(e) => json!({"ok": false, "error": e}),
    };
    send(rq, 200, "application/json; charset=utf-8", "no-store", v.to_string().into_bytes());
}

fn catalog_src() -> String {
    static S: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        let args: Vec<String> = std::env::args().collect();
        if let Some(v) = args.iter().position(|a| a == "--catalog").and_then(|i| args.get(i + 1)) {
            return v.clone();
        }
        // без сети выручит папка catalog рядом с программой
        let near = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("catalog"))).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        format!("{CATALOG}|{near}")
    })
    .clone()
}

fn live(path: &str, arg: &dyn Fn(&str) -> String) -> Result<Value, String> {
    let (kind, id) = path.strip_suffix(".svg").and_then(|p| p.split_once('/')).ok_or("нет такой карточки")?;
    let col = |k: &str, d: &str| {
        let v = format!("#{}", arg(k));
        if art::rgb(&v).is_some() { v } else { d.to_string() }
    };
    let (bg, fg, ac) = (col("bg", "#14141f"), col("fg", "#ffffff"), col("ac", "#7aa2ff"));
    // Картинка собирается заново не чаще раза в 10 минут.
    fetch::cached(&format!("live:{kind}:{id}:{bg}{fg}{ac}"), 600, || {
        let c = widgets::live_card(kind, id)?;
        Ok(json!(art::card(&c, &bg, &fg, &ac)))
    })
}

fn handle(mut rq: Request) {
    let url = rq.url().to_string();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    let arg = |k: &str| -> String { query.split('&').find_map(|p| p.strip_prefix(k)?.strip_prefix('=')).map(decode).unwrap_or_default() };
    let get = *rq.method() == Method::Get;
    let html = "text/html; charset=utf-8";
    let css = "text/css; charset=utf-8";
    let js = "application/json; charset=utf-8";
    match path {
        "/" if get => send(rq, 200, html, "no-store", INDEX.into()),
        "/preview" if get => send(rq, 200, html, "no-store", PREVIEW.into()),
        "/preview.js" if get => send(rq, 200, "text/javascript; charset=utf-8", "no-store", PREVIEW_JS.into()),
        "/api/catalog" if get => reply(rq, collect::read(&catalog_src(), "index.json")),
        "/api/catalog/item" if get => {
            let id = arg("id");
            let ok = id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
            reply(rq, if ok { collect::read(&catalog_src(), &format!("items/{id}.json")) } else { Err("нет такого шаблона".into()) })
        }
        "/app.js" if get => send(rq, 200, "text/javascript; charset=utf-8", "no-store", APP.into()),
        "/app.css" if get => send(rq, 200, css, "no-store", STYLE.into()),
        "/site-base.css" if get => send(rq, 200, css, "no-store", fetch::site_css("base").into()),
        "/site-mobile.css" if get => send(rq, 200, css, "no-store", fetch::site_css("mobile").into()),
        "/api/presets" if get => send(rq, 200, js, "no-store", PRESETS.into()),
        "/api/music" if get => reply(rq, fetch::music(&arg("q"))),
        "/api/github" if get => reply(rq, fetch::github(&arg("q"))),
        "/api/telegram" if get => reply(rq, fetch::telegram(&arg("q"))),
        "/api/discord" if get => reply(rq, fetch::discord(&arg("q"))),
        "/api/steam" if get => reply(rq, fetch::steam(&arg("q"))),
        "/api/profile" if get => reply(rq, fetch::profile(&arg("q"))),
        "/api/build" if !get => {
            let mut s = String::new();
            let ok = rq.as_reader().take(600_000).read_to_string(&mut s).is_ok();
            let t = if ok { serde_json::from_str::<Value>(&s).map_err(|_| "тема повреждена".to_string()) } else { Err("тема слишком большая".into()) };
            reply(rq, t.map(|t| theme::build(&t)));
        }
        p if get && p.starts_with("/live/") => match live(&decode(&p[6..]), &arg) {
            Ok(v) => send(rq, 200, "image/svg+xml; charset=utf-8", "public, max-age=600", v.as_str().unwrap_or("").into()),
            Err(e) => send(rq, 404, "text/plain; charset=utf-8", "no-store", e.into_bytes()),
        },
        _ => send(rq, 404, "text/plain; charset=utf-8", "no-store", "нет такой страницы".into()),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1).cloned());
    if args.first().is_some_and(|a| a == "collect") {
        let out = opt("--out").unwrap_or_else(|| "catalog".into());
        let people = opt("--people").and_then(|p| p.parse().ok()).unwrap_or(200);
        if let Err(e) = collect::run(std::path::Path::new(&out), people) {
            eprintln!("Сбор не удался: {e}");
            std::process::exit(1);
        }
        return;
    }
    let host = opt("--host").unwrap_or_else(|| "127.0.0.1".into());
    let want: u16 = opt("--port").and_then(|p| p.parse().ok()).unwrap_or(4510);
    let Some((server, port)) = (want..want.saturating_add(10)).find_map(|p| Server::http((host.as_str(), p)).ok().map(|s| (Arc::new(s), p))) else {
        eprintln!("Не удалось открыть порт {want}: он занят.");
        std::process::exit(1);
    };
    let url = format!("http://127.0.0.1:{port}/");
    println!("Spaceten Studio работает: {url}");
    println!("Не закрывайте это окно, пока пользуетесь редактором.");
    if !args.iter().any(|a| a == "--no-open") {
        #[cfg(windows)]
        let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", &url]).spawn();
        #[cfg(target_os = "macos")]
        let _ = std::process::Command::new("open").arg(&url).spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
    }
    let workers: Vec<_> = (0..8)
        .map(|_| {
            let s = server.clone();
            std::thread::spawn(move || {
                while let Ok(rq) = s.recv() {
                    // сбой на одном запросе не должен ронять программу
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handle(rq)));
                }
            })
        })
        .collect();
    for w in workers {
        let _ = w.join();
    }
}
