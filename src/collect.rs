//! the catalog: turns layouts people posted into widgets with normal fields.
//! run it with `spaceten-studio collect --out catalog`.
//! we only take the layouts section, people share stuff there on purpose. from profiles it's just nameless palettes.

use crate::art;
use crate::fetch;
use crate::theme::{img_url, link_url};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::time::Duration;

const SITE: &str = "https://144.31.192.138";
const PAUSE: Duration = Duration::from_millis(400);

// css parsing

pub enum Ev<'a> {
    Open(&'a str),
    Decl(&'a str, &'a str),
    At(&'a str),
    Close,
}

fn no_comments(css: &str) -> String {
    let mut o = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(i) = rest.find("/*") {
        o.push_str(&rest[..i]);
        rest = rest[i + 2..].find("*/").map(|j| &rest[i + 2 + j + 2..]).unwrap_or("");
    }
    o + rest
}

pub fn walk(css: &str, f: &mut dyn FnMut(Ev)) {
    let css = no_comments(css).replace("<!--", "").replace("-->", "");
    let mut buf = String::new();
    let (mut depth, mut paren) = (0usize, 0i32);
    let mut quote: Option<char> = None;
    let mut prev = ' ';
    // a stray bracket or ";" between rules kills the next rule, browsers just drop it.
    // we do the same, otherwise the theme won't look like it does on the site
    let (mut broken, mut skip) = (false, false);
    let decl = |buf: &mut String, depth: usize, f: &mut dyn FnMut(Ev)| {
        let b = buf.trim();
        if b.starts_with('@') {
            f(Ev::At(b));
        } else if depth > 0 {
            if let Some((p, v)) = b.split_once(':') {
                if !v.trim().is_empty() {
                    f(Ev::Decl(p.trim(), v.trim()));
                }
            }
        }
        buf.clear();
    };
    for c in css.chars() {
        if let Some(q) = quote {
            buf.push(c);
            // an unclosed quote ends with the line
            if (c == q && prev != '\\') || c == '\n' {
                quote = None;
            }
            prev = c;
            continue;
        }
        match c {
            '"' | '\'' => {
                quote = Some(c);
                buf.push(c);
            }
            '(' => {
                paren += 1;
                buf.push(c);
            }
            ')' => {
                paren = (paren - 1).max(0);
                buf.push(c);
            }
            '{' if paren == 0 => {
                if depth == 0 && broken {
                    skip = true;
                }
                if !skip {
                    f(Ev::Open(buf.trim()));
                }
                buf.clear();
                depth += 1;
            }
            ';' if paren == 0 => {
                if depth == 0 && !buf.trim().is_empty() && !buf.trim().starts_with('@') {
                    broken = true;
                }
                if skip || broken {
                    buf.clear();
                } else {
                    decl(&mut buf, depth, f);
                }
            }
            '}' => {
                paren = 0;
                if depth == 0 {
                    broken = true;
                    buf.clear();
                } else {
                    depth -= 1;
                    if skip {
                        buf.clear();
                    } else {
                        decl(&mut buf, depth + 1, f);
                        f(Ev::Close);
                    }
                    if depth == 0 {
                        (broken, skip) = (false, false);
                    }
                }
            }
            c => buf.push(c),
        }
        prev = c;
    }
    if !skip {
        decl(&mut buf, depth, f);
        for _ in 0..depth {
            f(Ev::Close);
        }
    }
}

const NAMED: &[(&str, &str)] = &[
    ("white", "#ffffff"),
    ("black", "#000000"),
    ("red", "#ff0000"),
    ("blue", "#0000ff"),
    ("green", "#008000"),
    ("lime", "#00ff00"),
    ("pink", "#ffc0cb"),
    ("hotpink", "#ff69b4"),
    ("deeppink", "#ff1493"),
    ("lightpink", "#ffb6c1"),
    ("purple", "#800080"),
    ("violet", "#ee82ee"),
    ("indigo", "#4b0082"),
    ("magenta", "#ff00ff"),
    ("fuchsia", "#ff00ff"),
    ("cyan", "#00ffff"),
    ("aqua", "#00ffff"),
    ("yellow", "#ffff00"),
    ("orange", "#ffa500"),
    ("gold", "#ffd700"),
    ("gray", "#808080"),
    ("grey", "#808080"),
    ("silver", "#c0c0c0"),
    ("lightgray", "#d3d3d3"),
    ("lightgrey", "#d3d3d3"),
    ("darkgray", "#a9a9a9"),
    ("brown", "#a52a2a"),
    ("maroon", "#800000"),
    ("darkred", "#8b0000"),
    ("crimson", "#dc143c"),
    ("navy", "#000080"),
    ("darkblue", "#00008b"),
    ("teal", "#008080"),
    ("skyblue", "#87ceeb"),
    ("lightblue", "#add8e6"),
    ("lightgreen", "#90ee90"),
    ("darkgreen", "#006400"),
    ("lavender", "#e6e6fa"),
    ("plum", "#dda0dd"),
    ("orchid", "#da70d6"),
    ("beige", "#f5f5dc"),
    ("ivory", "#fffff0"),
    ("snow", "#fffafa"),
    ("whitesmoke", "#f5f5f5"),
    ("tomato", "#ff6347"),
    ("salmon", "#fa8072"),
    ("coral", "#ff7f50"),
];

pub enum Tok {
    Raw(String),
    Color(String, i64),
    Url(String),
}

pub fn tokens(val: &str, named: bool) -> Vec<Tok> {
    let c: Vec<char> = val.chars().collect();
    let mut out: Vec<Tok> = vec![];
    let raw = |out: &mut Vec<Tok>, s: &str| match out.last_mut() {
        Some(Tok::Raw(r)) => r.push_str(s),
        _ => out.push(Tok::Raw(s.into())),
    };
    let ident = |ch: char| ch.is_alphanumeric() || ch == '-' || ch == '_';
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch == '"' || ch == '\'' {
            let mut j = i + 1;
            while j < c.len() && c[j] != ch {
                j += if c[j] == '\\' { 2 } else { 1 };
            }
            let j = (j + 1).min(c.len());
            raw(&mut out, &c[i..j].iter().collect::<String>());
            i = j;
        } else if ch == '#' {
            let mut j = i + 1;
            while j < c.len() && ident(c[j]) {
                j += 1;
            }
            let h: String = c[i + 1..j].iter().collect::<String>().to_lowercase();
            let full = if h.len() == 3 || h.len() == 4 { h.chars().flat_map(|x| [x, x]).collect() } else { h.clone() };
            if (full.len() == 6 || full.len() == 8) && full.bytes().all(|b| b.is_ascii_hexdigit()) {
                let a = if full.len() == 8 {
                    (i64::from_str_radix(&full[6..], 16).unwrap_or(255) as f32 / 2.55).round() as i64
                } else {
                    100
                };
                out.push(Tok::Color(format!("#{}", &full[..6]), a));
            } else {
                raw(&mut out, &format!("#{h}"));
            }
            i = j;
        } else if ch.is_alphabetic() || ch == '-' {
            let mut j = i;
            while j < c.len() && ident(c[j]) {
                j += 1;
            }
            let w: String = c[i..j].iter().collect();
            let lw = w.to_lowercase();
            if j < c.len() && c[j] == '(' && ["url", "rgb", "rgba"].contains(&lw.as_str()) {
                let mut k = j + 1;
                let mut q = None;
                while k < c.len() {
                    match (q, c[k]) {
                        (None, '"' | '\'') => q = Some(c[k]),
                        (None, ')') => break,
                        (Some(x), y) if x == y => q = None,
                        _ => {}
                    }
                    k += 1;
                }
                let inner: String = c[j + 1..k.min(c.len())].iter().collect();
                i = (k + 1).min(c.len());
                if lw == "url" {
                    out.push(Tok::Url(inner.trim().trim_matches(['"', '\'']).trim().into()));
                    continue;
                }
                let n: Vec<f32> = inner
                    .split([',', ' ', '/'])
                    .filter(|s| !s.trim().is_empty())
                    .filter_map(|s| {
                        let s = s.trim();
                        s.strip_suffix('%')
                            .and_then(|p| p.parse::<f32>().ok().map(|p| p / 100.0))
                            .or_else(|| s.parse().ok())
                    })
                    .collect();
                if n.len() >= 3 && !inner.contains("var(") {
                    let b = |x: f32| x.clamp(0.0, 255.0) as u8;
                    let a = n.get(3).map(|a| (a.clamp(0.0, 1.0) * 100.0).round() as i64).unwrap_or(100);
                    out.push(Tok::Color(format!("#{:02x}{:02x}{:02x}", b(n[0]), b(n[1]), b(n[2])), a));
                } else {
                    raw(&mut out, &format!("{w}({inner})"));
                }
            } else {
                match NAMED.iter().find(|x| named && x.0 == lw && !(j < c.len() && c[j] == '(')) {
                    Some((_, h)) => out.push(Tok::Color(h.to_string(), 100)),
                    None => raw(&mut out, &w),
                }
                i = j.max(i + 1);
            }
        } else {
            raw(&mut out, &ch.to_string());
            i += 1;
        }
    }
    out
}

fn takes_color(prop: &str) -> bool {
    let p = prop.to_lowercase();
    p.starts_with("--")
        || ["color", "background", "border", "shadow", "outline", "fill", "stroke", "decoration", "filter"]
            .iter()
            .any(|k| p.contains(k))
}

// human names for fields

fn place(sel: &str) -> String {
    let s = sel.to_lowercase();
    const P: &[(&str, &str)] = &[
        ("heading", "заголовки"),
        ("profile-pic", "аватарка"),
        ("pfp", "аватарка"),
        ("friend", "друзья"),
        ("person", "друзья"),
        ("comment", "комментарии"),
        ("contact", "блок контактов"),
        ("blurb", "о себе"),
        ("online", "онлайн"),
        ("mood", "настроение"),
        ("url-info", "адрес"),
        ("table", "таблицы"),
        ("td", "таблицы"),
        ("nav", "меню"),
        (".links", "меню"),
        ("header", "шапка"),
        ("search", "поиск"),
        ("footer", "подвал"),
        ("h1", "имя"),
        ("main", "страница"),
        ("container", "страница"),
        (".profile", "страница"),
        ("body", "фон"),
        ("html", "фон"),
        (":root", "тема"),
        ("button", "кнопки"),
        ("img", "картинки"),
    ];
    if let Some((_, l)) = P.iter().find(|(k, _)| s.contains(k)) {
        return l.to_string();
    }
    if s.split(',').any(|x| x.trim() == "a" || x.trim().starts_with("a:") || x.trim().ends_with(" a")) {
        return "ссылки".into();
    }
    let w: String = s
        .split([',', ' ', ':', '>'])
        .find(|x| !x.is_empty())
        .unwrap_or("")
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-')
        .collect();
    if w.is_empty() {
        "оформление".into()
    } else {
        art::cut(&w.replace('-', " "), 22)
    }
}

fn label(sel: &str, prop: &str) -> String {
    if let Some(v) = prop.strip_prefix("--") {
        let known = match v.to_lowercase().as_str() {
            "text" | "text-color" => "текст",
            "links" | "link" => "ссылки",
            "bg" | "background" | "background-color" => "фон",
            "lighter-blue" => "заголовки слева",
            "light-orange" => "заголовки справа",
            "dark-orange" => "текст заголовков справа",
            "even-lighter-blue" => "таблица: названия",
            "lightest-blue" => "таблица: значения",
            "logo-blue" => "шапка",
            "darker-blue" => "меню",
            "even-lighter-orange" => "комментарии",
            _ => "",
        };
        return if known.is_empty() { art::cut(&v.replace(['-', '_'], " "), 26) } else { known.into() };
    }
    let p = prop.to_lowercase();
    let what = if p.contains("background") {
        "фон"
    } else if p.contains("border") || p.contains("outline") {
        "рамка"
    } else if p.contains("shadow") || p == "filter" {
        "свечение"
    } else {
        "текст"
    };
    let pl = place(sel);
    if pl == "фон" && what == "фон" {
        "фон страницы".into()
    } else {
        format!("{pl}: {what}")
    }
}

// template adapter

#[derive(Default)]
struct Fields {
    list: Vec<Value>,
    colors: Vec<(String, usize, String)>,
    seen: BTreeMap<String, String>,
}
impl Fields {
    /// same values share one field: change it once, it changes everywhere
    fn add(&mut self, kind: &str, letter: char, value: &str, label: String, extra: Value) -> String {
        let id = format!("{letter}\u{1}{value}");
        if let Some(k) = self.seen.get(&id) {
            return k.clone();
        }
        let key = format!("{letter}{}", self.list.iter().filter(|f| f["type"] == kind).count() + 1);
        let same = self.list.iter().filter(|f| f["base"] == json!(label)).count();
        let shown = if same > 0 { format!("{label} {}", same + 1) } else { label.clone() };
        let mut f = json!({"key": key, "type": kind, "label": shown, "base": label, "value": value});
        if let (Some(o), Some(x)) = (f.as_object_mut(), extra.as_object()) {
            o.extend(x.clone());
        }
        self.list.push(f);
        self.seen.insert(id, key.clone());
        key
    }
    fn color(&mut self, hex: &str, a: i64, label: String) -> String {
        let i = match self.colors.iter().position(|c| c.0 == hex) {
            Some(i) => {
                self.colors[i].1 += 1;
                i
            }
            None => {
                self.colors.push((hex.into(), 1, label));
                self.colors.len() - 1
            }
        };
        format!("⟦c{}:{a}⟧", i + 1)
    }
}

fn css_template(css: &str, fl: &mut Fields, fonts: &mut Vec<String>) -> String {
    let mut o = String::new();
    let mut stack: Vec<String> = vec![];
    walk(css, &mut |ev| match ev {
        Ev::Open(p) => {
            stack.push(p.to_string());
            o.push_str(&p.split_whitespace().collect::<Vec<_>>().join(" "));
            o.push('{');
        }
        Ev::Close => {
            stack.pop();
            o.push_str("}\n");
        }
        Ev::At(s) => {
            // the site ignores font imports, so we remember the fonts themselves
            if s.starts_with("@import") && s.contains("fonts.googleapis.com") {
                for f in s.split("family=").skip(1) {
                    let n: String = f
                        .split([':', '&', '"', '\'', ')', '|', ';'])
                        .next()
                        .unwrap_or("")
                        .replace('+', " ")
                        .replace("%20", " ");
                    if !n.is_empty()
                        && n.len() <= 50
                        && n.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ')
                        && !fonts.contains(&n)
                        && fonts.len() < 3
                    {
                        fonts.push(n);
                    }
                }
            }
        }
        Ev::Decl(p, v) => {
            let sel = stack
                .iter()
                .rev()
                .find(|s| !s.ends_with('%') && *s != "from" && *s != "to")
                .cloned()
                .unwrap_or_default();
            let face = sel.starts_with("@font-face");
            let mut val = String::new();
            let mut ok = true;
            for t in tokens(v, takes_color(p)) {
                match t {
                    Tok::Raw(s) => val.push_str(&s),
                    Tok::Color(h, a) => val.push_str(&fl.color(&h, a, label(&sel, p))),
                    Tok::Url(u) if u.starts_with("data:image/") || face => {
                        val.push_str(&format!("url(\"{}\")", u.replace('"', "%22")))
                    }
                    Tok::Url(u) => match Some(if u.starts_with("//") { format!("https:{u}") } else { u })
                        .filter(|u| !u.starts_with("http:"))
                        .and_then(|u| img_url(&u))
                    {
                        Some(u) => {
                            let l = if p == "cursor" {
                                "курсор".to_string()
                            } else {
                                format!("{}: картинка", place(&sel))
                            };
                            let k = fl.add("image", 'i', &u, l, json!({}));
                            val.push_str(&format!("url(\"⟦{k}⟧\")"));
                        }
                        None => ok = false,
                    },
                }
            }
            if ok {
                o.push_str(&format!("{p}:{};", val.split_whitespace().collect::<Vec<_>>().join(" ")));
            }
        }
    });
    o
}

const TAGS: &str = " a abbr address article aside b bdi bdo blockquote br caption center cite code col colgroup data dd del details dfn div dl dt em fieldset figcaption figure font footer h1 h2 h3 h4 h5 h6 header hgroup hr i iframe img ins kbd label legend li main map marquee mark menu meter nav ol output p picture pre progress q s samp section small source span strike strong sub summary sup table tbody td tfoot th thead time tr u ul var wbr blink ";
const DROP: &[&str] = &["script", "svg", "object", "template", "textarea", "select", "video", "audio", "math", "style"];

fn unescape(s: &str) -> String {
    s.replace("&nbsp;", " ")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn html_template(html: &str, fl: &mut Fields) -> String {
    let mut o = String::new();
    let mut rest = html;
    loop {
        let Some(i) = rest.find('<') else {
            push_text(&mut o, rest, fl);
            break;
        };
        push_text(&mut o, &rest[..i], fl);
        rest = &rest[i..];
        if rest.starts_with("<!--") {
            rest = rest.find("-->").map(|j| &rest[j + 3..]).unwrap_or("");
            continue;
        }
        let Some(end) = tag_end(rest) else { break };
        let tag = &rest[1..end];
        rest = &rest[end + 1..];
        let close = tag.starts_with('/');
        let name: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_lowercase();
        if DROP.contains(&name.as_str()) {
            if !close && !tag.ends_with('/') {
                let stop = format!("</{name}");
                let low = rest.to_ascii_lowercase();
                rest = low.find(&stop).and_then(|j| rest[j..].find('>').map(|k| &rest[j + k + 1..])).unwrap_or("");
            }
            continue;
        }
        if !TAGS.contains(&format!(" {name} ")) || name.is_empty() {
            continue;
        }
        if close {
            if name != "iframe" {
                o.push_str(&format!("</{name}>"));
            }
            continue;
        }
        let at = attrs(&tag[name.len()..]);
        let get = |k: &str| at.iter().find(|a| a.0 == k).map(|a| a.1.clone()).unwrap_or_default();
        let mut keep = String::new();
        for (k, v) in &at {
            let ok = [
                "class",
                "id",
                "title",
                "alt",
                "width",
                "height",
                "open",
                "direction",
                "behavior",
                "loop",
                "scrollamount",
                "scrolldelay",
                "color",
                "size",
                "face",
                "colspan",
                "rowspan",
                "dir",
            ]
            .contains(&k.as_str());
            if ok && v.len() < 300 {
                keep += &format!(" {k}=\"{}\"", art::esc(v));
            } else if k == "style" {
                let mut none = vec![];
                let s = css_template(&format!("{}{{{v}}}", if name == "img" { "img" } else { "block" }), fl, &mut none);
                let s = s.split_once('{').map(|x| x.1.trim_end().trim_end_matches('}')).unwrap_or("");
                keep += &format!(" style=\"{}\"", s.replace('"', "'"));
            }
        }
        match name.as_str() {
            "iframe" => {
                let src = get("src").replace("&;amp;;", "&").replace("&;", "&").replace("//?", "?");
                if let Some(e) = fetch::embed(&src) {
                    let auto = src.contains("autoplay=1");
                    let k = fl.add(
                        "music",
                        'm',
                        &e.page,
                        "трек".into(),
                        json!({"auto": auto, "loop": src.contains("loop=")}),
                    );
                    o.push_str(&format!("<iframe{keep} src=\"⟦{k}⟧\"></iframe>"));
                }
            }
            "img" => {
                if let Some(u) = img_url(&get("src")) {
                    let k = fl.add("image", 'i', &u, "картинка".into(), json!({}));
                    o.push_str(&format!("<img{keep} src=\"⟦{k}⟧\">"));
                }
            }
            "a" => match link_url(&get("href")) {
                Some(u) => {
                    let k = fl.add("link", 'l', &u, "ссылка".into(), json!({}));
                    o.push_str(&format!("<a{keep} href=\"⟦{k}⟧\">"));
                }
                None => o.push_str(&format!("<a{keep}>")),
            },
            _ => o.push_str(&format!("<{name}{keep}>")),
        }
    }
    o.trim().to_string()
}

fn push_text(o: &mut String, s: &str, fl: &mut Fields) {
    let t = unescape(&s.split_whitespace().collect::<Vec<_>>().join(" "));
    // bits of css that fell out of <style> aren't text, skip them
    if t.is_empty() || (t.contains('{') && t.contains('}')) {
        return;
    }
    if s.starts_with(char::is_whitespace) && !o.is_empty() {
        o.push(' ');
    }
    if t.chars().filter(|c| c.is_alphanumeric()).count() >= 2 {
        let k = fl.add("text", 't', &t, "текст".into(), json!({}));
        o.push_str(&format!("⟦{k}⟧"));
    } else {
        o.push_str(&art::esc(&t));
    }
    if s.ends_with(char::is_whitespace) {
        o.push(' ');
    }
}

fn tag_end(s: &str) -> Option<usize> {
    let mut q = None;
    for (i, c) in s.char_indices() {
        match (q, c) {
            (None, '"' | '\'') => q = Some(c),
            (None, '>') => return Some(i),
            (Some(x), y) if x == y => q = None,
            _ => {}
        }
    }
    s.find('>')
}

fn attrs(s: &str) -> Vec<(String, String)> {
    let mut out = vec![];
    let mut r = s.trim().trim_end_matches('/');
    while !r.is_empty() {
        let n = r.find(|c: char| c == '=' || c.is_whitespace()).unwrap_or(r.len());
        let name = r[..n].to_lowercase();
        r = r[n..].trim_start();
        let mut val = String::new();
        if let Some(x) = r.strip_prefix('=') {
            let x = x.trim_start();
            let q = x.chars().next().filter(|c| *c == '"' || *c == '\'');
            let (v, rest) = match q {
                Some(q) => x[1..].split_once(q).unwrap_or((&x[1..], "")),
                None => x.split_once(char::is_whitespace).unwrap_or((x, "")),
            };
            val = unescape(v);
            r = rest.trim_start();
        }
        if !name.is_empty() {
            out.push((name, val));
        } else if n == 0 {
            break;
        }
    }
    out
}

pub fn split_styles(body: &str) -> (Vec<String>, String) {
    let has_tag = body.as_bytes().windows(2).any(|w| w[0] == b'<' && (w[1].is_ascii_alphabetic() || w[1] == b'/'));
    if !has_tag {
        return (vec![body.to_string()], String::new());
    }
    let low = body.to_ascii_lowercase();
    let (mut css, mut html, mut i) = (vec![], String::new(), 0);
    while let Some(a) = low[i..].find("<style").map(|a| a + i) {
        html.push_str(&body[i..a]);
        let Some(s) = low[a..].find('>').map(|s| s + a + 1) else { break };
        let e = low[s..].find("</style").map(|e| e + s).unwrap_or(body.len());
        css.push(body[s..e].to_string());
        i = low[e..].find('>').map(|x| x + e + 1).unwrap_or(body.len());
    }
    html.push_str(&body[i.min(body.len())..]);
    (css, html)
}

/// template code → widget with fields. None if there's nothing useful left
pub fn adapt(body: &str) -> Option<Value> {
    let body = body.replace(['⟦', '⟧'], "").replace('\r', "");
    let (css, html) = split_styles(&body);
    let mut fl = Fields::default();
    let mut fonts = vec![];
    let mut css: String = css.iter().map(|c| css_template(c, &mut fl, &mut fonts)).collect();
    let mut html = html_template(&html, &mut fl);
    if css.len() < 12 && html.len() < 12 {
        return None;
    }
    // only the main colors go to the editor, the rest stays how the author made it
    let mut order: Vec<usize> = (0..fl.colors.len()).collect();
    order.sort_by_key(|i| std::cmp::Reverse(fl.colors[*i].1));
    let top: HashSet<usize> = order.into_iter().take(14).collect();
    let mut cf: Vec<Value> = vec![];
    for (i, (hex, _, lab)) in fl.colors.clone().into_iter().enumerate() {
        let tag = format!("⟦c{}:", i + 1);
        if top.contains(&i) {
            let same = cf.iter().filter(|f| f["base"] == json!(lab)).count();
            let shown = if same > 0 { format!("{lab} {}", same + 1) } else { lab.clone() };
            cf.push(json!({"key": format!("c{}", i + 1), "type": "color", "label": shown, "base": lab, "value": hex}));
            continue;
        }
        for s in [&mut css, &mut html] {
            while let Some(a) = s.find(&tag) {
                let e = s[a..].find('⟧').map(|e| e + a).unwrap_or(s.len() - 3);
                let al = s[a + tag.len()..e].parse().unwrap_or(100);
                s.replace_range(a..e + '⟧'.len_utf8(), &art::rgba(&hex, al));
            }
        }
    }
    let mut fields = cf;
    fields.append(&mut fl.list);
    for f in &mut fields {
        if let Some(o) = f.as_object_mut() {
            o.remove("base");
        }
    }
    let low = css.to_lowercase();
    let hits = [
        "body{",
        "main",
        ".profile",
        ".heading",
        "nav",
        ".links",
        ".friends",
        ".blurbs",
        ".contact",
        ".table",
        "header",
        "footer",
        "--lighter-blue",
    ]
    .iter()
    .filter(|k| low.contains(**k))
    .count();
    Some(
        json!({"type": if hits >= 5 { "theme" } else { "widget" }, "css": css, "html": html, "fonts": fonts, "fields": fields}),
    )
}

/// puts field values back in. every value gets checked by its type
pub fn fill(data: &Value, values: &Value, part: &str) -> String {
    let t = data[part].as_str().unwrap_or("");
    let fields = data["fields"].as_array().cloned().unwrap_or_default();
    let mut o = String::with_capacity(t.len());
    let mut rest = t;
    while let Some(i) = rest.find('⟦') {
        o.push_str(&rest[..i]);
        rest = &rest[i + '⟦'.len_utf8()..];
        let Some(e) = rest.find('⟧') else { break };
        let (key, alpha) =
            rest[..e].split_once(':').map(|(k, a)| (k, a.parse().unwrap_or(100))).unwrap_or((&rest[..e], 100));
        rest = &rest[e + '⟧'.len_utf8()..];
        let Some(f) = fields.iter().find(|f| f["key"] == key) else { continue };
        let def = f["value"].as_str().unwrap_or("");
        let v = values[key].as_str().unwrap_or(def);
        match f["type"].as_str().unwrap_or("") {
            "color" => o.push_str(&art::rgba(if art::rgb(v).is_some() { v } else { def }, alpha)),
            "image" => o.push_str(
                &img_url(v)
                    .or_else(|| img_url(def))
                    .map(|u| if part == "html" { art::esc(&u) } else { u })
                    .unwrap_or_default(),
            ),
            "link" => o.push_str(&art::esc(&link_url(v).unwrap_or_default())),
            "music" => {
                if let Some(e) = fetch::embed(v).or_else(|| fetch::embed(def)) {
                    let mut q = vec![];
                    if let Some(id) = &e.yt {
                        if f["auto"] == json!(true) {
                            q.push("autoplay=1".to_string());
                        }
                        if f["loop"] == json!(true) {
                            q.push(format!("loop=1&amp;playlist={id}"));
                        }
                    }
                    o.push_str(&format!(
                        "{}{}{}",
                        art::esc(&e.src),
                        if q.is_empty() { "" } else { "?" },
                        q.join("&amp;")
                    ));
                }
            }
            _ => o.push_str(&art::esc(v)),
        }
    }
    o + rest
}

// nameless palettes

/// theme colors and font in our format. no texts, pictures, links or names
pub fn palette(body: &str) -> Option<Value> {
    colors(body, true)
}

/// same for one profile you want to look like: takes the background and font too, and fills the gaps on its own
pub fn look(body: &str) -> Option<Value> {
    colors(body, false)
}

fn colors(body: &str, strict: bool) -> Option<Value> {
    let (css, _) = split_styles(body);
    let mut vars: BTreeMap<String, String> = BTreeMap::new();
    let mut d: Vec<(String, String, String)> = vec![];
    let mut sel: Vec<String> = vec![];
    css.iter().for_each(|c| {
        walk(c, &mut |ev| match ev {
            Ev::Open(p) => sel.push(p.to_lowercase()),
            Ev::Close => {
                sel.pop();
            }
            Ev::Decl(p, v) => {
                let s = sel.last().cloned().unwrap_or_default();
                if p.starts_with("--") {
                    vars.insert(p.into(), v.into());
                } else if sel.len() == 1 {
                    d.push((s, p.to_lowercase(), v.into()));
                }
            }
            _ => {}
        })
    });
    let col = |v: &str| -> Option<String> {
        let mut v = v.to_string();
        for _ in 0..3 {
            let Some(i) = v.find("var(") else { break };
            let name: String = v[i + 4..].chars().take_while(|c| *c != ')' && *c != ',').collect();
            v = vars.get(name.trim()).cloned()?;
        }
        tokens(&v, true).into_iter().find_map(|t| match t {
            Tok::Color(h, a) if a >= 25 => Some(h),
            _ => None,
        })
    };
    let find = |sels: &[&str], props: &[&str]| -> Option<String> {
        d.iter()
            .rev()
            .filter(|(s, p, _)| props.contains(&p.as_str()) && s.split(',').any(|x| sels.contains(&x.trim())))
            .find_map(|(_, _, v)| col(v))
    };
    let var = |n: &str| vars.get(n).and_then(|v| col(v));
    let bg = ["background", "background-color", "background-image"];
    let page = ["body", "html", ":root"];
    let image = d
        .iter()
        .rev()
        .filter(|(s, p, v)| {
            !strict && bg.contains(&p.as_str()) && v.contains("url(") && s.split(',').any(|x| page.contains(&x.trim()))
        })
        .find_map(|(_, _, v)| {
            crate::theme::img_url(v.split("url(").nth(1)?.split(')').next()?.trim().trim_matches(['"', '\'']))
        });
    let light = |h: &str| art::contrast(art::rgb(h).unwrap_or_default(), (0, 0, 0)) > 6.0;
    let bg1 = find(&page, &bg).or_else(|| image.is_some().then(|| "#000000".to_string()));
    let text = find(&["body", "main", ".container", "p", "*"], &["color"]);
    let accent = find(
        &[
            ".heading",
            ".profile .heading",
            ".profile .contact .heading",
            ".profile .table-section .heading",
            ".section-header",
        ],
        &bg,
    )
    .or_else(|| var("--lighter-blue"))
    .or_else(|| find(&["nav .links", ".links"], &bg));
    let (bg1, text, accent) = if strict {
        (bg1?, text?, accent?)
    } else {
        if bg1.is_none() && accent.is_none() {
            return None;
        }
        let bg1 = bg1.unwrap_or_else(|| "#e5e5e5".into());
        let text = text.unwrap_or_else(|| if light(&bg1) { "#111111" } else { "#eeeeee" }.into());
        let accent = accent
            .or_else(|| find(&["a", "a:link", "main a", "p a", "h1", "h4"], &["color"]))
            .unwrap_or_else(|| text.clone());
        (bg1, text, accent)
    };
    let panel = find(&["main", ".container", ".profile", "main.st-profile-page"], &bg).unwrap_or_else(|| bg1.clone());
    let link = find(&["a", "a:link", "main a", "p a"], &["color"]).unwrap_or_else(|| accent.clone());
    let c = |a: &str, b: &str| art::contrast(art::rgb(a).unwrap_or_default(), art::rgb(b).unwrap_or_default());
    // if you can't read it, it doesn't go in the catalog
    let pale = c(&text, &panel) < 4.0;
    if strict && (pale || c(&accent, &panel) < 1.15) {
        return None;
    }
    let text = if pale {
        if light(&panel) {
            "#111111".into()
        } else {
            "#eeeeee".into()
        }
    } else {
        text
    };
    let link = if c(&link, &panel) < 3.0 { text.clone() } else { link };
    // the accent shouldn't melt into the panel, headings and buttons are drawn with it
    let accent = if c(&accent, &panel) < 1.3 { link.clone() } else { accent };
    let head = if c("#ffffff", &accent) >= c("#000000", &accent) { "#ffffff" } else { "#101010" };
    let accent2 = find(&["nav", "nav .top", "header", ".site-header"], &bg)
        .or_else(|| var("--logo-blue"))
        .unwrap_or_else(|| accent.clone());
    let radius = d
        .iter()
        .filter(|x| x.1 == "border-radius")
        .filter_map(|x| x.2.trim_end_matches("!important").trim().strip_suffix("px")?.parse::<i64>().ok())
        .filter(|r| *r <= 30)
        .max()
        .unwrap_or(0);
    let mut o = json!({"bg_mode": "color", "bg1": bg1, "panel": panel, "card": panel, "text": text, "link": link, "hover": accent, "accent": accent, "accent2": accent2, "border": accent, "head_text": head, "radius": radius});
    if strict {
        return Some(o);
    }
    if let Some(u) = image {
        let all: String = d
            .iter()
            .filter(|(s, p, _)| p.starts_with("background") && s.split(',').any(|x| page.contains(&x.trim())))
            .map(|x| x.2.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        o["bg_mode"] = json!("image");
        o["bg_image"] = json!(u);
        o["bg_fit"] = json!(if all.contains("cover") {
            "cover"
        } else if all.contains("contain") {
            "contain"
        } else {
            "tile"
        });
    }
    let font = d
        .iter()
        .rev()
        .filter(|(s, p, _)| {
            p == "font-family" && s.split(',').any(|x| ["body", "html", "*", "main", "p"].contains(&x.trim()))
        })
        .find_map(|(_, _, v)| {
            Some(v.split(',').next()?.replace("!important", "").trim().trim_matches(['"', '\'']).to_string())
        });
    if let Some(f) = font.filter(|f| fetch::SYSTEM_FONTS.iter().any(|s| s.0 == f) || fetch::font(f).is_ok()) {
        o["font_body"] = json!(f);
        o["font_head"] = json!(f);
    }
    Some(o)
}

// the crawl

fn today() -> String {
    let z =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86_400).unwrap_or(0)
            as i64
            + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{m:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), doy - (153 * mp + 2) / 5 + 1)
}

fn save(p: &Path, v: &Value) -> Result<(), String> {
    let s = serde_json::to_string_pretty(v).map_err(|e| e.to_string())? + "\n";
    std::fs::write(p, s).map_err(|e| format!("can't write {}: {e}", p.display()))
}

pub fn run(out: &Path, people: usize) -> Result<(), String> {
    std::fs::create_dir_all(out.join("items")).map_err(|e| e.to_string())?;
    // skip.txt: one author nick or layout number per line, those stay out of the catalog
    let skip: HashSet<String> = std::fs::read_to_string(out.join("skip.txt"))
        .unwrap_or_default()
        .lines()
        .map(|l| l.trim().to_lowercase())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    let mut list: Vec<Value> = vec![];
    for page in 1..=60 {
        let v = fetch::get_json(&format!("{SITE}/api/v1/entries?kind=layout&compact=true&page={page}&view=recent"))?;
        let a = v.as_array().cloned().unwrap_or_default();
        let last = a.len() < 20;
        list.extend(a);
        if last {
            break;
        }
        std::thread::sleep(PAUSE);
    }
    println!("templates on the site: {}", list.len());
    let mut items: Vec<Value> = vec![];
    let mut done = HashSet::new();
    for e in &list {
        let s = |k: &str| e[k].as_str().unwrap_or("").to_string();
        let (id, user) = (s("id"), s("username"));
        let uuid = id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
        if !uuid
            || !done.insert(id.clone())
            || skip.contains(&id)
            || skip.contains(&user.to_lowercase())
            || e["visibility"] != "public"
        {
            continue;
        }
        std::thread::sleep(PAUSE);
        let full = match fetch::get_json(&format!("{SITE}/api/v1/entries/{id}?kind=layout")) {
            Ok(f) => f,
            Err(er) => {
                println!("  skipped {:?}: {er}", s("title"));
                continue;
            }
        };
        let body = format!("{}\n{}", full["body"].as_str().unwrap_or(""), full["theme_css"].as_str().unwrap_or(""));
        let Some(mut data) = adapt(&body) else {
            println!("  skipped {:?}: empty code", s("title"));
            continue;
        };
        let m = &full["media"][0];
        let pic =
            m.as_str().or_else(|| m["id"].as_str()).map(|m| format!("{SITE}/api/v1/media/{m}")).unwrap_or_default();
        let meta = json!({
            "id": id, "type": data["type"], "title": art::cut(&s("title"), 90), "author": user,
            "source": format!("{SITE}/layouts/{id}"), "tags": e["tags"], "likes": e["likes"], "date": s("created_at").get(..10).unwrap_or(""),
            "preview": pic, "fields": data["fields"].as_array().map(|f| f.len()).unwrap_or(0),
            "music": data["fields"].as_array().is_some_and(|f| f.iter().any(|x| x["type"] == "music")),
            "animated": data["css"].as_str().is_some_and(|c| c.contains("@keyframes")),
        });
        if let Some(o) = data.as_object_mut() {
            for k in ["id", "title", "author", "source"] {
                o.insert(k.into(), meta[k].clone());
            }
        }
        save(&out.join("items").join(format!("{id}.json")), &data)?;
        items.push(meta);
    }
    // the site gave us suspiciously little, better leave the old catalog alone
    let before = std::fs::read_to_string(out.join("index.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v["items"].as_array().map(|a| a.len()))
        .unwrap_or(0);
    if items.is_empty() || items.len() * 2 < before {
        return Err(format!("got {} templates, had {before}", items.len()));
    }
    // drop whatever the author deleted on the site
    let live: HashSet<String> = items.iter().filter_map(|i| i["id"].as_str().map(|s| format!("{s}.json"))).collect();
    for f in std::fs::read_dir(out.join("items")).into_iter().flatten().flatten() {
        let n = f.file_name().to_string_lossy().into_owned();
        if n.ends_with(".json") && !live.contains(&n) {
            let _ = std::fs::remove_file(f.path());
        }
    }
    let mut pals: Vec<Value> = vec![];
    if people > 0 {
        pals = palettes(people)?;
    }
    let mut idx = Map::new();
    idx.insert("format".into(), json!(1));
    idx.insert("updated".into(), json!(today()));
    idx.insert("palettes".into(), json!(pals));
    let (n, p) = (items.len(), pals.len());
    idx.insert("items".into(), json!(items));
    save(&out.join("index.json"), &Value::Object(idx))?;
    println!("done: {n} themes and widgets, {p} palettes");
    Ok(())
}

fn palettes(max: usize) -> Result<Vec<Value>, String> {
    let mut out: Vec<Value> = vec![];
    let mut seen = 0;
    for page in 1..=(max / 20 + 1) {
        let v = fetch::get_json(&format!("{SITE}/api/v1/people?limit=20&page={page}"))?;
        let a = v.as_array().cloned().unwrap_or_default();
        if a.is_empty() {
            break;
        }
        for p in &a {
            if seen >= max {
                return Ok(out);
            }
            seen += 1;
            let Some(id) = p["id"].as_str() else { continue };
            if p["private"] == json!(true) {
                continue;
            }
            std::thread::sleep(PAUSE);
            let Ok(full) = fetch::get_json(&format!("{SITE}/api/v1/people/{id}")) else { continue };
            if full["private"] == json!(true) {
                continue;
            }
            let body =
                format!("{}\n{}", full["html_css_code"].as_str().unwrap_or(""), full["about"].as_str().unwrap_or(""));
            let Some(pal) = palette(&body) else { continue };
            // no need for palettes that look the same
            let near = |o: &Value| {
                ["bg1", "accent", "text"].iter().all(|k| {
                    let (a, b) = (
                        art::rgb(o[*k].as_str().unwrap_or("")).unwrap_or_default(),
                        art::rgb(pal[*k].as_str().unwrap_or("")).unwrap_or_default(),
                    );
                    (a.0 as i32 - b.0 as i32).abs() + (a.1 as i32 - b.1 as i32).abs() + (a.2 as i32 - b.2 as i32).abs()
                        < 60
                })
            };
            if !out.iter().any(near) {
                out.push(pal);
            }
        }
    }
    Ok(out)
}

// how the app reads the catalog

/// where the catalog comes from: a folder next to the app or a url
pub fn read(src: &str, file: &str) -> Result<Value, String> {
    if let Some((a, b)) = src.split_once('|') {
        return read(a, file).or_else(|_| read(b, file));
    }
    if src.starts_with("https://") {
        return fetch::cached(&format!("cat:{src}/{file}"), 1800, || {
            fetch::get_json(&format!("{}/{file}", src.trim_end_matches('/')))
        });
    }
    let s = std::fs::read_to_string(Path::new(src).join(file))
        .map_err(|_| tr!("каталог ещё не подъехал", "the catalog isn't here yet").to_string())?;
    serde_json::from_str(&s).map_err(|_| tr!("каталог битый", "the catalog is broken").into())
}
