//! Окно программы и заливка темы в профиль.
//! Сайт открыт во втором окне, вход в нём обычный. Пароль и cookie остаются внутри движка:
//! запросы делает сама страница сайта, сюда приходит только ответ.

use crate::theme;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::{mpsc, Mutex, OnceLock};
use std::time::Duration;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Icon, Window, WindowBuilder};
use wry::{PageLoadEvent, WebContext, WebView, WebViewBuilder};

type R<T> = Result<T, String>;

/// Другой адрес задаётся только при сборке: так заливка проверяется на копии сайта.
const SITE: &str = match option_env!("SPACETEN_SITE") {
    Some(s) => s,
    None => "https://144.31.192.138",
};
const FIELDS: [(&str, &str, &str); 3] = [("code", "html_css_code", "html/css code"), ("about", "about", "about me"), ("meet", "meet", "who i'd like to meet")];
const RQ: &str = r#"const rq=async(u,m="GET",b)=>{const h={};if(m!=="GET")h["X-SpaceTen-Request"]="1";if(b)h["Content-Type"]="application/json";const r=await fetch("/api/v1"+u,{method:m,credentials:"same-origin",cache:"no-store",headers:h,body:b&&JSON.stringify(b)});let d=null;try{d=await r.json()}catch{}return{status:r.status,data:d}};"#;

enum Msg {
    Run(String),
    Loaded(bool),
    Login(String),
    Hide,
    Reset,
}

struct Bridge {
    proxy: Mutex<EventLoopProxy<Msg>>,
    wait: Mutex<HashMap<u64, mpsc::Sender<Value>>>,
    next: AtomicU64,
    shown: AtomicBool,
    busy: Mutex<()>,
}

static BRIDGE: OnceLock<Bridge> = OnceLock::new();

fn bridge() -> R<&'static Bridge> {
    BRIDGE.get().ok_or_else(|| tr!("залить можно только из окна программы", "uploading only works from the app window").into())
}

fn tell(m: Msg) {
    if let Some(b) = BRIDGE.get() {
        let _ = b.proxy.lock().unwrap().send_event(m);
    }
}

pub fn dir() -> PathBuf {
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

/// Выполнить кусок JavaScript на странице сайта и дождаться ответа.
fn page(js: &str) -> R<Value> {
    let b = bridge()?;
    let id = b.next.fetch_add(1, SeqCst);
    let (tx, rx) = mpsc::channel();
    b.wait.lock().unwrap().insert(id, tx);
    tell(Msg::Run(format!("(async()=>{{{RQ}let o;try{{o={{ok:await(async()=>{{{js}}})()}}}}catch(e){{o={{err:String(e)}}}}window.ipc.postMessage(JSON.stringify({{id:{id},...o}}))}})()")));
    let r = rx.recv_timeout(Duration::from_secs(25));
    b.wait.lock().unwrap().remove(&id);
    match r {
        Ok(v) if v["err"].is_null() => Ok(v["ok"].clone()),
        _ => {
            tell(Msg::Reset);
            Err(tr!("сайт молчит, попробуй ещё раз", "the site isn't answering, try again").into())
        }
    }
}

fn request(path: &str, method: &str, body: Option<&Value>) -> R<Value> {
    let v = page(&format!("return rq({},{},{})", json!(path), json!(method), body.unwrap_or(&Value::Null)))?;
    match v["status"].as_u64().unwrap_or(0) {
        200..=299 => Ok(v["data"].clone()),
        401 => Err(tr!("тебя разлогинило, зайди ещё раз", "you got logged out, sign in again").into()),
        s => {
            let d = &v["data"]["detail"];
            let t = d.as_str().map(String::from).or_else(|| d[0]["msg"].as_str().map(String::from)).unwrap_or_else(|| tf!("ошибка {s}", "error {s}"));
            Err(tf!("сайт ответил: {}", "the site said: {}", t.chars().take(300).collect::<String>()))
        }
    }
}

/// Кто вошёл. Пока открыта форма входа, сайт не дёргаем.
fn me(force: bool) -> R<Option<(String, String)>> {
    let v = page(&format!("if(!{force}&&location.pathname===\"/login\")return null;return rq(\"/auth/me\")"))?;
    let d = &v["data"];
    match (v["status"].as_u64(), d["id"].as_str(), d["username"].as_str()) {
        (Some(200), Some(id), Some(n)) if !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') => Ok(Some((id.into(), n.into()))),
        (None | Some(200 | 401), ..) => Ok(None),
        (Some(s), ..) => Err(tf!("сайт выдал ошибку {s}", "the site threw error {s}")),
    }
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or("").replace("\r\n", "\n")
}

fn read(name: String) -> Value {
    std::fs::read_to_string(dir().join(name)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn write(name: String, v: &Value) -> R<()> {
    std::fs::create_dir_all(dir()).and_then(|_| std::fs::write(dir().join(name), v.to_string())).map_err(|e| tf!("не вышло сохранить копию профиля: {e}", "couldn't save a copy of the profile: {e}"))
}

fn fields(p: &Value) -> Value {
    FIELDS.iter().map(|(_, k, _)| (k.to_string(), json!(text(&p[*k])))).collect::<serde_json::Map<_, _>>().into()
}

fn current(id: &str) -> R<Value> {
    let p = request(&format!("/people/{id}"), "GET", None)?;
    // без этих полей нельзя ни сравнить, ни сохранить прежнее
    if FIELDS.iter().all(|(_, k, _)| p[*k].is_string()) { Ok(fields(&p)) } else { Err(tr!("сайт не отдал твой профиль", "the site didn't give your profile").into()) }
}

/// Что поменяется в профиле. Пустые поля темы не трогают чужой текст, а вместо виджетов, залитых раньше отсюда, возвращается то, что было до них.
fn changes(t: &Value, id: &str, now: &Value) -> R<Value> {
    let b = theme::build(t);
    if let Some(s) = b["stats"].as_array().into_iter().flatten().find(|s| s["len"].as_u64() > s["max"].as_u64()) {
        return Err(tf!("{}: не влезает, {} из {} знаков", "{}: doesn't fit, {} of {} characters", s["label"].as_str().unwrap_or(""), s["len"], s["max"]));
    }
    let (last, backup) = (read(format!("last-{id}.json")), read(format!("backup-{id}.json")));
    let mut o = serde_json::Map::new();
    for (from, to, _) in FIELDS {
        let mut new = text(&b[from]);
        let ours = last[to].as_str().is_some_and(|l| !l.is_empty() && l == text(&now[to]));
        if new.is_empty() && ours {
            new = text(&backup[to]);
        }
        if new != text(&now[to]) && (!new.is_empty() || ours) {
            o.insert(to.into(), json!(new));
        }
    }
    Ok(o.into())
}

fn patch(id: &str, now: &Value, new: &Value, remember: bool) -> R<()> {
    // каждое состояние остаётся в папке, а «вернуть» ведёт к тому, что было до этой программы
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    write(format!("history-{id}-{time}.json"), now)?;
    let ours = read(format!("last-{id}.json"))["html_css_code"].as_str().is_some_and(|l| l == text(&now["html_css_code"]));
    if remember && !ours {
        write(format!("backup-{id}.json"), now)?;
    }
    let saved = request("/me/profile", "PATCH", Some(new))?;
    if remember {
        let mut last = read(format!("last-{id}.json"));
        if !last.is_object() {
            last = json!({});
        }
        for (k, v) in new.as_object().into_iter().flatten() {
            last[k] = if saved[k].is_string() { json!(text(&saved[k])) } else { v.clone() };
        }
        // тема уже на месте, запись нужна только на будущее
        let _ = write(format!("last-{id}.json"), &last);
    }
    Ok(())
}

pub fn api(action: &str, body: &str) -> R<Value> {
    let b = bridge()?;
    if action == "state" {
        return Ok(json!(true));
    }
    let _one = b.busy.lock().unwrap_or_else(|e| e.into_inner());
    let who = |id: &str, nick: &str| json!({"nick": nick, "url": format!("{SITE}/profile/{nick}"), "backup": dir().join(format!("backup-{id}.json")).exists()});
    match action {
        "login" | "wait" => {
            let ask = action == "login";
            if let Some((id, nick)) = me(ask)? {
                tell(Msg::Hide);
                return Ok(who(&id, &nick));
            }
            if ask {
                b.shown.store(true, SeqCst);
                tell(Msg::Login(tr!("вход в spaceten", "sign in to spaceten").into()));
            }
            return Ok(json!({"closed": !b.shown.load(SeqCst)}));
        }
        "cancel" => {
            tell(Msg::Hide);
            return Ok(Value::Null);
        }
        "logout" => {
            request("/auth/logout", "POST", None)?;
            return Ok(Value::Null);
        }
        _ => {}
    }
    let v: Value = serde_json::from_str(body).map_err(|_| tr!("файл темы битый", "the theme is broken"))?;
    let (id, nick) = me(true)?.ok_or(tr!("тебя разлогинило, зайди ещё раз", "you got logged out, sign in again"))?;
    // подтверждали один профиль — в другой не пишем
    if action != "plan" && v["nick"] != json!(nick) {
        return Err(tr!("на сайте уже другой аккаунт, начни заново", "the site has another account open, start over").into());
    }
    let now = current(&id)?;
    match action {
        "plan" => {
            let c = changes(&v["theme"], &id, &now)?;
            let list: Vec<Value> = FIELDS.iter().filter(|f| c.get(f.1).is_some()).map(|f| json!({"label": f.2, "old": !text(&now[f.1]).is_empty(), "clear": c[f.1] == json!("")})).collect();
            Ok(json!({"fields": list}))
        }
        "upload" => {
            let c = changes(&v["theme"], &id, &now)?;
            if c.as_object().is_some_and(|c| !c.is_empty()) {
                patch(&id, &now, &c, true)?;
            }
            Ok(who(&id, &nick))
        }
        "restore" => {
            let old = read(format!("backup-{id}.json"));
            if !old["html_css_code"].is_string() {
                return Err(tr!("сохранённой копии нет", "there's no saved copy").into());
            }
            patch(&id, &now, &fields(&old), false)?;
            Ok(who(&id, &nick))
        }
        _ => Err(tr!("нет такого действия", "no such action").into()),
    }
}

/// Движок Edge. Обычно он есть в системе; если нет, подойдёт тот, что лежит рядом с браузером.
#[cfg(windows)]
fn engine() -> bool {
    if wry::webview_version().is_ok() {
        return true;
    }
    let mut found: Vec<(Vec<u32>, PathBuf)> = vec![];
    for root in ["ProgramFiles(x86)", "ProgramFiles"] {
        let Some(root) = std::env::var_os(root) else { continue };
        for sub in ["Microsoft/EdgeCore", "Microsoft/Edge/Application"] {
            for e in std::fs::read_dir(PathBuf::from(&root).join(sub)).into_iter().flatten().flatten() {
                if e.path().join("EBWebView").is_dir() {
                    let v = e.file_name().to_string_lossy().split('.').filter_map(|n| n.parse().ok()).collect();
                    found.push((v, e.path()));
                }
            }
        }
    }
    let Some((_, p)) = found.into_iter().max() else { return false };
    std::env::set_var("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", p);
    wry::webview_version().is_ok()
}

#[cfg(not(windows))]
fn engine() -> bool {
    true
}

fn attach(b: WebViewBuilder, w: &Window) -> wry::Result<WebView> {
    #[cfg(target_os = "linux")]
    {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        b.build_gtk(w.default_vbox().unwrap())
    }
    #[cfg(not(target_os = "linux"))]
    b.build(w)
}

/// Переходы в самом окне. На маке и линуксе сюда попадают и вложенные плееры, поэтому там проверка мягче.
fn inside(url: &str, home: &str) -> bool {
    url == "about:blank" || url.strip_prefix(home).is_some_and(|r| r.is_empty() || r.starts_with(['/', '?', '#'])) || (!cfg!(windows) && url.starts_with("https://"))
}

fn outside(url: String) -> bool {
    crate::open_url(&url);
    false
}

fn site_window(target: &tao::event_loop::EventLoopWindowTarget<Msg>, icon: Option<Icon>) -> R<(Window, WebView)> {
    let w = WindowBuilder::new().with_title("spaceten").with_window_icon(icon).with_visible(false).with_inner_size(LogicalSize::new(900, 720)).build(target).map_err(|e| e.to_string())?;
    // отдельная папка: данные сайта не смешиваются с редактором
    let ctx = Box::leak(Box::new(WebContext::new(Some(dir().join("site")))));
    let b = WebViewBuilder::with_web_context(ctx)
        .with_url(format!("{SITE}/login"))
        .with_navigation_handler(|u| inside(&u, SITE))
        .with_new_window_req_handler(outside)
        .with_on_page_load_handler(|e, _| tell(Msg::Loaded(matches!(e, PageLoadEvent::Finished))))
        .with_ipc_handler(|rq| {
            if !rq.uri().to_string().strip_prefix(SITE).is_some_and(|r| r.is_empty() || r.starts_with('/')) {
                return;
            }
            let (Some(b), Ok(v)) = (BRIDGE.get(), serde_json::from_str::<Value>(rq.body())) else { return };
            if let Some(tx) = v["id"].as_u64().and_then(|id| b.wait.lock().unwrap().remove(&id)) {
                let _ = tx.send(v);
            }
        });
    let v = attach(b, &w).map_err(|e| e.to_string())?;
    Ok((w, v))
}

/// Возвращается, только если окно открыть не удалось.
pub fn run(url: &str) -> String {
    if !engine() {
        return tr!("на компе нет webview2", "webview2 isn't installed").into();
    }
    let events = EventLoopBuilder::<Msg>::with_user_event().build();
    let icon = Icon::from_rgba(crate::icon::rgba(4), 64, 64).ok();
    let window = match WindowBuilder::new().with_title("spaceten studio").with_window_icon(icon.clone()).with_inner_size(LogicalSize::new(1320, 820)).with_min_inner_size(LogicalSize::new(720, 480)).build(&events) {
        Ok(w) => w,
        Err(e) => return e.to_string(),
    };
    let _ = BRIDGE.set(Bridge { proxy: Mutex::new(events.create_proxy()), wait: Mutex::default(), next: AtomicU64::new(1), shown: AtomicBool::new(false), busy: Mutex::new(()) });
    let home = url.trim_end_matches('/').to_string();
    let ctx = Box::leak(Box::new(WebContext::new(Some(dir().join("editor")))));
    let b = WebViewBuilder::with_web_context(ctx).with_url(url).with_clipboard(true).with_navigation_handler(move |u| inside(&u, &home)).with_new_window_req_handler(outside);
    let view = match attach(b, &window) {
        Ok(v) => v,
        Err(e) => return e.to_string(),
    };

    let mut site: Option<(Window, WebView)> = None;
    let (mut loaded, mut queue) = (false, Vec::<String>::new());
    events.run(move |event, target, flow| {
        *flow = ControlFlow::Wait;
        let _ = &view;
        let shown = |v: bool| BRIDGE.get().unwrap().shown.store(v, SeqCst);
        match event {
            Event::WindowEvent { window_id, event: WindowEvent::CloseRequested, .. } => {
                if window_id == window.id() {
                    *flow = ControlFlow::Exit;
                } else if let Some((w, _)) = &site {
                    w.set_visible(false);
                    shown(false);
                }
            }
            Event::UserEvent(m) => {
                if site.is_none() && !matches!(m, Msg::Hide) {
                    match site_window(target, icon.clone()) {
                        Ok(s) => site = Some(s),
                        Err(e) => return eprintln!("the site window didn't open: {e}"),
                    }
                }
                let Some((w, v)) = &site else { return };
                match m {
                    Msg::Run(js) if loaded => drop(v.evaluate_script(&js)),
                    Msg::Run(js) => queue.push(js),
                    Msg::Loaded(on) => {
                        loaded = on;
                        if on {
                            queue.drain(..).for_each(|js| drop(v.evaluate_script(&js)));
                        }
                    }
                    Msg::Login(title) => {
                        w.set_title(&title);
                        let _ = v.load_url(&format!("{SITE}/login"));
                        w.set_visible(true);
                        w.set_focus();
                        shown(true);
                    }
                    Msg::Hide => {
                        w.set_visible(false);
                        shown(false);
                    }
                    Msg::Reset => {
                        queue.clear();
                        let _ = v.load_url(&format!("{SITE}/login"));
                    }
                }
            }
            _ => {}
        }
    })
}
