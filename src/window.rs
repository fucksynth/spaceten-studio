//! the app window and uploading themes to the profile.
//! the site is open in a second window with its normal login. password and cookies never leave the engine:
//! the site's own page makes the requests, we only get the answer.

use crate::{collect, data_dir as dir, reverse, theme};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::{mpsc, Mutex, OnceLock};
use std::time::Duration;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Icon, Theme, Window, WindowBuilder};
use wry::{PageLoadEvent, WebContext, WebView, WebViewBuilder};

type R<T> = Result<T, String>;

use crate::fetch::SITE;
const FIELDS: [(&str, &str, &str); 3] = [
    ("code", "html_css_code", "html/css code"),
    ("about", "about", "about me"),
    ("meet", "meet", "who i'd like to meet"),
];
const RQ: &str = r#"const rq=async(u,m="GET",b)=>{const h={};if(m!=="GET")h["X-SpaceTen-Request"]="1";if(b)h["Content-Type"]="application/json";const r=await fetch("/api/v1"+u,{method:m,credentials:"same-origin",cache:"no-store",headers:h,body:b&&JSON.stringify(b)});let d=null;try{d=await r.json()}catch{}return{status:r.status,data:d}};"#;

enum Msg {
    Slot(String),
    Forget(String),
    Theme(Option<Theme>),
    Run(String),
    Loaded(String, bool),
    Login(String),
    Hide,
    Reset,
    Quit,
}

struct Site {
    window: Window,
    view: WebView,
    loaded: bool,
    queue: Vec<String>,
}

struct Bridge {
    proxy: Mutex<EventLoopProxy<Msg>>,
    wait: Mutex<HashMap<u64, mpsc::Sender<Value>>>,
    next: AtomicU64,
    shown: AtomicBool,
    busy: Mutex<()>,
    /// folder of the account someone is signing into for the first time
    adding: Mutex<Option<String>>,
}

static BRIDGE: OnceLock<Bridge> = OnceLock::new();

fn bridge() -> R<&'static Bridge> {
    BRIDGE
        .get()
        .ok_or_else(|| tr!("залить можно только из окна программы", "uploading only works from the app window").into())
}

fn tell(m: Msg) {
    if let Some(b) = BRIDGE.get() {
        let _ = b.proxy.lock().unwrap().send_event(m);
    }
}

/// run a piece of javascript on the site's page and wait for the answer
fn page(js: &str) -> R<Value> {
    let b = bridge()?;
    for _ in 0..6 {
        let id = b.next.fetch_add(1, SeqCst);
        let (tx, rx) = mpsc::channel();
        b.wait.lock().unwrap().insert(id, tx);
        tell(Msg::Run(format!("(async()=>{{{RQ}let o;try{{o={{ok:await(async()=>{{{js}}})()}}}}catch(e){{o={{err:String(e)}}}}window.ipc.postMessage(JSON.stringify({{id:{id},...o}}))}})()")));
        let r = rx.recv_timeout(Duration::from_secs(25));
        b.wait.lock().unwrap().remove(&id);
        match r {
            Ok(v) if v["err"].is_null() => return Ok(v["ok"].clone()),
            // the window didn't open or the page changed, so no answer is coming. retrying is safe, the requests are
            // the same
            Err(mpsc::RecvTimeoutError::Disconnected) => std::thread::sleep(Duration::from_millis(700)),
            _ => break,
        }
    }
    tell(Msg::Reset);
    Err(tr!("сайт молчит, попробуй ещё раз", "the site isn't answering, try again").into())
}

fn request(path: &str, method: &str, body: Option<&Value>) -> R<Value> {
    let v = page(&format!("return rq({},{},{})", json!(path), json!(method), body.unwrap_or(&Value::Null)))?;
    match v["status"].as_u64().unwrap_or(0) {
        200..=299 => Ok(v["data"].clone()),
        401 => Err(tr!("тебя разлогинило, зайди ещё раз", "you got logged out, sign in again").into()),
        s => {
            let d = &v["data"]["detail"];
            let t = d
                .as_str()
                .map(String::from)
                .or_else(|| d[0]["msg"].as_str().map(String::from))
                .unwrap_or_else(|| tf!("ошибка {s}", "error {s}"));
            Err(tf!("сайт ответил: {}", "the site said: {}", t.chars().take(300).collect::<String>()))
        }
    }
}

/// who's signed in. while the login form is open we leave the site alone
fn me(force: bool) -> R<Option<Me>> {
    let v = page(&format!("if(!{force}&&location.pathname===\"/login\")return null;return rq(\"/auth/me\")"))?;
    let d = &v["data"];
    let s = |k: &str| d[k].as_str().unwrap_or("").to_string();
    match v["status"].as_u64() {
        Some(200) if clean(&s("id")) && !s("username").is_empty() => {
            Ok(Some(Me { id: s("id"), nick: s("username"), name: s("display_name"), avatar: s("avatar_id") }))
        }
        None | Some(200 | 401) => Ok(None),
        Some(s) => Err(tf!("сайт выдал ошибку {s}", "the site threw error {s}")),
    }
}

struct Me {
    id: String,
    nick: String,
    name: String,
    avatar: String,
}

/// file names and addresses are made out of this
fn clean(s: &str) -> bool {
    !s.is_empty() && s.len() < 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// accounts. each has its own engine folder so logins don't mess with each other. here it's just the nick and folder
/// number
fn accounts() -> Value {
    let mut v = read("accounts.json".into());
    if !v["list"].is_array() {
        v = json!({"active": "", "list": []});
    }
    v
}

fn find<'a>(a: &'a Value, slot: &str) -> Option<&'a Value> {
    a["list"].as_array()?.iter().find(|x| x["slot"] == json!(slot))
}

fn active() -> String {
    let a = accounts();
    a["active"].as_str().filter(|s| clean(s) && find(&a, s).is_some()).unwrap_or("").to_string()
}

fn remember(slot: &str, m: &Me) -> R<()> {
    let mut a = accounts();
    let new = json!({"slot": slot, "id": m.id, "nick": m.nick, "name": m.name, "avatar": m.avatar});
    let list = a["list"].as_array_mut().unwrap();
    // same person signed in again: the fresh login takes the old spot in the list
    match list.iter().position(|x| x["slot"] == json!(slot) || x["id"] == json!(m.id)) {
        Some(i) => list[i] = new,
        None => list.push(new),
    }
    let mut seen = false;
    list.retain(|x| x["id"] != json!(m.id) || !std::mem::replace(&mut seen, true));
    a["active"] = json!(slot);
    write("accounts.json".into(), &a)
}

fn people() -> Value {
    let a = accounts();
    let list: Vec<Value> = a["list"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|x| {
            let pic = x["avatar"]
                .as_str()
                .filter(|i| clean(i))
                .map(|i| format!("{SITE}/api/v1/media/{i}"))
                .unwrap_or_default();
            json!({"slot": x["slot"], "nick": x["nick"], "name": x["name"], "avatar": pic})
        })
        .collect();
    json!({"active": active(), "list": list})
}

/// wipe folders of accounts that are gone from the list. if the engine still holds one, it stays till the next start
fn sweep() {
    let _ = std::fs::remove_dir_all(dir().join("site"));
    let a = accounts();
    for e in std::fs::read_dir(dir().join("accounts")).into_iter().flatten().flatten() {
        if find(&a, &e.file_name().to_string_lossy()).is_none() {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or("").replace("\r\n", "\n")
}

fn read(name: String) -> Value {
    std::fs::read_to_string(dir().join(name)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn write(name: String, v: &Value) -> R<()> {
    std::fs::create_dir_all(dir())
        .and_then(|_| std::fs::write(dir().join(name), v.to_string()))
        .map_err(|e| tf!("не вышло сохранить копию профиля: {e}", "couldn't save a copy of the profile: {e}"))
}

fn fields(p: &Value) -> Value {
    FIELDS.iter().map(|(_, k, _)| (k.to_string(), json!(text(&p[*k])))).collect::<serde_json::Map<_, _>>().into()
}

fn current(id: &str) -> R<Value> {
    let p = request(&format!("/people/{id}"), "GET", None)?;
    // without these fields we can't compare anything or back up the old profile
    if FIELDS.iter().all(|(_, k, _)| p[*k].is_string()) {
        Ok(fields(&p))
    } else {
        Err(tr!("сайт не отдал твой профиль", "the site didn't give your profile").into())
    }
}

/// what will change on the profile. empty theme fields leave your text alone, and widgets uploaded from here earlier
/// give way to what was there before them
fn changes(t: &Value, id: &str, now: &Value) -> R<Value> {
    let b = theme::build(t);
    if let Some(s) = b["stats"].as_array().into_iter().flatten().find(|s| s["len"].as_u64() > s["max"].as_u64()) {
        return Err(tf!(
            "{}: не влезает, {} из {} знаков",
            "{}: doesn't fit, {} of {} characters",
            s["label"].as_str().unwrap_or(""),
            s["len"],
            s["max"]
        ));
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
    // every state stays in the folder, and "put it back" leads to what was there before this app
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    write(format!("history-{id}-{time}.json"), now)?;
    let ours =
        read(format!("last-{id}.json"))["html_css_code"].as_str().is_some_and(|l| l == text(&now["html_css_code"]));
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
        // the theme is already up, this record is just for later
        let _ = write(format!("last-{id}.json"), &last);
    }
    Ok(())
}

pub fn api(action: &str, body: &str) -> R<Value> {
    let b = bridge()?;
    let v: Value = serde_json::from_str(body).map_err(|_| tr!("файл темы битый", "the theme is broken"))?;
    match action {
        "accounts" => return Ok(people()),
        // theme and settings also live in a file: the engine's storage is tied to the port, and the port can be taken
        "load" => return Ok(read("state.json".into())),
        "save" => return write("state.json".into(), &v).map(|_| Value::Null),
        "folder" => {
            let _ = std::fs::create_dir_all(dir());
            crate::open_dir(&dir());
            return Ok(Value::Null);
        }
        "update" => {
            upgrade()?;
            tell(Msg::Quit);
            return Ok(Value::Null);
        }
        "theme" => {
            tell(Msg::Theme(match v["ui"].as_str() {
                Some("dark") => Some(Theme::Dark),
                Some("light") => Some(Theme::Light),
                _ => None,
            }));
            return Ok(Value::Null);
        }
        _ => {}
    }
    let _one = b.busy.lock().unwrap_or_else(|e| e.into_inner());
    let who = |m: &Me| json!({"nick": m.nick, "url": format!("{SITE}/profile/{}", m.nick), "backup": dir().join(format!("backup-{}.json", m.id)).exists()});
    let adding = || b.adding.lock().unwrap().clone();
    let drop_new = || {
        let new = b.adding.lock().unwrap().take();
        if let Some(s) = new {
            tell(Msg::Slot(active()));
            tell(Msg::Forget(s));
        }
    };
    match action {
        "check" | "login" | "add" | "wait" => {
            let slot = match (action, adding(), active()) {
                ("wait", Some(s), _) => s,
                ("check" | "login" | "wait", _, s) if !s.is_empty() => s,
                ("check", ..) => return Ok(json!({"none": true})),
                ("wait", ..) => return Ok(json!({"closed": true})),
                _ => {
                    let s = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis())
                        .unwrap_or(0)
                        .to_string();
                    *b.adding.lock().unwrap() = Some(s.clone());
                    s
                }
            };
            tell(Msg::Slot(slot.clone()));
            let new = adding().as_ref() == Some(&slot);
            // a folder we just made can't have a login in it
            if action == "wait" || !new {
                if let Some(m) = me(action != "wait")? {
                    remember(&slot, &m)?;
                    *b.adding.lock().unwrap() = None;
                    tell(Msg::Hide);
                    return Ok(who(&m));
                }
            }
            match action {
                "check" => return Ok(json!({"expired": true})),
                "wait" if !b.shown.load(SeqCst) => drop_new(),
                "wait" => {}
                _ => {
                    b.shown.store(true, SeqCst);
                    tell(Msg::Login(tr!("вход в spaceten", "sign in to spaceten").into()));
                }
            }
            return Ok(json!({"closed": !b.shown.load(SeqCst)}));
        }
        "cancel" => {
            tell(Msg::Hide);
            drop_new();
            return Ok(Value::Null);
        }
        "use" | "remove" => {
            let mut a = accounts();
            let slot = v["slot"]
                .as_str()
                .filter(|s| clean(s) && find(&a, s).is_some())
                .ok_or(tr!("такого аккаунта в списке нет", "that account isn't on the list"))?
                .to_string();
            if action == "use" {
                a["active"] = json!(slot);
            } else {
                // sign out on the site too. if it's offline, at least forget the login here
                tell(Msg::Slot(slot.clone()));
                if matches!(me(true), Ok(Some(_))) {
                    let _ = request("/auth/logout", "POST", None);
                }
                let list = a["list"].as_array_mut().unwrap();
                list.retain(|x| x["slot"] != json!(slot));
                if a["active"] == json!(slot) {
                    a["active"] = a["list"][0]["slot"].as_str().unwrap_or("").into();
                }
            }
            write("accounts.json".into(), &a)?;
            tell(Msg::Slot(active()));
            if action == "remove" {
                tell(Msg::Forget(slot));
                sweep();
            }
            return Ok(people());
        }
        _ => {}
    }
    let slot = active();
    if slot.is_empty() {
        return Err(tr!("сначала добавь аккаунт", "add an account first").into());
    }
    tell(Msg::Slot(slot));
    let m = me(true)?.ok_or(tr!("тебя разлогинило, зайди ещё раз", "you got logged out, sign in again"))?;
    let (id, nick) = (m.id.clone(), m.nick.clone());
    // you said yes to one profile, so we don't write to another
    if !matches!(action, "plan" | "current") && v["nick"] != json!(nick) {
        return Err(
            tr!("на сайте уже другой аккаунт, начни заново", "the site has another account open, start over").into()
        );
    }
    let now = current(&id)?;
    match action {
        // what's on the profile right now. stuff uploaded from here opens with all its settings, other code gets
        // split into fields
        "current" => {
            let (last, saved) = (read(format!("last-{id}.json")), read(format!("theme-{id}.json")));
            let same = FIELDS.iter().all(|(_, k, _)| last[*k].as_str().is_none_or(|l| l == text(&now[*k])));
            // a theme that was once loaded here as a chunk of code hasn't become settings yet
            let lump = saved["widgets"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|w| w["kind"] == "html" || w["data"]["source"] == json!(format!("{SITE}/profile/{nick}")));
            let native = saved.is_object() && last["html_css_code"].is_string() && same;
            if native && !lump {
                return Ok(json!({"theme": saved}));
            }
            let s = |k: &str| text(&now[k]);
            if let Some(t) = reverse::read(&s("html_css_code"), &s("about"), &s("meet")) {
                return Ok(json!({"theme": t}));
            }
            if native {
                return Ok(json!({"theme": saved}));
            }
            let mut tpl = collect::adapt(now["html_css_code"].as_str().unwrap_or("")).unwrap_or_default();
            if tpl.is_object() {
                tpl["type"] = json!("theme");
                tpl["title"] = json!(nick);
                tpl["author"] = json!(nick);
                tpl["source"] = json!(format!("{SITE}/profile/{nick}"));
            }
            Ok(json!({"tpl": tpl, "about": now["about"], "meet": now["meet"]}))
        }
        "plan" => {
            let c = changes(&v["theme"], &id, &now)?;
            let list: Vec<Value> = FIELDS
                .iter()
                .filter(|f| c.get(f.1).is_some())
                .map(|f| json!({"label": f.2, "old": !text(&now[f.1]).is_empty(), "clear": c[f.1] == json!("")}))
                .collect();
            Ok(json!({"fields": list}))
        }
        "upload" => {
            let c = changes(&v["theme"], &id, &now)?;
            if c.as_object().is_some_and(|c| !c.is_empty()) {
                patch(&id, &now, &c, true)?;
            }
            let _ = write(format!("theme-{id}.json"), &v["theme"]);
            Ok(who(&m))
        }
        "restore" => {
            let old = read(format!("backup-{id}.json"));
            if !old["html_css_code"].is_string() {
                return Err(tr!("сохранённой копии нет", "there's no saved copy").into());
            }
            patch(&id, &now, &fields(&old), false)?;
            Ok(who(&m))
        }
        _ => Err(tr!("нет такого действия", "no such action").into()),
    }
}

/// the edge engine. the system usually has it, if not, the one next to the browser will do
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

/// navigation in the main window. on mac and linux embedded players land here too, so the check is softer there
fn inside(url: &str, home: &str) -> bool {
    url == "about:blank"
        || url.strip_prefix(home).is_some_and(|r| r.is_empty() || r.starts_with(['/', '?', '#']))
        || (!cfg!(windows) && url.starts_with("https://"))
}

fn outside(url: String) -> bool {
    crate::open_url(&url);
    false
}

fn site_window(
    target: &tao::event_loop::EventLoopWindowTarget<Msg>,
    icon: Option<Icon>,
    slot: &str,
    theme: Option<Theme>,
) -> R<(Window, WebView)> {
    let w = WindowBuilder::new()
        .with_title("spaceten")
        .with_window_icon(icon)
        .with_theme(theme)
        .with_visible(false)
        .with_inner_size(LogicalSize::new(900, 720))
        .build(target)
        .map_err(|e| e.to_string())?;
    // the site's data doesn't mix with the editor or with other accounts
    let ctx = Box::leak(Box::new(WebContext::new(Some(dir().join("accounts").join(slot)))));
    let name = slot.to_string();
    let b = WebViewBuilder::with_web_context(ctx)
        .with_url(format!("{SITE}/login"))
        .with_navigation_handler(|u| inside(&u, SITE))
        .with_new_window_req_handler(outside)
        .with_on_page_load_handler(move |e, _| tell(Msg::Loaded(name.clone(), matches!(e, PageLoadEvent::Finished))))
        .with_ipc_handler(|rq| {
            if !rq.uri().to_string().strip_prefix(SITE).is_some_and(|r| r.is_empty() || r.starts_with('/')) {
                return;
            }
            let (Some(b), Ok(v)) = (BRIDGE.get(), serde_json::from_str::<Value>(rq.body())) else { return };
            if let Some(tx) = v["id"].as_u64().and_then(|id| b.wait.lock().unwrap().remove(&id)) {
                let _ = tx.send(v);
            }
        });
    #[cfg(target_os = "macos")]
    let b = {
        use wry::WebViewBuilderExtDarwin;
        let mut key = [0u8; 16];
        slot.bytes().take(16).enumerate().for_each(|(i, c)| key[i] = c);
        b.with_data_store_identifier(key)
    };
    let v = attach(b, &w).map_err(|e| e.to_string())?;
    Ok((w, v))
}

/// the new file takes the old one's place and starts. the old one gets renamed, windows won't delete a running file
fn upgrade() -> R<()> {
    let body = crate::fetch::download()?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let (new, old) = (exe.with_extension("new"), exe.with_extension("old"));
    let deny = |_| {
        tr!(
            "в эту папку не записать. перенеси программу в другую, например в загрузки",
            "can't write to this folder. move the app somewhere else, like downloads"
        )
        .to_string()
    };
    std::fs::write(&new, body).map_err(deny)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755)).map_err(deny)?;
    }
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&exe, &old).map_err(deny)?;
    let args = std::env::args_os().skip(1).filter(|a| a != "--updated");
    let run =
        std::fs::rename(&new, &exe).and_then(|_| std::process::Command::new(&exe).args(args).arg("--updated").spawn());
    if run.is_err() {
        let _ = std::fs::remove_file(&exe);
        let _ = std::fs::rename(&old, &exe);
        return Err(tr!(
            "новая версия не запустилась, оставил старую",
            "the new version didn't start, kept the old one"
        )
        .into());
    }
    Ok(())
}

/// waits for the previous version to close and removes its file
pub fn after_update(wait: bool) {
    let Ok(old) = std::env::current_exe().map(|e| e.with_extension("old")) else { return };
    for _ in 0..if wait { 60 } else { 1 } {
        if !old.exists() || std::fs::remove_file(&old).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    if wait {
        std::thread::sleep(Duration::from_millis(700));
    }
}

/// only returns if the window didn't open
pub fn run(url: &str) -> String {
    if !engine() {
        return tr!("на компе нет webview2", "webview2 isn't installed").into();
    }
    sweep();
    let events = EventLoopBuilder::<Msg>::with_user_event().build();
    let icon = Icon::from_rgba(crate::icon::rgba(4), 64, 64).ok();
    let window = match WindowBuilder::new()
        .with_title("spaceten studio")
        .with_window_icon(icon.clone())
        .with_inner_size(LogicalSize::new(1320, 820))
        .with_min_inner_size(LogicalSize::new(720, 480))
        .build(&events)
    {
        Ok(w) => w,
        Err(e) => return e.to_string(),
    };
    let _ = BRIDGE.set(Bridge {
        proxy: Mutex::new(events.create_proxy()),
        wait: Mutex::default(),
        next: AtomicU64::new(1),
        shown: AtomicBool::new(false),
        busy: Mutex::new(()),
        adding: Mutex::default(),
    });
    let home = url.trim_end_matches('/').to_string();
    let ctx = Box::leak(Box::new(WebContext::new(Some(dir().join("editor")))));
    let b = WebViewBuilder::with_web_context(ctx)
        .with_url(url)
        .with_clipboard(true)
        .with_navigation_handler(move |u| inside(&u, &home))
        .with_new_window_req_handler(outside);
    let view = match attach(b, &window) {
        Ok(v) => v,
        Err(e) => return e.to_string(),
    };

    // account windows live until you quit: the engine won't open the same folder right after closing it
    let mut sites: HashMap<String, Site> = HashMap::new();
    let (mut slot, mut theme) = (String::new(), None);
    events.run(move |event, target, flow| {
        *flow = ControlFlow::Wait;
        let _ = &view;
        let shown = |v: bool| BRIDGE.get().unwrap().shown.store(v, SeqCst);
        match event {
            Event::WindowEvent { window_id, event: WindowEvent::CloseRequested, .. } => {
                if window_id == window.id() {
                    *flow = ControlFlow::Exit;
                } else if let Some(x) = sites.values().find(|x| x.window.id() == window_id) {
                    x.window.set_visible(false);
                    shown(false);
                }
            }
            Event::UserEvent(m) => {
                let cur = slot.clone();
                let at = match m {
                    Msg::Slot(s) => {
                        if s != slot {
                            if let Some(x) = sites.get(&slot) {
                                x.window.set_visible(false);
                            }
                            shown(false);
                            slot = s;
                        }
                        return;
                    }
                    Msg::Quit => {
                        *flow = ControlFlow::Exit;
                        return;
                    }
                    Msg::Forget(s) => {
                        sites.remove(&s);
                        return;
                    }
                    Msg::Theme(t) => {
                        theme = t;
                        window.set_theme(theme);
                        sites.values().for_each(|x| x.window.set_theme(theme));
                        return;
                    }
                    Msg::Loaded(ref s, _) => s,
                    _ => &cur,
                };
                let fresh = !sites.contains_key(at);
                if matches!(m, Msg::Run(_) | Msg::Login(_)) && !at.is_empty() && fresh {
                    match site_window(target, icon.clone(), at, theme) {
                        Ok((window, view)) => {
                            drop(sites.insert(at.clone(), Site { window, view, loaded: false, queue: vec![] }))
                        }
                        Err(e) => {
                            eprintln!("the site window didn't open: {e}");
                            // nothing to wait for: whoever asked finds out right away and tries again
                            BRIDGE.get().unwrap().wait.lock().unwrap().clear();
                            return;
                        }
                    }
                }
                let Some(x) = sites.get_mut(at) else { return };
                match m {
                    Msg::Run(js) if x.loaded => drop(x.view.evaluate_script(&js)),
                    Msg::Run(js) => x.queue.push(js),
                    Msg::Loaded(ref at, on) => {
                        x.loaded = on;
                        if on {
                            x.queue.drain(..).for_each(|js| drop(x.view.evaluate_script(&js)));
                        } else if *at == slot && x.queue.is_empty() {
                            // the question we asked the old page died with it
                            BRIDGE.get().unwrap().wait.lock().unwrap().clear();
                        }
                    }
                    Msg::Login(title) => {
                        x.window.set_title(&title);
                        // a new window already opens this page itself
                        if !fresh {
                            let _ = x.view.load_url(&format!("{SITE}/login"));
                        }
                        x.window.set_visible(true);
                        x.window.set_focus();
                        shown(true);
                    }
                    Msg::Hide => {
                        x.window.set_visible(false);
                        shown(false);
                    }
                    Msg::Reset => {
                        x.queue.clear();
                        let _ = x.view.load_url(&format!("{SITE}/login"));
                    }
                    Msg::Slot(_) | Msg::Forget(_) | Msg::Theme(_) | Msg::Quit => {}
                }
            }
            _ => {}
        }
    })
}
