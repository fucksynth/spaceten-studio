//! spaceten studio, a theme editor for your profile. the engine lives here, so spaceten web desktop can
//! carry the same editor inside it.
//! run it plain and you get the editor window, `--browser` opens it in the browser instead.
//! `--host 0.0.0.0 --port 8080 --no-open` is server mode (live cards and the editor for everyone).

/// a string in the interface language
macro_rules! tr {
    ($ru:literal, $en:literal) => {
        if crate::en() {
            $en
        } else {
            $ru
        }
    };
}
/// same but for format!
macro_rules! tf {
    ($ru:literal, $en:literal $(, $($a:tt)*)?) => {
        if crate::en() { format!($en $(, $($a)*)?) } else { format!($ru $(, $($a)*)?) }
    };
}

mod art;
mod collect;
mod decor;
mod fetch;
pub use fetch::{set_pull, Pull};
mod icon;
mod reverse;
mod theme;
mod widgets;
#[cfg(feature = "window")]
mod window;

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::Arc;
use tiny_http::{Method, Request, Server};

const INDEX: &str = include_str!("../web/index.html");
const APP: &str = include_str!("../web/app.js");
const LANG: &str = include_str!("../web/lang.js");
const STYLE: &str = include_str!("../web/app.css");
const PREVIEW: &str = include_str!("../web/preview.html");
const PREVIEW_JS: &str = include_str!("../web/preview.js");
/// the catalog updates on github once a week. the second address is a mirror in case the first one won't open
const CATALOG: &str = "https://raw.githubusercontent.com/fucksynth/spaceten-studio/main/catalog|https://cdn.jsdelivr.net/gh/fucksynth/spaceten-studio@main/catalog";
const PRESETS: &str = include_str!("../web/presets.json");

thread_local! {
    static EN: std::cell::Cell<bool> = std::cell::Cell::new(system_en());
}

/// is the interface in english. the editor sends the language with every request
pub fn en() -> bool {
    EN.get()
}

#[cfg(windows)]
fn system_en() -> bool {
    win::lang() & 0x3ff != 0x19
}

#[cfg(not(windows))]
fn system_en() -> bool {
    !["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .find(|v| !v.is_empty())
        .is_some_and(|v| v.starts_with("ru"))
}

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

/// we close the connection after every answer. keep it open and tiny_http sometimes queues a new request
/// behind the old connection, and it just hangs there until that one closes
fn send(rq: Request, code: u16, ct: &str, cache: &str, body: Vec<u8>) {
    let word = if code == 200 { "OK" } else { "Not Found" };
    let head = format!("HTTP/1.1 {code} {word}
Content-Type: {ct}
Content-Length: {}
Cache-Control: {cache}
Connection: close
X-Content-Type-Options: nosniff
Content-Security-Policy: default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob: https:; font-src https:; frame-src 'self' https:; object-src 'none'; base-uri 'none'

", body.len());
    let mut w = rq.into_writer();
    let _ = w.write_all(head.as_bytes()).and_then(|_| w.write_all(&body)).and_then(|_| w.flush());
}

fn reply(rq: Request, r: Result<Value, String>) {
    let v = match r {
        Ok(v) => json!({"ok": true, "data": v}),
        Err(e) => json!({"ok": false, "error": e}),
    };
    send(rq, 200, "application/json; charset=utf-8", "no-store", v.to_string().into_bytes());
}

/// the app's folder: accounts, profile backups, the downloaded catalog
pub fn data_dir() -> PathBuf {
    let var = |k: &str| std::env::var_os(k).map(PathBuf::from);
    let home = || var("HOME").unwrap_or_default();
    let base = if cfg!(windows) {
        var("LOCALAPPDATA").unwrap_or_else(std::env::temp_dir)
    } else if cfg!(target_os = "macos") {
        home().join("Library/Application Support")
    } else {
        var("XDG_DATA_HOME").unwrap_or_else(|| home().join(".local/share"))
    };
    base.join("spaceten-studio")
}

/// the catalog sits on disk and only downloads again when it changed. no internet? the last copy works
fn catalog(file: &str) -> Result<Value, String> {
    let src = catalog_src();
    if !src.starts_with("https://") {
        return collect::read(&src, file);
    }
    let dir = data_dir().join("catalog");
    let saved = || collect::read(&dir.to_string_lossy(), file);
    let keep = |v: &Value| {
        let p = dir.join(file);
        let _ = p.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(p, v.to_string());
    };
    if file != "index.json" {
        return saved().or_else(|_| collect::read(&src, file).inspect(keep));
    }
    match collect::read(&src, file) {
        Ok(v) => {
            if saved().ok().as_ref() != Some(&v) {
                let _ = std::fs::remove_dir_all(dir.join("items"));
                keep(&v);
            }
            Ok(v)
        }
        Err(e) => saved().map_err(|_| e),
    }
}

#[cfg(feature = "window")]
pub fn open_dir(p: &std::path::Path) {
    let app = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(app).arg(p).spawn();
}

pub fn open_url(url: &str) {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return;
    }
    #[cfg(windows)]
    let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

#[cfg(windows)]
mod win {
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(pid: u32) -> i32;
        fn GetUserDefaultUILanguage() -> u16;
    }
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(w: *const u8, text: *const u16, title: *const u16, kind: u32) -> i32;
    }

    /// the app has no console of its own. if you started it from a terminal, we write there
    pub fn console() {
        unsafe { AttachConsole(u32::MAX) };
    }

    pub fn lang() -> u16 {
        unsafe { GetUserDefaultUILanguage() }
    }

    pub fn message(text: &str) {
        let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        unsafe { MessageBoxW(std::ptr::null(), w(text).as_ptr(), w("spaceten studio").as_ptr(), 0x40) };
    }
}

/// uploading to the profile. only the editor itself can ask for it: a random page in the browser
/// can't fake our header or our origin
fn site(rq: &mut Request, action: &str) -> Result<Value, String> {
    let head = |k: &str| {
        rq.headers()
            .iter()
            .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(k))
            .map(|h| h.value.as_str().to_string())
            .unwrap_or_default()
    };
    let host = head("Host");
    let local = host.strip_prefix("127.0.0.1:").is_some_and(|p| p.parse::<u16>().is_ok());
    if !local || head("Origin") != format!("http://{host}") || head("X-Studio") != "1" {
        return Err(tr!("запрос пришёл не из редактора", "that request didn't come from the editor").into());
    }
    let mut s = String::new();
    rq.as_reader()
        .take(600_000)
        .read_to_string(&mut s)
        .map_err(|_| tr!("тема слишком жирная", "the theme is way too big"))?;
    #[cfg(feature = "window")]
    return window::api(action, &s);
    #[cfg(not(feature = "window"))]
    Err(tf!("{action}: собрано без окна", "{action}: built without the window"))
}

fn catalog_src() -> String {
    static S: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        let args: Vec<String> = std::env::args().collect();
        if let Some(v) = args.iter().position(|a| a == "--catalog").and_then(|i| args.get(i + 1)) {
            return v.clone();
        }
        // no internet? the catalog folder next to the app saves the day
        let near = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("catalog")))
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        format!("{CATALOG}|{near}")
    })
    .clone()
}

fn live(path: &str, arg: &dyn Fn(&str) -> String) -> Result<Value, String> {
    let (kind, id) =
        path.strip_suffix(".svg").and_then(|p| p.split_once('/')).ok_or(tr!("нет такой карточки", "no such card"))?;
    let col = |k: &str, d: &str| {
        let v = format!("#{}", arg(k));
        if art::rgb(&v).is_some() {
            v
        } else {
            d.to_string()
        }
    };
    let (bg, fg, ac) = (col("bg", "#14141f"), col("fg", "#ffffff"), col("ac", "#7aa2ff"));
    // redraw the picture once in 10 minutes at most
    fetch::cached(&format!("live:{}:{kind}:{id}:{bg}{fg}{ac}", en()), 600, || {
        let c = widgets::live_card(kind, id)?;
        Ok(json!(art::card(&c, &bg, &fg, &ac)))
    })
}

/// one answer to the editor: status, content type, cache rule and the body
pub struct Answer {
    pub code: u16,
    pub ct: &'static str,
    pub cache: &'static str,
    pub body: Vec<u8>,
}

const HTML: &str = "text/html; charset=utf-8";
const CSS: &str = "text/css; charset=utf-8";
const JS: &str = "text/javascript; charset=utf-8";
const JSON: &str = "application/json; charset=utf-8";

fn ok(ct: &'static str, cache: &'static str, body: impl Into<Vec<u8>>) -> Answer {
    Answer { code: 200, ct, cache, body: body.into() }
}

fn data(r: Result<Value, String>) -> Answer {
    let v = match r {
        Ok(v) => json!({"ok": true, "data": v}),
        Err(e) => json!({"ok": false, "error": e}),
    };
    ok(JSON, "no-store", v.to_string())
}

fn body_json(body: &[u8]) -> Result<Value, String> {
    if body.len() > 600_000 {
        return Err(tr!("тема слишком жирная", "the theme is way too big").into());
    }
    serde_json::from_slice(body).map_err(|_| tr!("файл темы битый", "the theme is broken").into())
}

/// the profile fields a theme lives in
pub const PROFILE_FIELDS: [&str; 3] = ["html_css_code", "about", "meet"];

fn field_text(v: &Value) -> String {
    v.as_str().unwrap_or("").replace("\r\n", "\n")
}

/// turns what's on a profile back into a theme. `last` is what we uploaded there ourselves the last time and
/// `saved` the theme it came from: if the profile still has exactly that, it opens with all its settings
pub fn wear(now: &Value, last: &Value, saved: &Value, nick: &str) -> Value {
    let same = PROFILE_FIELDS.iter().all(|k| last[*k].as_str().is_none_or(|l| l == field_text(&now[*k])));
    // a theme that was once loaded here as a chunk of code hasn't become settings yet
    let lump = saved["widgets"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|w| w["kind"] == "html" || w["data"]["source"] == json!(format!("{}/profile/{nick}", fetch::SITE)));
    let native = saved.is_object() && last["html_css_code"].is_string() && same;
    if native && !lump {
        return json!({"theme": saved});
    }
    let s = |k: &str| field_text(&now[k]);
    if let Some(t) = reverse::read(&s("html_css_code"), &s("about"), &s("meet")) {
        return json!({"theme": t});
    }
    if native {
        return json!({"theme": saved});
    }
    let mut tpl = collect::adapt(now["html_css_code"].as_str().unwrap_or("")).unwrap_or_default();
    if tpl.is_object() {
        tpl["type"] = json!("theme");
        tpl["title"] = json!(nick);
        tpl["author"] = json!(nick);
        tpl["source"] = json!(format!("{}/profile/{nick}", fetch::SITE));
    }
    json!({"tpl": tpl, "about": now["about"], "meet": now["meet"]})
}

/// everything the editor asks for, except the account side (/api/site/…), which belongs to whoever hosts it.
/// `lang` is the X-Lang header, empty if there wasn't one
pub fn answer(get: bool, url: &str, lang: &str, body: &[u8]) -> Answer {
    let (path, query) = url.split_once('?').unwrap_or((url, ""));
    let arg = |k: &str| -> String {
        query.split('&').find_map(|p| p.strip_prefix(k)?.strip_prefix('=')).map(decode).unwrap_or_default()
    };
    // live cards ask for a language in the link, the editor does it with a header
    let lang = if lang.is_empty() { arg("l") } else { lang.to_string() };
    EN.set(lang == "en");
    match path {
        "/" if get => ok(HTML, "no-store", INDEX),
        "/preview" if get => ok(HTML, "no-store", PREVIEW),
        "/preview.js" if get => ok(JS, "no-store", PREVIEW_JS),
        "/api/catalog" if get => data(catalog("index.json")),
        "/api/catalog/item" if get => {
            let id = arg("id");
            let fine = id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
            data(if fine {
                catalog(&format!("items/{id}.json"))
            } else {
                Err(tr!("нет такого шаблона", "no such template").into())
            })
        }
        "/app.js" if get => ok(JS, "no-store", APP),
        "/lang.js" if get => ok(JS, "no-store", LANG),
        "/app.css" if get => ok(CSS, "no-store", STYLE),
        "/site-base.css" if get => ok(CSS, "no-store", fetch::site_css("base")),
        "/site-mobile.css" if get => ok(CSS, "no-store", fetch::site_css("mobile")),
        "/api/presets" if get => ok(JSON, "no-store", PRESETS),
        "/api/ping" if get => data(fetch::ping()),
        "/api/version" if get => data(Ok(json!(env!("CARGO_PKG_VERSION")))),
        "/api/update" if get => data(fetch::update(env!("CARGO_PKG_VERSION"))),
        "/api/music" if get => data(fetch::music(&arg("q"))),
        "/api/github" if get => data(fetch::github(&arg("q"))),
        "/api/telegram" if get => data(fetch::telegram(&arg("q"))),
        "/api/discord" if get => data(fetch::discord(&arg("q"))),
        "/api/steam" if get => data(fetch::steam(&arg("q"))),
        "/api/lastfm" if get => data(fetch::lastfm(&arg("q"))),
        "/api/anime" if get => data(fetch::anime(&arg("q"))),
        "/api/like" if get => data(fetch::like(&arg("q"))),
        "/api/profile" if get => data(fetch::profile(&arg("q"))),
        "/icon.svg" if get => ok("image/svg+xml", "public, max-age=86400", icon::svg()),
        "/api/build" if !get => data(body_json(body).map(|t| theme::build(&t))),
        "/api/wear" if !get => {
            data(body_json(body).map(|v| wear(&v["now"], &v["last"], &v["saved"], v["nick"].as_str().unwrap_or(""))))
        }
        p if get && p.starts_with("/live/") => match live(&decode(&p[6..]), &arg) {
            Ok(v) => ok("image/svg+xml; charset=utf-8", "public, max-age=600", v.as_str().unwrap_or("")),
            Err(e) => Answer { code: 404, ct: "text/plain; charset=utf-8", cache: "no-store", body: e.into_bytes() },
        },
        _ => Answer {
            code: 404,
            ct: "text/plain; charset=utf-8",
            cache: "no-store",
            body: tr!("нет такой страницы", "no such page").into(),
        },
    }
}

fn handle(mut rq: Request) {
    let url = rq.url().to_string();
    let get = *rq.method() == Method::Get;
    let lang =
        rq.headers().iter().find(|h| h.field.equiv("X-Lang")).map(|h| h.value.as_str().to_string()).unwrap_or_default();
    if let Some(action) = url.strip_prefix("/api/site/").filter(|_| !get) {
        EN.set(lang == "en");
        let action = action.split('?').next().unwrap_or("").to_string();
        let r = site(&mut rq, &action);
        return reply(rq, r);
    }
    let mut body = vec![];
    if !get {
        let _ = rq.as_reader().take(600_001).read_to_end(&mut body);
    }
    let a = answer(get, &url, &lang, &body);
    send(rq, a.code, a.ct, a.cache, a.body);
}

/// the studio app itself
pub fn run() {
    #[cfg(windows)]
    win::console();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1).cloned());
    if args.first().is_some_and(|a| a == "collect") {
        let out = opt("--out").unwrap_or_else(|| "catalog".into());
        let people = opt("--people").and_then(|p| p.parse().ok()).unwrap_or(200);
        if let Err(e) = collect::run(std::path::Path::new(&out), people) {
            eprintln!("collect failed: {e}");
            std::process::exit(1);
        }
        return;
    }
    #[cfg(feature = "window")]
    window::after_update(args.iter().any(|a| a == "--updated"));
    let host = opt("--host").unwrap_or_else(|| "127.0.0.1".into());
    let want: u16 = opt("--port").and_then(|p| p.parse().ok()).unwrap_or(4510);
    let Some((server, port)) =
        (want..want.saturating_add(10)).find_map(|p| Server::http((host.as_str(), p)).ok().map(|s| (Arc::new(s), p)))
    else {
        eprintln!("port {want} is taken");
        std::process::exit(1);
    };
    let url = format!("http://127.0.0.1:{port}/");
    println!("spaceten studio is up: {url}");
    let workers: Vec<_> = (0..8)
        .map(|_| {
            let s = server.clone();
            std::thread::spawn(move || {
                while let Ok(rq) = s.recv() {
                    // one broken request shouldn't take down the whole app
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handle(rq)));
                }
            })
        })
        .collect();
    let has = |k: &str| args.iter().any(|a| a == k);
    if !has("--no-open") {
        #[cfg(feature = "window")]
        let why = if has("--browser") { String::new() } else { window::run(&url) };
        #[cfg(not(feature = "window"))]
        let why = String::new();
        if !why.is_empty() {
            eprintln!("the window didn't open: {why}");
        }
        open_url(&url);
        // there's no window, so this is the only place to quit from
        #[cfg(windows)]
        {
            let why = if why.is_empty() {
                why
            } else {
                tf!("своё окно не открылось: {why}\n\n", "the app window didn't open: {why}\n\n")
            };
            win::message(&tf!(
                "{why}редактор открыт в браузере: {url}\n\nкак закончишь, жми ок, и программа закроется",
                "{why}the editor is open in your browser: {url}\n\nhit ok when you're done and the app will close"
            ));
            return;
        }
    }
    for w in workers {
        let _ = w.join();
    }
}
