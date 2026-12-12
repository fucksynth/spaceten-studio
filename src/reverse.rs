//! the way back: takes profile code made by this app and gets the settings and widgets out of it.
//! we guess by building: whichever option gives the same rules wins. what we don't recognize stays as code.

use crate::theme::{self, Notes, V};
use crate::{art, collect, decor, fetch, widgets};
use serde_json::{json, Map, Value};
use std::collections::HashSet;

/// rules in one shape, since the site and the catalog write the same thing a bit differently
fn rules(code: &str) -> Vec<String> {
    let Some(d) = collect::adapt(code) else { return vec![] };
    let css = collect::fill(&d, &Value::Null, "css");
    let (mut out, mut cur, mut depth, mut quote) = (vec![], String::new(), 0, None);
    for c in css.chars() {
        cur.push(c);
        match (quote, c) {
            (Some(q), c) if q == c => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '{') => depth += 1,
            (None, '}') => {
                depth -= 1;
                if depth <= 0 {
                    depth = 0;
                    out.push(
                        std::mem::take(&mut cur)
                            .split_whitespace()
                            .collect::<Vec<_>>()
                            .join(" ")
                            .replace(";}", "}")
                            .replace("} }", "}}"),
                    );
                }
            }
            _ => {}
        }
    }
    out
}

fn between<'a>(s: &'a str, a: &str, b: &str) -> Option<&'a str> {
    let s = &s[s.find(a)? + a.len()..];
    Some(&s[..s.find(b)?])
}

fn plain(s: &str) -> String {
    s.replace("<br>", "\n")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// first color in the string and its opacity in percent
fn color(s: &str) -> Option<(String, i64)> {
    let s = s.replace("%23", "#").replace("%28", "(").replace("%29", ")").replace("%2C", ",");
    let hash = s.match_indices('#').map(|x| x.0).find(|i| s.get(*i..*i + 7).is_some_and(|h| art::rgb(h).is_some()));
    let func = s.find("rgba(");
    if func.is_some_and(|f| hash.is_none_or(|h| f < h)) {
        let p: Vec<&str> = between(&s, "rgba(", ")")?.split(',').map(str::trim).collect();
        let n = |i: usize| p.get(i)?.parse::<u8>().ok();
        return Some((art::hex((n(0)?, n(1)?, n(2)?)), (p.get(3)?.parse::<f32>().ok()? * 100.0).round() as i64));
    }
    hash.map(|h| (s[h..h + 7].to_lowercase(), 100))
}

fn number(s: &str) -> Option<i64> {
    let d: String = s.trim().chars().take_while(|c| c.is_ascii_digit() || *c == '-').collect();
    d.parse().ok()
}

const CHOICES: &[(&str, &[&str])] = &[
    ("header_mode", &["theme", "site"]),
    ("nav_style", &["bar", "pills", "center"]),
    ("columns", &["classic", "swap", "single"]),
    ("card_style", &["flat", "glass", "neon", "bevel", "dashed", "paper", "window", "none"]),
    (
        "head_style",
        &["solid", "gradient", "glass", "outline", "underline", "win", "terminal", "center", "xp", "pixel", "file"],
    ),
    ("name_fx", &["none", "accent", "gradient", "rainbow", "neon", "glitch", "retro"]),
    ("avatar_shape", &["square", "round", "circle", "blob", "hex", "star", "heart"]),
    ("avatar_frame", &["none", "solid", "gradient", "neon", "polaroid"]),
    ("avatar_anim", &["none", "spin", "float", "pulse", "glitch", "hue"]),
    ("icons", &["none", "tint", "mono", "dark", "light"]),
    ("hover_fx", &["none", "lift", "glow", "tilt"]),
    ("pattern", &["none", "dots", "grid", "stripes", "checks", "stars", "hearts", "crosses", "web"]),
    ("icon_set", &["none", "hearts", "skulls", "bows", "stars", "crosses", "bats", "paws", "flowers", "pixel", "url"]),
    ("img_fx", &["none", "gray", "sepia", "tint", "ink", "dim"]),
    ("ava_over", &["none", "lace", "hearts", "stars", "flowers", "thorns", "ears", "url"]),
    ("friend_style", &["none", "wanted", "polaroid", "pins"]),
    ("long_box", &["none", "comments", "blurbs", "all"]),
    ("noise", &["none", "grain", "vhs", "static"]),
    ("intro", &["none", "curtain", "blinds", "fade", "tv", "circle"]),
    ("cursor", &["none", "arrow", "pixel", "heart", "star", "sword", "cross", "url"]),
];
const FLAGS: &[&str] = &[
    "hide_url",
    "hide_blog",
    "hide_bulletins",
    "head_upper",
    "friends_same",
    "scanlines",
    "vignette",
    "img_hover",
    "sel_fx",
    "scroll_fx",
    "taskbar",
];

fn code(t: &Map<String, Value>) -> Vec<String> {
    rules(theme::build(&Value::Object(t.clone()))["code"].as_str().unwrap_or(""))
}

fn score(t: &Map<String, Value>, target: &HashSet<String>) -> i64 {
    code(t).iter().map(|r| if target.contains(r) { 1 } else { -1 }).sum()
}

/// the settings this code was built from. None if it wasn't made here
pub fn read(body: &str, about: &str, meet: &str) -> Option<Value> {
    let list = rules(body);
    let root = list.iter().rfind(|r| r.starts_with("html{--at:"))?;
    let target: HashSet<String> = list.iter().cloned().collect();
    let var = |k: &str| {
        between(root, &format!("--{k}:"), ";").or_else(|| between(root, &format!("--{k}:"), "}")).unwrap_or("")
    };
    let rule = |start: &str| list.iter().rfind(|r| r.starts_with(start)).map(String::as_str).unwrap_or("");
    let mut t = Map::new();
    macro_rules! set {
        ($k:expr, $v:expr) => {
            t.insert($k.into(), json!($v))
        };
    }
    for (k, v) in [
        ("text", "tx"),
        ("link", "ln"),
        ("hover", "lh"),
        ("accent", "ac"),
        ("accent2", "a2"),
        ("head_text", "ht"),
        ("border", "bc"),
    ] {
        set!(k, color(var(v))?.0);
    }
    for (k, v) in [("panel", "pn"), ("card", "cd")] {
        let (c, a) = color(var(v))?;
        set!(k, c);
        set!(format!("{k}_a"), a);
    }
    for (k, v) in [
        ("radius", "rd"),
        ("blur", "bl"),
        ("width", "w"),
        ("head_size", "hs"),
        ("head_space", "hl"),
        ("name_size", "ns"),
        ("avatar_size", "av"),
    ] {
        set!(k, number(var(v))?);
    }
    set!("font_size", (number(var("fs"))? * 5 + 3) / 4);
    set!("glow", between(var("gl"), "0 0 ", "px").and_then(number).unwrap_or(0));
    set!("border_w", number(var("bd")).unwrap_or(0));
    set!("border_style", var("bd").split(' ').nth(1).unwrap_or("solid"));
    for (k, v) in [("font_body", "fb"), ("font_head", "fh")] {
        let f = var(v);
        let name = fetch::SYSTEM_FONTS
            .iter()
            .find(|x| x.1.replace(['"', '\'', ' '], "") == f.replace(['"', '\'', ' '], ""))
            .map(|x| x.0)
            .or_else(|| between(f, "\"", "\""))
            .or_else(|| between(f, "'", "'"));
        set!(k, name.unwrap_or("Verdana"));
    }

    // background
    let bg = rule("body{background-color:");
    set!("bg1", color(bg)?.0);
    set!("bg_mode", "color");
    let image = between(bg, "background-image:", ";background-size").unwrap_or("");
    if let Some(g) = image.rfind("linear-gradient(").map(|i| &image[i + 16..]).filter(|g| {
        g.split("deg").next().and_then(|n| n.parse::<i64>().ok()).is_some()
            && g.matches("rgb").count() + g.matches('#').count() == 3
    }) {
        set!("bg_mode", "gradient");
        set!("bg_angle", number(g)?);
        let mut rest = g;
        for k in ["bg1", "bg2", "bg3"] {
            let at = rest.find(['#', 'r'])?;
            set!(k, color(&rest[at..])?.0);
            rest = &rest[at + 4..];
        }
        set!("bg_move", bg.contains("300% 300%"));
    } else if let Some(u) = image.rfind("url(\"https:").and_then(|i| between(&image[i..], "url(\"", "\"")) {
        set!("bg_mode", "image");
        set!("bg_image", u);
        let size = between(bg, "background-size:", ";").unwrap_or("").rsplit(',').next().unwrap_or("");
        set!(
            "bg_fit",
            if size == "auto" {
                "tile"
            } else if size == "contain" {
                "contain"
            } else {
                "cover"
            }
        );
        set!(
            "bg_dim",
            image.find("linear-gradient(rgba(0,0,0,").and_then(|i| color(&image[i..])).map(|c| c.1).unwrap_or(0)
        );
    }
    if let Some((c, a)) = color(image) {
        set!("pattern_color", c);
        set!("pattern_a", a);
        let size = between(bg, "background-size:", "px").and_then(number).or_else(|| {
            between(image, "repeating-linear-gradient(", ")")
                .and_then(|_| number(image[..image.find("px)")?].rsplit(' ').next()?))
        });
        set!("pattern_size", size.unwrap_or(40));
    }

    // pictures and colors inside the rules
    if let Some(u) =
        list.iter().filter(|r| r.starts_with(".site-header{background:")).find_map(|r| between(r, "url(\"", "\""))
    {
        set!("header_image", u);
    }
    let banner = rule(".st-profile-page>.profile::before");
    if let Some(u) = between(banner, "url(\"", "\"") {
        set!("banner_image", u);
        set!("banner_h", between(banner, "height:", "px").and_then(number).unwrap_or(150));
    }
    let cur = rule("body,body *{cursor:");
    if let Some(u) = between(cur, "url(\"", "\"").filter(|u| u.starts_with("https:")) {
        set!("cursor_url", u);
    } else if let Some(c) = cur.find("fill=").and_then(|i| color(&cur[i..])) {
        set!("cursor_color", c.0);
    }

    // decorations: first what you can see right in the rules, the kind gets guessed below
    let has = |a: &str| list.iter().map(String::as_str).find(|r| r.contains(a)).unwrap_or("");
    for (key, block, _) in decor::LABELS {
        if let Some(s) = between(rule(&format!("{block}::before{{content:")), "content:\"", "\";") {
            set!(*key, s.strip_prefix("> ").unwrap_or(s));
        }
    }
    let icons: Vec<Value> = list
        .iter()
        .filter(|r| r.starts_with(".contact .icon") && r.contains("{content:"))
        .filter_map(|r| between(r, "url(\"", "\""))
        .filter(|u| !u.starts_with("data:"))
        .map(|u| json!({"url": u}))
        .collect();
    if !icons.is_empty() {
        // the same pictures repeat in a circle
        let n = (1..=icons.len()).find(|n| (0..icons.len()).all(|i| icons[i] == icons[i % n])).unwrap_or(icons.len());
        set!("icon_urls", &icons[..n]);
    } else if let Some(c) = list
        .iter()
        .find(|r| r.starts_with(".contact .icon") && r.contains("{content:"))
        .and_then(|r| color(&r[r.find("fill=")?..]))
    {
        set!("icon_color", c.0);
    }
    if let Some(u) = between(rule(".logo-img{content:"), "url(\"", "\"") {
        set!("logo_image", u);
    }
    if let Some(u) = between(has("background-image:linear-gradient(var(--cd)"), "url(\"", "\"") {
        set!("card_image", u);
    }
    if let Some(s) = between(rule(".site-navigation>.links li:not(:last-child)::after{content:\""), "content:\"", "\"")
    {
        set!("nav_sep", s);
    }
    let frame = has("::after{content:\"\";position:absolute;inset:-");
    if !frame.is_empty() {
        set!(
            "ava_over_size",
            between(frame, "inset:-", "%")
                .and_then(|x| x.parse::<f32>().ok())
                .map_or(125, |x| (x * 2.0).round() as i64 + 100)
        );
        if let Some(u) = between(frame, "url(\"", "\"").filter(|u| !u.starts_with("data:")) {
            set!("ava_over_url", u);
        }
    }
    if let Some(a) = between(rule(".container::after{"), "opacity:", ";").and_then(|x| x.parse::<f32>().ok()) {
        set!("noise_a", (a * 100.0).round() as i64);
    }
    if let Some(h) = between(has("{max-height:"), "{max-height:", "px").and_then(number) {
        set!("long_h", h);
    }
    let veil = rule(".ntr i{");
    if !veil.is_empty() {
        let back = between(veil, "background:", "}").unwrap_or("");
        if let Some(u) = between(back, "url(\"", "\"") {
            set!("intro_image", u);
        }
        if let Some(c) = back.rfind('#').and_then(|i| color(&back[back[..i + 1].find('#').unwrap_or(i)..])) {
            set!("intro_color", c.0);
        }
        set!("intro_secs", between(rule(".ntr{"), "s-ntr ", ".2s").and_then(number).unwrap_or(2));
        set!(
            "intro_text",
            between(body, "<div class=\"ntr\">", "</div>")
                .and_then(|x| between(x, "<b>", "</b>"))
                .map(plain)
                .unwrap_or_default()
        );
    }

    for (k, all) in CHOICES {
        let best = all.iter().rev().max_by_key(|v| {
            let mut x = t.clone();
            x.insert(k.to_string(), json!(v));
            score(&x, &target)
        });
        set!(*k, best?);
    }
    for k in FLAGS {
        let mut x = t.clone();
        x.insert(k.to_string(), json!(true));
        set!(*k, score(&x, &target) > score(&t, &target));
    }
    effects(&mut t, body, rule("html::before{background-image:"));
    // only the names look like ours, so let it stay one solid theme
    let made = code(&t);
    if made.iter().filter(|r| target.contains(*r)).count() * 3 < made.len() * 2 {
        return None;
    }

    let mut w = vec![];
    let html = collect::split_styles(body).1;
    let (mut stickers, mut rest) = (vec![], vec![]);
    for n in nodes(&html) {
        match sticker(&n) {
            _ if n.starts_with("<div class=\"ntr\">") => {}
            Some(s) => stickers.push(s),
            None => rest.push(n),
        }
    }
    let mut base = String::new();
    for (slot, html) in [("about", about.to_string()), ("meet", meet.to_string()), ("code", rest.join("\n"))] {
        slot_widgets(slot, &html, &mut w, &mut base);
    }
    let raw = w.iter().any(|x| x["kind"] == "html" && x["text"].as_str().is_some_and(|s| s.contains("class=\"sw")));
    set!("stickers", stickers);
    set!("widgets", w);
    set!("live_base", base);

    // don't lose stuff people added themselves
    let made: HashSet<String> = code(&t).into_iter().collect();
    let own = |r: &str| {
        r.starts_with("html{--")
            || r.starts_with(".gh")
            || r.starts_with("@keyframes s-")
            || r.starts_with("html::")
            || (!raw && r.starts_with(".sw"))
    };
    let mut seen = HashSet::new();
    let extra: Vec<&str> =
        list.iter().map(String::as_str).filter(|r| !made.contains(*r) && !own(r) && seen.insert(*r)).collect();
    set!("custom_css", extra.join("\n"));
    Some(Value::Object(t))
}

fn effects(t: &mut Map<String, Value>, body: &str, before: &str) {
    t.insert("fx".into(), json!("none"));
    if before.is_empty() {
        return;
    }
    let col = color(before).map(|c| c.0).unwrap_or_else(|| "#ffffff".into());
    let glyph = between(before, "%3Ctext", "%3C/text")
        .and_then(|s| s.rsplit("%3E").next())
        .filter(|g| !g.is_empty() && g.chars().count() <= 4)
        .unwrap_or("★")
        .to_string();
    let secs = between(before, "animation:s-p0 ", "s").unwrap_or("").to_string();
    for kind in ["snow", "rain", "stars", "bubbles", "petals", "hearts", "fireflies", "pixels", "matrix", "glyph"] {
        for d in 1..=10 {
            if !art::particles(kind, &col, d, 5, &glyph).first().is_some_and(|l| body.contains(&l.image)) {
                continue;
            }
            let speed = (1..=10)
                .find(|s| {
                    art::particles(kind, &col, d, *s, &glyph).first().is_some_and(|l| format!("{:.1}", l.secs) == secs)
                })
                .unwrap_or(5);
            for (k, v) in [
                ("fx", json!(kind)),
                ("fx_color", json!(col)),
                ("fx_density", json!(d)),
                ("fx_speed", json!(speed)),
                ("fx_glyph", json!(glyph)),
                ("fx_front", json!(body.contains("z-index:5;pointer-events:none"))),
            ] {
                t.insert(k.into(), v);
            }
            return;
        }
    }
}

/// top level pieces: each tag with everything inside it
fn nodes(html: &str) -> Vec<String> {
    let (mut out, mut start, mut depth, mut i) = (vec![], 0, 0i32, 0);
    let push = |out: &mut Vec<String>, s: &str| {
        if !s.trim().is_empty() {
            out.push(s.trim().to_string());
        }
    };
    while let Some(a) = html[i..].find('<').map(|a| a + i) {
        let Some(e) = html[a..].find('>').map(|e| a + e + 1) else { break };
        let tag = &html[a + 1..e - 1];
        let name: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_lowercase();
        let void = ["img", "br", "hr", "wbr"].contains(&name.as_str());
        if tag.starts_with('/') {
            depth -= 1;
        } else {
            if depth <= 0 {
                push(&mut out, &html[start..a]);
                start = a;
                depth = 0;
            }
            depth += !void as i32;
        }
        if depth <= 0 {
            push(&mut out, &html[start..e]);
            start = e;
            depth = 0;
        }
        i = e;
    }
    push(&mut out, &html[start..]);
    out
}

fn sticker(n: &str) -> Option<Value> {
    if !n.starts_with("<img class=\"stk\"") {
        return None;
    }
    let st = format!("{};", between(n, "style=\"", "\"")?);
    let get = |k: &str| between(&st, k, ";").and_then(number);
    let anim = ["float", "spin", "sway"].into_iter().find(|a| st.contains(&format!("s-{a} "))).unwrap_or("none");
    let side = if st.contains("right:") { "right" } else { "left" };
    Some(
        json!({"url": plain(between(n, "src=\"", "\"")?), "side": side, "offset": get(&format!("{side}:"))?, "top": get("top:")?, "size": get("width:")?, "rot": get("rotate:").unwrap_or(0), "anim": anim}),
    )
}

fn slot_widgets(slot: &str, html: &str, out: &mut Vec<Value>, base: &mut String) {
    let list = nodes(html);
    let mut raw: Vec<String> = vec![];
    let mut i = 0;
    while i < list.len() {
        // shelves and frameless text keep their heading as a separate piece
        let pair = list[i]
            .starts_with("<div class=\"st\">")
            .then(|| list.get(i + 1).map(|n| format!("{}{n}", list[i])))
            .flatten();
        let (found, step) = match pair.and_then(|p| widget(&p, base)) {
            Some(w) => (Some(w), 2),
            None => (widget(&list[i], base), 1),
        };
        match found {
            Some(mut w) => {
                flush(slot, &mut raw, out);
                w["slot"] = json!(slot);
                out.push(w);
            }
            None => raw.push(list[i].clone()),
        }
        i += step;
    }
    flush(slot, &mut raw, out);
}

fn flush(slot: &str, raw: &mut Vec<String>, out: &mut Vec<Value>) {
    if !raw.is_empty() {
        out.push(json!({"kind": "html", "slot": slot, "text": raw.join("\n")}));
        raw.clear();
    }
}

fn widget(n: &str, base: &mut String) -> Option<Value> {
    let title = between(n, "<div class=\"st\">", "</div>").map(plain).unwrap_or_default();
    let id = |a: &str| between(n, a, "\"").map(|s| plain(s.split(['/', '?']).next().unwrap_or("")));
    let card = |kind: &str, q: String, data: Result<Value, String>| {
        Some(json!({"kind": kind, "q": q, "title": title, "data": data.ok()?, "live": false}))
    };

    if let Some((b, r)) =
        between(n, "src=\"", "\"").filter(|_| n.contains("width=\"460\"")).and_then(|s| s.split_once("/live/"))
    {
        let (kind, rest) = r.split_once('/')?;
        let q = rest.split(".svg").next()?.to_string();
        let data = match kind {
            "github" => fetch::github(&q),
            "telegram" => fetch::telegram(&q),
            "discord" => fetch::discord(&q),
            "steam" => fetch::steam(&q),
            _ => return None,
        };
        *base = b.to_string();
        let mut w = card(kind, q, data)?;
        w["live"] = json!(true);
        w["heat"] = json!(true);
        w["post"] = json!(true);
        w["count"] = json!(3);
        return Some(w);
    }
    if n.starts_with("<div class=\"sw mu ") {
        return music(n);
    }
    if n.starts_with("<div class=\"sw fm\">") {
        let q = between(n, "?user=", "&amp;")?.to_string();
        let count = between(n, "count=", "&amp;").and_then(number).unwrap_or(3);
        return Some(json!({"kind": "lastfm", "q": q, "title": title, "count": count, "data": {"user": q}}));
    }
    if n.starts_with("<div class=\"sw an ") {
        let q = plain(between(n, "<b><a href=\"", "\"")?);
        let mut w = card("anime", q.clone(), fetch::anime(&q))?;
        w["show"] = json!(between(n, "<div class=\"sw an ", "\"")?);
        w["count"] = json!(between(n, "<div class=\"al\">", "</div>").map_or(0, |l| l.matches("<img").count()));
        return Some(w);
    }
    if n.starts_with("<div class=\"sw pr\">") {
        let id = id("href=\"https://discord.com/users/")?;
        return Some(json!({"kind": "presence", "q": id, "title": title, "data": {"id": id}}));
    }
    if n.starts_with("<div class=\"sw mc\">") {
        let name = id("href=\"https://namemc.com/profile/")?;
        let uuid = id("src=\"https://mc-heads.net/body/")?;
        return Some(json!({"kind": "minecraft", "q": name, "title": title, "data": {"name": name, "uuid": uuid}}));
    }
    if n.starts_with("<div class=\"sw lb\">") {
        let q = between(n, "href=\"https://letterboxd.com/", "/")?.to_string();
        let mut w = card("films", q.clone(), fetch::films(&q))?;
        w["count"] = json!(n.matches("<img").count());
        return Some(w);
    }
    if n.starts_with("<div class=\"sw dt\">") {
        let z = between(n, "img.shields.io/date/", "?").and_then(number)? / 86_400 + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
        let y = yoe + era * 400 + (m <= 2) as i64;
        return Some(json!({"kind": "date", "title": title, "date": format!("{y:04}-{m:02}-{d:02}")}));
    }
    if n.starts_with("<div class=\"sw\">") && n.contains("<div class=\"rw\">") {
        if n.contains("· GitHub</div>") {
            let q = id("href=\"https://github.com/")?;
            let mut w = card("github", q.clone(), fetch::github(&q))?;
            w["heat"] = json!(n.contains("<div class=\"gh"));
            w["count"] = json!(n.matches("<div class=\"rp\">").count());
            return Some(w);
        }
        if let Some(q) = id("class=\"bt\" href=\"https://t.me/") {
            let mut w = card("telegram", q.clone(), fetch::telegram(&q))?;
            w["post"] = json!(n.contains("<div class=\"ps\">"));
            return Some(w);
        }
        if let Some(q) = id("class=\"bt\" href=\"https://discord.gg/") {
            return card("discord", q.clone(), fetch::discord(&q));
        }
        if let Some(q) = id("class=\"bt\" href=\"https://bsky.app/profile/") {
            let mut w = card("bluesky", q.clone(), fetch::bluesky(&q))?;
            w["post"] = json!(n.contains("<div class=\"ps\">"));
            return Some(w);
        }
        if n.contains(" · шахматы</div>") || n.contains(" · chess</div>") {
            let q = plain(between(n, "<b><a href=\"", "\"")?);
            return card("chess", q.clone(), fetch::chess(&q));
        }
        if n.contains("<div class=\"sm\">Steam · ") {
            let q = plain(between(n, "href=\"", "\"")?);
            return card("steam", q.clone(), fetch::steam(&q));
        }
    }

    let each = |a: &str, b: &str| -> Vec<String> {
        n.split(a).skip(1).filter_map(|s| s.split(b).next()).map(String::from).collect()
    };
    let w = if n.contains("<div class=\"lk\">") {
        let items: Vec<Value> = each("<a href=\"", "</a>")
            .iter()
            .filter_map(|s| {
                let (url, r) = s.split_once("\">")?;
                let icon = between(r, "cdn.simpleicons.org/", "/").unwrap_or("");
                Some(json!({"url": plain(url), "icon": icon, "label": plain(r.rsplit('>').next()?)}))
            })
            .collect();
        json!({"kind": "links", "title": title, "items": items})
    } else if n.contains("<div class=\"sw shelf\">") {
        let items: Vec<Value> = each("<a href=\"", "</a>")
            .iter()
            .filter_map(|s| {
                let (href, url) = (plain(s.split('"').next()?), plain(between(s, "src=\"", "\"")?));
                let mut x = json!({"url": url, "label": plain(between(s, "<span>", "</span>")?)});
                if href != url {
                    x["href"] = json!(href);
                }
                Some(x)
            })
            .collect();
        json!({"kind": "shelf", "title": title, "items": items})
    } else if n.contains("<div class=\"gl\">") {
        json!({"kind": "gallery", "title": title, "items": each("src=\"", "\"").iter().map(|u| json!({"url": plain(u)})).collect::<Vec<_>>()})
    } else if n.contains("<div class=\"br\">") {
        let items: Vec<Value> = each("<div class=\"br\">", "</i>").iter().filter_map(|s| Some(json!({"label": plain(between(s, "<span>", "</span>")?), "value": number(between(s, "<b>", "%")?)?}))).collect();
        json!({"kind": "bars", "title": title, "items": items})
    } else if n.starts_with("<div class=\"sw bk") {
        let items: Vec<Value> = n.split_inclusive('>').collect::<Vec<_>>().windows(2).filter_map(|p| {
            if p[0].ends_with("<span>") {
                return Some(json!({"label": plain(p[1].split('<').next()?), "url": ""}));
            }
            let i = p[0].find("<img alt=\"")?;
            Some(json!({"label": plain(between(&p[0][i..], "alt=\"", "\"")?), "url": plain(between(&p[0][i..], "src=\"", "\"")?)}))
        }).collect();
        // the last picture stands before a closing tag and ends up in the pairs too
        json!({"kind": "blink", "title": title, "look": if n.starts_with("<div class=\"sw bk mark") { "mark" } else { "blink" }, "items": items})
    } else if n.starts_with("<div class=\"sw tg\">") {
        json!({"kind": "tags", "title": title, "text": each("<span>", "</span>").iter().map(|s| plain(s)).collect::<Vec<_>>().join(", ")})
    } else if n.starts_with("<div class=\"sw qt\">") {
        json!({"kind": "quote", "text": plain(between(n, "<div class=\"sw qt\">", "<div class=\"sm\">")?), "title": plain(between(n, "<div class=\"sm\">", "</div>")?)})
    } else if n.starts_with("<div class=\"sw mq\">") {
        json!({"kind": "marquee", "speed": number(between(n, "scrollamount=\"", "\"")?)?, "text": plain(between(n, "\">", "</marquee>")?.rsplit("\">").next()?)})
    } else if n.starts_with("<details class=\"sw sp\">") {
        json!({"kind": "spoiler", "title": plain(between(n, "<summary>", "</summary>")?), "text": plain(between(n, "</summary>", "</details>")?)})
    } else {
        let r = n.strip_prefix("<div class=\"sw\">");
        let body = r.unwrap_or(n).trim_end_matches("</div>");
        let body = if title.is_empty() { body } else { body.split_once("</div>").map_or("", |x| x.1) };
        json!({"kind": "text", "title": title, "text": plain(body.trim_start_matches("<div>")), "plain": r.is_none()})
    };
    // we only trust the result if it builds back into the exact same piece
    let t = json!({"widgets": [w]});
    let made = widgets::render(&V(&t), &mut Notes::new(), "#ffffff", "#000000", "#000000").about;
    let icons = |s: &str| {
        s.split("cdn.simpleicons.org/")
            .enumerate()
            .map(|(i, p)| {
                if i == 0 {
                    p.to_string()
                } else {
                    p.split_once('"')
                        .map_or(String::new(), |(a, b)| format!("{}\"{b}", a.split('/').next().unwrap_or("")))
                }
            })
            .collect::<String>()
    };
    (icons(&made) == icons(n)).then(|| w)
}

fn music(n: &str) -> Option<Value> {
    let src = plain(n.rsplit("<iframe").next()?.split("src=\"").nth(1)?.split('"').next()?);
    let e = fetch::embed(&src)?;
    let skin = between(n, "<div class=\"sw mu ", "\"")?;
    let (mut title, mut artist) = (
        between(n, "<div class=\"tt\">", "</div>").map(plain).unwrap_or_default(),
        between(n, "<div class=\"sm\">", "</div>").map(plain).unwrap_or_default(),
    );
    if let "amp" | "term" = skin {
        let line = if skin == "amp" {
            between(n, "<div>♪ ", " ♪</div>").map(plain)?
        } else {
            title.trim_start_matches("♪ ").to_string()
        };
        (artist, title) =
            line.split_once(" — ").map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((String::new(), line));
    }
    let mode = if n.contains("<iframe width=\"0\"") {
        "hidden"
    } else if n.contains("<details>") {
        "drawer"
    } else {
        "open"
    };
    let cover =
        n.split("<img class=\"cv\"").nth(1).and_then(|s| between(s, "src=\"", "\"")).map(plain).unwrap_or_default();
    Some(
        json!({"kind": "music", "url": e.page, "title": title, "artist": artist, "cover": cover, "skin": skin, "mode": mode, "autoplay": src.contains("autoplay=1") && mode != "hidden", "repeat": src.contains("loop=1")}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// theme → code → theme → code: the second code has to match the first
    #[test]
    fn round_trip() {
        let sets: Vec<Value> = serde_json::from_str(include_str!("../web/presets.json")).unwrap();
        let items = json!([
            {"kind": "text", "title": "о себе", "text": "привет & <пока>\nвторая строка"}, {"kind": "text", "text": "без рамки", "plain": true, "title": "т"},
            {"kind": "links", "title": "я", "items": [{"label": "telegram", "url": "https://t.me/telegram", "icon": "telegram"}, {"label": "сайт", "url": "https://example.com/?a=1&b=2", "icon": ""}]},
            {"kind": "bars", "title": "статы", "items": [{"label": "сон", "value": 20}, {"label": "кофе", "value": 95}]},
            {"kind": "blink", "title": "плашки", "look": "blink", "items": [{"label": "люблю рок & ролл", "url": ""}, {"label": "", "url": "https://example.com/88.gif"}]}, {"kind": "blink", "title": "", "look": "mark", "items": [{"label": "раз", "url": ""}]},
            {"kind": "tags", "text": "игры, музыка", "title": ""}, {"kind": "quote", "text": "слова", "title": "автор"}, {"kind": "marquee", "text": "★ привет ★", "speed": 7},
            {"kind": "spoiler", "title": "жми", "text": "внутри"}, {"kind": "gallery", "title": "", "items": [{"url": "https://example.com/a.png"}]},
            {"kind": "lastfm", "q": "RJ", "title": "слушаю", "count": 4, "data": {"user": "RJ"}}, {"kind": "date", "title": "новый год", "date": "2027-01-01"}, {"kind": "date", "title": "", "date": "2028-02-29"},
            {"kind": "shelf", "title": "любимое", "items": [{"url": "https://example.com/b.png", "label": "раз"}]},
            {"kind": "music", "url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ", "title": "песня", "artist": "кто-то", "cover": "https://example.com/c.jpg", "skin": "amp", "mode": "drawer", "repeat": true, "autoplay": true},
            {"kind": "music", "slot": "meet", "url": "https://open.spotify.com/track/4PTG3Z6ehGkBFwjybzWkR8", "title": "песня", "artist": "кто-то", "cover": "", "skin": "vinyl", "mode": "open"},
        ]);
        // one decoration of every kind per theme, going in circles
        let pick = |all: &[&'static str], i: usize| json!(all[i % all.len()]);
        for (i, s) in sets.into_iter().enumerate() {
            let name = s["name"].clone();
            let mut t = s["set"].clone();
            if i % 4 != 3 {
                for (k, all) in CHOICES.iter().filter(|c| {
                    [
                        "icon_set",
                        "img_fx",
                        "ava_over",
                        "friend_style",
                        "long_box",
                        "noise",
                        "intro",
                        "head_style",
                        "card_style",
                    ]
                    .contains(&c.0)
                }) {
                    t[*k] = pick(all, i + 1);
                }
                for (k, v) in [
                    ("icon_color", json!("#12ab34")),
                    ("icon_urls", json!([{"url": "https://example.com/1.png"}, {"url": "https://example.com/2.png"}])),
                    ("ava_over_url", json!("https://example.com/f.png")),
                    ("ava_over_size", json!(120 + i)),
                    ("noise_a", json!(17 + i)),
                    ("long_h", json!(300 + i)),
                    ("logo_image", json!("https://example.com/l.png")),
                    ("card_image", json!("https://example.com/k.png")),
                    ("nav_sep", json!("✦")),
                    ("intro_text", json!("привет & <3")),
                    ("intro_color", json!("#aa1122")),
                    ("intro_secs", json!(3)),
                    ("intro_image", json!(if i % 2 == 0 { "https://example.com/i.png" } else { "" })),
                    ("lb_friends", json!("друзьяшки; ’свои’")),
                    ("lb_about", json!("обо мне")),
                    ("lb_tv", json!("тв")),
                    ("sel_fx", json!(true)),
                    ("scroll_fx", json!(i % 2 == 0)),
                    ("taskbar", json!(i % 3 == 0)),
                    ("img_hover", json!(true)),
                ] {
                    t[k] = v;
                }
            }
            // no internet in tests, so system fonts only
            t["font_body"] = json!("Georgia");
            t["font_head"] = json!("Impact");
            t["widgets"] = items.clone();
            t["stickers"] = json!([{"url": "https://example.com/s.png", "side": "right", "offset": 3, "top": 20, "size": 140, "rot": 15, "anim": "float"}]);
            t["custom_css"] = json!(".profile h4{letter-spacing:3px}");
            let a = theme::build(&t);
            let g = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_string();
            let r = read(&g(&a, "code"), &g(&a, "about"), &g(&a, "meet")).unwrap_or_else(|| panic!("{name}: не узнал"));
            assert!(!r["widgets"].as_array().unwrap().iter().any(|w| w["kind"] == "html"), "{name}: {}", r["widgets"]);
            assert_eq!(r["custom_css"], ".profile h4{letter-spacing:3px}", "{name}: что-то ушло в свой css");
            for k in t
                .as_object()
                .unwrap()
                .keys()
                .filter(|k| k.starts_with("lb_") || k.starts_with("intro") || k.starts_with("ava_over"))
            {
                let seen = r[k].is_null()
                    || r[k] == t[k]
                    || t["intro"] == "none" && k.starts_with("intro")
                    || t["ava_over"] == "none"
                    || k == "ava_over_url";
                assert!(seen, "{name} {k}: {} вместо {}", r[k], t[k]);
            }
            let b = theme::build(&r);
            for k in ["about", "meet"] {
                assert_eq!(g(&a, k), g(&b, k), "{name} {k}");
            }
            let (x, y) = (rules(&g(&a, "code")), rules(&g(&b, "code")));
            let only = |p: &[String], q: &[String]| p.iter().filter(|r| !q.contains(r)).cloned().collect::<Vec<_>>();
            assert!(
                only(&x, &y).is_empty() && only(&y, &x).is_empty(),
                "{name}\nпропало: {:#?}\nлишнее: {:#?}",
                only(&x, &y),
                only(&y, &x)
            );
        }
    }

    /// code from the real site: SPACETEN_SAMPLE=file with html_css_code, about and meet
    #[test]
    fn sample() {
        let Ok(p) = std::env::var("SPACETEN_SAMPLE") else { return };
        let v: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
        let s = |k: &str| v[k].as_str().unwrap();
        let mut r = read(s("html_css_code"), s("about"), s("meet")).unwrap();
        for w in r["widgets"].as_array_mut().unwrap() {
            w["data"] = Value::Null;
        }
        println!("{r:#}");
    }
}
