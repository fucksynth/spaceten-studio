//! turns theme settings into code for the profile fields and checks it against the site's rules.

use crate::art::{self, rgba};
use crate::{decor, fetch, widgets};
use serde_json::{json, Value};

/// easy access to settings: anything broken gets swapped for the default
#[derive(Clone, Copy)]
pub struct V<'a>(pub &'a Value);
impl<'a> V<'a> {
    pub fn s(&self, k: &str) -> &'a str {
        self.0[k].as_str().unwrap_or("").trim()
    }
    pub fn n(&self, k: &str, min: i64, max: i64, def: i64) -> i64 {
        let v = &self.0[k];
        v.as_i64()
            .or_else(|| v.as_f64().map(|f| f.round() as i64))
            .or_else(|| v.as_str()?.parse().ok())
            .unwrap_or(def)
            .clamp(min, max)
    }
    pub fn b(&self, k: &str) -> bool {
        self.0[k].as_bool().unwrap_or(false)
    }
    pub fn c(&self, k: &str, def: &str) -> String {
        let s = self.s(k);
        if art::rgb(s).is_some() {
            s.to_lowercase()
        } else {
            def.into()
        }
    }
    pub fn list(&self, k: &str) -> &'a [Value] {
        self.0[k].as_array().map(|a| a.as_slice()).unwrap_or(&[])
    }
}

/// picture address the way the site allows it
pub fn img_url(s: &str) -> Option<String> {
    let s = s.trim();
    if let Some(id) = s.strip_prefix("/api/v1/media/") {
        return (id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')).then(|| s.to_string());
    }
    let s = match s.strip_prefix("http://") {
        Some(r) => format!("https://{r}"),
        None => s.to_string(),
    };
    let s = s.split('#').next()?.to_string();
    let host = s.strip_prefix("https://")?.split(['/', '?']).next()?;
    if host.len() < 4
        || !host.contains('.')
        || host.contains([':', '@'])
        || s.len() > 2000
        || s.contains('\\')
        || s.chars().any(|c| c as u32 <= 32)
    {
        return None;
    }
    Some(
        s.replace('"', "%22")
            .replace('\'', "%27")
            .replace('(', "%28")
            .replace(')', "%29")
            .replace('<', "%3C")
            .replace('>', "%3E"),
    )
}

pub fn link_url(s: &str) -> Option<String> {
    let s = s.trim();
    let ok =
        (s.starts_with("https://") || s.starts_with("http://")) && s.len() < 2000 && !s.chars().any(|c| c as u32 <= 32);
    ok.then(|| s.to_string())
}

pub struct Notes(Vec<Value>);
impl Notes {
    pub fn new() -> Self {
        Notes(vec![])
    }
    pub fn bad(&mut self, t: impl Into<String>) {
        self.0.push(json!({"level": "bad", "text": t.into()}));
    }
    pub fn warn(&mut self, t: impl Into<String>) {
        self.0.push(json!({"level": "warn", "text": t.into()}));
    }
}

pub const CARDS: &str =
    ".profile :is(.mood,.contact,.url-info,.table-section,.blog-preview,.profile-bulletins,.blurbs,.friends)";

/// section headers. the bulletins box has a bare h4 instead of .heading, :where keeps the weight the same
const HEAD: &str = ".profile :is(.heading,:where(.profile-bulletins)>.section-header)";
/// the bulletins header on its own
const BHEAD: &str = ".profile :where(.profile-bulletins)>.section-header";

const CORE: &str = r#"body{color:var(--tx);font-family:var(--fb)}
.container{width:var(--w);position:relative;z-index:1;padding:14px 0}
.st-profile-page{position:relative;background:none;color:var(--tx);border:var(--bd);border-radius:var(--rd);box-shadow:var(--gl);font-size:var(--fs)}
.st-profile-page::before{content:"";position:absolute;inset:0;z-index:-1;border-radius:inherit;background:var(--pn);backdrop-filter:blur(var(--bl))}
.st-profile-page a,.st-profile-page .link-button{color:var(--ln)}
.st-profile-page a:hover{color:var(--lh)}
.profile .heading{color:var(--ht);padding:5px 10px;font-family:var(--fh);font-size:var(--hs);letter-spacing:var(--hl)}
.profile .heading h4{font-size:inherit;font-weight:700}
.profile .heading a{color:inherit;font-size:.85em;float:right;margin-left:10px}
.profile .inner{padding:9px}
.profile :is(.mood,.url-info,.blog-preview){padding:9px 11px}
.profile :is(.mood,.url-info,.blog-preview) p:last-child{margin-bottom:0}
.blurbs .section h4,.friends .count{color:var(--at)}
.profile :where(.profile-bulletins)>.section-header{display:block;margin:0;font-weight:700}
.profile .bulletins-table{width:calc(100% - 18px);margin:9px;border-collapse:separate;border-spacing:2px}
.profile .bulletins-table :is(th,td){border:0;background:var(--c1);color:var(--tx);border-radius:calc(var(--rd)/3)}
.profile .bulletins-table th{background:var(--c2);color:var(--at);font-weight:700}
.details-table td,.comments-table td{background:var(--c1);border-radius:calc(var(--rd)/3)}
.details-table td:first-child,.comments-table td:first-child{background:var(--c2)}
.st-comment-reply{background:var(--c1)}
.st-profile-name{font-family:var(--fh);font-size:var(--ns);line-height:1.15;overflow-wrap:anywhere}
.profile .profile-pic{width:var(--av)}
.profile .profile-pic :is(img,.st-avatar-placeholder){width:100%;aspect-ratio:1;object-fit:cover;display:block}
.friends-grid .person img{width:100%;aspect-ratio:1;object-fit:cover;border-radius:calc(var(--rd)/2)}
footer{background:var(--pn);color:var(--tx);border-radius:var(--rd);margin-top:12px}
footer a{color:var(--ln)}
"#;

const HEADER: &str = r#".site-header{border-radius:var(--rd) var(--rd) 0 0}
.site-header::before{background:none}
.site-header,.top-links a,.top-links button{color:var(--ht)}
.site-navigation>.links{background:var(--nv);border-color:var(--bc);border-radius:0 0 var(--rd) var(--rd);margin-bottom:12px}
.site-navigation>.links li>a{color:var(--ht);font-family:var(--fb)}
.site-navigation>.links li:not(:last-child)::after{color:var(--ht);opacity:.4}
.search-area .search-aero-field input[type=text]{border-radius:calc(var(--rd)/2);border:1px solid var(--bc);padding:3px 7px}
.search-area .search-aero-submit{border-radius:calc(var(--rd)/2);border:1px solid var(--bc)}
"#;

fn keyframes(css: &str) -> String {
    // only add the animations we actually use
    const K: &[(&str, &str)] = &[
        ("s-spin", "to{transform:rotate(360deg)}"),
        ("s-float", "50%{transform:translateY(-9px)}"),
        ("s-pulse", "50%{transform:scale(1.05)}"),
        ("s-sway", "0%,100%{transform:rotate(-5deg)}50%{transform:rotate(5deg)}"),
        ("s-glitch", "0%,86%,100%{transform:none;filter:none}88%{transform:translate(3px,-2px);filter:hue-rotate(90deg)}91%{transform:translate(-4px,2px);filter:hue-rotate(-90deg)}94%{transform:translate(2px,1px) skewX(6deg)}"),
        ("s-hue", "to{filter:hue-rotate(360deg)}"),
        ("s-shift", "to{background-position:300% 0}"),
        ("s-bg", "50%{background-position:100% 100%}"),
        ("s-blink", "50%{opacity:.25}"),
        ("s-eq", "0%,100%{height:15%}50%{height:100%}"),
        ("s-run", "from{transform:translateX(100%)}to{transform:translateX(-100%)}"),
        ("s-bar", "from{width:4%}to{width:96%}"),
        ("s-grain", "0%{transform:none}20%{transform:translate(-31px,17px)}40%{transform:translate(22px,-40px)}60%{transform:translate(-14px,-23px)}80%{transform:translate(37px,28px)}"),
        ("s-vhs", "to{transform:translateY(400px)}"),
        ("s-swap", "50%{background-color:var(--a2);border-color:var(--ht)}"),
    ];
    K.iter().filter(|(n, _)| css.contains(&format!("{n} "))).map(|(n, b)| format!("@keyframes {n}{{{b}}}\n")).collect()
}

pub fn build(v: &Value) -> Value {
    let t = V(v);
    let mut notes = Notes::new();
    let ac = t.c("accent", "#5b8cff");
    let a2 = t.c("accent2", "#2b4bd8");
    let tx = t.c("text", "#1b2430");
    let ht = t.c("head_text", "#ffffff");
    let bc = t.c("border", &ac);
    let panel = t.c("panel", "#ffffff");
    let pa = t.n("panel_a", 0, 100, 90);
    let card = t.c("card", "#ffffff");
    let ca = t.n("card_a", 0, 100, 70);
    let bg1 = t.c("bg1", "#dfe9f7");
    let (bg2, bg3) = (t.c("bg2", &bg1), t.c("bg3", &bg1));
    let mut css = String::new();

    // fonts
    let mut family = |key: &str, def: &str| -> String {
        let f = t.s(key);
        let f = if f.is_empty() { def } else { f };
        if let Some((_, stack)) = fetch::SYSTEM_FONTS.iter().find(|x| x.0.eq_ignore_ascii_case(f)) {
            return stack.to_string();
        }
        match fetch::font(f) {
            Ok(face) => {
                let (cyr, face) = face.split_at(1);
                if cyr == "-" {
                    notes.warn(tf!(
                        "в шрифте «{f}» нет русских букв, русский текст будет обычным",
                        "\"{f}\" has no cyrillic, russian text will use a regular font"
                    ));
                }
                if !css.contains(face) {
                    css += face;
                }
                format!("\"{f}\",Verdana,sans-serif")
            }
            Err(e) => {
                notes.bad(tf!("шрифт не завёлся: {e}", "the font didn't load: {e}"));
                "Verdana,sans-serif".into()
            }
        }
    };
    let fb = family("font_body", "Verdana");
    let fh = family("font_head", "Verdana");

    let glow = t.n("glow", 0, 60, 0);
    let bw = t.n("border_w", 0, 8, 1);
    let bs = match t.s("border_style") {
        s @ ("dashed" | "dotted" | "double" | "ridge" | "outset") => s,
        _ => "solid",
    };
    let base = if t.s("bg_mode") == "image" { &panel } else { &bg1 };
    let pf = art::over(&panel, pa, base);
    let pf = art::over(&card, ca, &art::hex(pf));
    let mut at = art::rgb(&ac).unwrap_or_default();
    for step in 1..=10 {
        if art::contrast(at, pf) >= 4.5 {
            break;
        }
        at = art::over(&tx, step * 10, &ac);
    }
    css += &format!(
        "html{{--at:{};--tx:{tx};--ln:{};--lh:{};--ac:{ac};--a2:{a2};--ht:{ht};--bc:{bc};--pn:{};--cd:{};--c1:{};--c2:{};--nv:{};--bd:{};--rd:{}px;--bl:{}px;--gl:{};--w:{}px;--fb:{fb};--fh:{fh};--fs:{}%;--hs:{}%;--hl:{}px;--ns:{}px;--av:{}px}}\n",
        art::hex(at),
        t.c("link", &a2),
        t.c("hover", &ac),
        rgba(&panel, pa),
        rgba(&card, ca),
        rgba(&ac, 9),
        rgba(&ac, 24),
        rgba(&a2, 88),
        if bw == 0 { "0".into() } else { format!("{bw}px {bs} {bc}") },
        t.n("radius", 0, 40, 10),
        t.n("blur", 0, 30, 0),
        if glow == 0 { "none".into() } else { format!("0 0 {glow}px {}", rgba(&ac, 70)) },
        t.n("width", 640, 1200, 810),
        t.n("font_size", 75, 140, 100) * 4 / 5,
        t.n("head_size", 80, 180, 110),
        t.n("head_space", 0, 8, 0),
        t.n("name_size", 14, 64, 26),
        t.n("avatar_size", 90, 240, 160),
    );
    // a theme from the catalog paints the page itself, our base would only get in the way
    let foreign =
        t.list("widgets").iter().any(|w| w["kind"] == "tpl" && w["off"] != json!(true) && w["data"]["type"] == "theme");
    if !foreign {
        css += &CORE.replace(".profile .heading", HEAD);

        background(&t, &mut css, &mut notes, &bg1, &bg2, &bg3);
        header(&t, &mut css, &mut notes, &ac, &a2);

        // columns
        css += match t.s("columns") {
            "swap" => "@media(min-width:821px){.profile{display:flex;flex-direction:row-reverse}.profile .col{display:block;flex:1;min-width:0}.profile .w-40{flex:0 0 40%}}\n",
            "single" => ".profile,.profile .col{display:block;width:auto}\n",
            _ => "",
        };
        if t.b("hide_url") {
            css += ".profile .url-info{display:none}\n";
        }
        if t.b("hide_blog") {
            css += ".profile .blog-preview{display:none}\n";
        }
        if t.b("hide_bulletins") {
            css += ".profile .profile-bulletins{display:none}\n";
        }

        // blocks
        let cs = match t.s("card_style") {
            "glass" => "background:linear-gradient(165deg,rgba(255,255,255,.38),rgba(255,255,255,.05) 48%),var(--cd);border:1px solid rgba(255,255,255,.45);box-shadow:0 6px 18px rgba(0,0,0,.16),inset 0 1px 0 rgba(255,255,255,.6)",
            "bevel" => "background:var(--cd);border:2px solid;border-color:#fff #555 #555 #fff;border-radius:0",
            "neon" => "background:var(--cd);border:1px solid var(--ac);box-shadow:0 0 12px var(--ac),inset 0 0 14px var(--c2)",
            "dashed" => "background:var(--cd);border:2px dashed var(--bc)",
            "paper" => "background:var(--cd);border:0;box-shadow:0 3px 9px rgba(0,0,0,.28)",
            "window" => "background:var(--cd);border:2px solid var(--a2);border-radius:0;box-shadow:inset 0 0 0 2px var(--ht),inset 0 0 0 3px var(--bc),4px 4px 0 var(--bc)",
            "none" => "background:none;border:0",
            _ => "background:var(--cd);border:var(--bd)",
        };
        css += &format!("{CARDS}{{border-radius:var(--rd);overflow:hidden;margin:0 0 12px;{cs}}}\n");
        if t.s("card_style") == "paper" {
            css += ".profile .table-section,.profile .blurbs{transform:rotate(-.5deg)}\n.profile .contact,.profile .friends{transform:rotate(.4deg)}\n";
        }
        let head = match t.s("head_style") {
            "gradient" => ".profile .heading{background:linear-gradient(90deg,var(--ac),var(--a2))}\n",
            "glass" => ".profile .heading{background:linear-gradient(rgba(255,255,255,.6),rgba(255,255,255,.12) 49%,rgba(0,0,0,.08) 51%,rgba(255,255,255,.18)),var(--ac);text-shadow:0 1px 2px rgba(0,0,0,.45)}\n",
            "outline" => ".profile .heading{background:none;color:var(--at);border-bottom:var(--bd)}\n",
            "underline" => ".profile .heading{background:none;color:var(--at);margin:0 10px;padding:8px 0 4px;border-bottom:3px solid var(--ac)}\n",
            "win" => ".profile .heading{background:linear-gradient(90deg,var(--a2),var(--ac));margin:2px;padding:3px 6px}\n.profile .heading::after{content:\"_ □ ×\";float:right;font:700 11px monospace;letter-spacing:2px;margin-left:8px}\n",
            "xp" => ".profile .heading{background:linear-gradient(#5aa0ff,#1c5fe0 12%,#1a56d6 60%,#2f78f5 88%,#1746b0);color:#fff;text-shadow:1px 1px 1px #0a246a;border-radius:8px 8px 0 0}\n.profile .heading::after{content:\"×\";float:right;width:17px;border:1px solid #fff;border-radius:3px;background:linear-gradient(#f0997f,#d8431c);text-align:center;font:700 13px/16px Tahoma,sans-serif;margin-left:8px}\n",
            "pixel" => ".profile .heading{background:repeating-linear-gradient(var(--ac) 0 2px,var(--a2) 2px 4px);margin:3px;padding:3px 7px;border-bottom:2px solid var(--bc)}\n.profile .heading::after{content:\"▁ ▣ ✕\";float:right;font:700 11px monospace;margin-left:8px}\n",
            "file" => ".profile .heading{background:var(--ac);margin:10px 10px 0;padding:4px 10px;border-left:6px solid var(--a2)}\n.profile .heading::after{content:\"№ 0\" counter(s-n);counter-increment:s-n;float:right;opacity:.6;font:11px monospace}\n.profile{counter-reset:s-n}\n",
            "terminal" => ".profile .heading{background:none;color:var(--at);border-bottom:1px dashed var(--ac)}\n.profile .heading h4::before{content:\"> \"}\n.profile .heading h4::after{content:\"_\";animation:s-blink 1s steps(2) infinite}\n",
            "center" => ".profile .heading{background:linear-gradient(90deg,transparent,var(--ac),transparent);text-align:center}
.profile .heading a{color:var(--at)}\n",
            _ => ".profile .heading{background:var(--ac)}\n",
        };
        css += &head.replace(".profile .heading", HEAD);
        if t.s("head_style") == "terminal" {
            css += &format!("{BHEAD}::before{{content:\"> \"}}\n");
        }
        if t.b("head_upper") {
            css += &format!(".profile .heading h4,{BHEAD}{{text-transform:uppercase}}\n");
        }

        name_and_avatar(&t, &mut css);

        css += match t.s("icons") {
            "mono" => ".contact .icon{filter:grayscale(1)}\n",
            "dark" => ".contact .icon{filter:brightness(0)}\n",
            "light" => ".contact .icon{filter:brightness(0) invert(1)}\n",
            "tint" => ".contact .icon{filter:grayscale(1) sepia(1) saturate(6) hue-rotate(var(--ih))}\n",
            _ => "",
        };
        match t.s("hover_fx") {
            "lift" => {
                css += &format!("{CARDS}{{transition:transform .25s}}\n{CARDS}:hover{{transform:translateY(-3px)}}\n")
            }
            "glow" => {
                css +=
                    &format!("{CARDS}{{transition:box-shadow .25s}}\n{CARDS}:hover{{box-shadow:0 0 18px var(--ac)}}\n")
            }
            "tilt" => {
                css += &format!(
                    "{CARDS}{{transition:transform .25s}}\n{CARDS}:hover{{transform:rotate(-.8deg) scale(1.01)}}\n"
                )
            }
            _ => {}
        }
    }

    effects(&t, &mut css, &mut notes, &ac);

    let mut extra = String::new();
    if t.s("icons") == "tint" || t.s("img_fx") == "tint" {
        css += &format!("html{{--ih:{}deg}}\n", hue(&ac) - 45);
    }
    decor::add(&t, &mut css, &mut extra, &mut notes, foreign, &ac, &a2);

    // stickers on the sides of the page
    let mut stk = String::new();
    for s in t.list("stickers").iter().take(12) {
        let s = V(s);
        if s.s("url").is_empty() {
            continue;
        }
        let Some(u) = img_url(s.s("url")) else {
            notes.bad(tr!(
                "стикер не покажется: нужна прямая ссылка на картинку, https://…",
                "the sticker won't show: it needs a direct image link, https://…"
            ));
            continue;
        };
        let anim = match s.s("anim") {
            "float" => ";animation:s-float 4s ease-in-out infinite",
            "spin" => ";animation:s-spin 12s linear infinite",
            "sway" => ";animation:s-sway 4s ease-in-out infinite",
            _ => "",
        };
        // rotation goes in its own `rotate` so it doesn't fight with the animation
        stk += &format!(
            "<img class=\"stk\" alt=\"\" src=\"{}\" style=\"{}:{}%;top:{}%;width:{}px;rotate:{}deg{anim}\">\n",
            art::esc(&u),
            if s.s("side") == "right" { "right" } else { "left" },
            s.n("offset", 0, 60, 2),
            s.n("top", 0, 95, 20),
            s.n("size", 20, 600, 160),
            s.n("rot", -180, 180, 0),
        );
    }
    if !stk.is_empty() {
        css += ".stk{position:fixed;z-index:3;height:auto;max-width:none;pointer-events:none}\n@media(max-width:1000px){.stk{display:none}}\n";
    }

    let w = widgets::render(&t, &mut notes, &rgba(&panel, 100), &tx, &ac);
    css += &w.css;
    extra += &stk;
    extra += &w.code;

    let custom = t.s("custom_css").replace("</", "<\\/");
    if custom.contains("@import") {
        notes.warn(tr!(
            "в твоём css есть @import, сайт его вырежет. шрифт лучше впиши в разделе «шрифты»",
            "your css has @import and the site cuts it. put the font into \"fonts\" instead"
        ));
    }
    let anim_src = format!("{css}{extra}");
    css += &keyframes(&anim_src);
    if !custom.is_empty() {
        css += &custom;
        css.push('\n');
    }

    // can you even read it
    let k = art::contrast(art::rgb(&tx).unwrap_or_default(), pf);
    if foreign {
        // this formula can't judge the colors of someone else's theme
    } else if k < 3.0 {
        notes.warn(tr!(
            "текст сливается с блоками, возьми цвет поконтрастнее",
            "text blends into the blocks, pick a stronger color"
        ));
    } else if k < 4.5 {
        notes.warn(tr!("текст читается так себе, добавь контраста", "text is kinda hard to read, add some contrast"));
    }

    let code = format!("<style>\n{css}</style>\n{extra}").trim_end().to_string();
    let rules = css.matches('{').count();
    if rules > 690 {
        notes.bad(tr!(
            "слишком много css: сайт прочитает только первые 700 правил",
            "too much css: the site only reads the first 700 rules"
        ));
    }
    let fields = [
        ("code", "html/css code", &code, 24_000, 800),
        ("about", "about me", &w.about, 6_000, 200),
        ("meet", "who i'd like to meet", &w.meet, 6_000, 200),
    ];
    let mut out = serde_json::Map::new();
    let mut stats = vec![];
    for (id, label, body, max, lines) in fields {
        // the site counts length like javascript does, in utf-16 units
        let len = body.encode_utf16().count();
        let ln = body.lines().count().max(1);
        if len > max || ln > lines {
            notes.bad(tf!(
                "«{label}» не влезает: {len} из {max} знаков. убери что-нибудь или перекинь в другое место",
                "\"{label}\" doesn't fit: {len} of {max} characters. drop something or move it elsewhere"
            ));
        }
        let fr = body.matches("<iframe").count();
        if fr > 3 {
            notes.bad(tf!(
                "в «{label}» плееров: {fr}, а сайт покажет только 3",
                "\"{label}\" has {fr} players, the site shows only 3"
            ));
        }
        if body.matches("<img").count() > 32 {
            notes.bad(tf!(
                "в «{label}» больше 32 картинок, лишние сайт не покажет",
                "\"{label}\" has over 32 images, the site won't show the rest"
            ));
        }
        stats.push(json!({"id": id, "label": label, "len": len, "max": max}));
        out.insert(id.into(), json!(body));
    }
    out.insert("notes".into(), json!(notes.0));
    out.insert("stats".into(), json!(stats));
    Value::Object(out)
}

fn hue(hex: &str) -> i64 {
    let (r, g, b) = art::rgb(hex).unwrap_or_default();
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    if mx == mn {
        return 0;
    }
    let d = mx - mn;
    let h = if mx == r {
        (g - b) / d
    } else if mx == g {
        2.0 + (b - r) / d
    } else {
        4.0 + (r - g) / d
    };
    ((h * 60.0).round() as i64).rem_euclid(360)
}

fn background(t: &V, css: &mut String, notes: &mut Notes, bg1: &str, bg2: &str, bg3: &str) {
    // layers: (picture, size, position, repeat)
    let mut l: Vec<(String, String, &str, &str)> = vec![];
    let pc = rgba(&t.c("pattern_color", "#ffffff"), t.n("pattern_a", 0, 100, 30));
    if let Some((img, size)) = art::pattern(t.s("pattern"), &pc, t.n("pattern_size", 8, 160, 40)) {
        if t.s("pattern") == "grid" {
            let (a, b) = img.split_once("),linear").unwrap_or((&img, ""));
            let one = size.split(',').next().unwrap_or("").to_string();
            l.push((format!("{a})"), one.clone(), "0 0", "repeat"));
            l.push((format!("linear{b}"), one, "0 0", "repeat"));
        } else {
            l.push((img, size, "0 0", "repeat"));
        }
    }
    let mut moving = false;
    match t.s("bg_mode") {
        "gradient" => {
            moving = t.b("bg_move");
            let size = if moving { "300% 300%" } else { "cover" };
            l.push((
                format!("linear-gradient({}deg,{bg1},{bg2},{bg3})", t.n("bg_angle", 0, 360, 160)),
                size.into(),
                "0 0",
                "no-repeat",
            ));
        }
        "image" => {
            let dim = t.n("bg_dim", 0, 95, 0);
            if dim > 0 {
                let d = rgba("#000000", dim);
                l.push((format!("linear-gradient({d},{d})"), "cover".into(), "0 0", "no-repeat"));
            }
            match img_url(t.s("bg_image")) {
                Some(u) => {
                    let (s, p, r) = match t.s("bg_fit") {
                        "tile" => ("auto", "0 0", "repeat"),
                        "contain" => ("contain", "center", "no-repeat"),
                        _ => ("cover", "center", "no-repeat"),
                    };
                    l.push((format!("url(\"{u}\")"), s.into(), p, r));
                }
                None if t.s("bg_image").is_empty() => {}
                None => notes.bad(tr!(
                    "фон не покажется: нужна прямая ссылка на картинку, https://…",
                    "the background won't show: it needs a direct image link, https://…"
                )),
            }
        }
        _ => {}
    }
    let join = |f: &dyn Fn(&(String, String, &str, &str)) -> String| l.iter().map(f).collect::<Vec<_>>().join(",");
    *css += &format!("body{{background-color:{bg1}");
    if !l.is_empty() {
        *css += &format!(";background-image:{};background-size:{};background-position:{};background-repeat:{};background-attachment:fixed", join(&|x| x.0.clone()), join(&|x| x.1.clone()), join(&|x| x.2.into()), join(&|x| x.3.into()));
    } else {
        *css += ";background-image:none";
    }
    if moving && l.len() == 1 {
        *css += ";animation:s-bg 30s ease-in-out infinite";
    }
    *css += "}\n";
}

fn header(t: &V, css: &mut String, notes: &mut Notes, ac: &str, a2: &str) {
    if t.s("header_mode") != "site" {
        *css += HEADER;
        match img_url(t.s("header_image")) {
            Some(u) => *css += &format!(".site-header{{background:linear-gradient(rgba(0,0,0,.25),rgba(0,0,0,.25)),url(\"{u}\") center/cover}}\n"),
            None => {
                if !t.s("header_image").is_empty() {
                    notes.bad(tr!("картинка шапки не покажется: нужна прямая ссылка, https://…", "the header image won't show: it needs a direct link, https://…"));
                }
                *css += &format!(".site-header{{background:linear-gradient({ac},{a2})}}\n");
            }
        }
        match t.s("nav_style") {
            "pills" => *css += ".site-navigation>.links li:not(:last-child)::after{content:none}\n.site-navigation>.links{gap:5px}\n.site-navigation>.links li>a{background:var(--ac);border-radius:99px;padding:1px 10px}\n",
            "center" => *css += ".site-navigation>.links{justify-content:center}\n",
            _ => {}
        }
    }
    match img_url(t.s("banner_image")) {
        Some(u) => *css += &format!(".profile{{margin-top:0}}\n.st-profile-page>.profile::before{{content:\"\";display:block;height:{}px;margin:10px;border-radius:var(--rd);border:var(--bd);background:url(\"{u}\") center/cover}}\n@media(min-width:821px){{.st-profile-page>.profile::before{{display:table-caption}}}}\n", t.n("banner_h", 60, 400, 150)),
        None if !t.s("banner_image").is_empty() => notes.bad(tr!("баннер не покажется: нужна прямая ссылка на картинку, https://…", "the banner won't show: it needs a direct image link, https://…")),
        None => {}
    }
}

fn name_and_avatar(t: &V, css: &mut String) {
    *css += match t.s("name_fx") {
        "gradient" => ".st-profile-name{background-image:linear-gradient(90deg,var(--ac),var(--a2));background-clip:text;color:transparent;width:fit-content}\n",
        "rainbow" => ".st-profile-name{background:linear-gradient(90deg,#ff5f6d,#ffc371,#47e891,#4facfe,#b86bff,#ff5f6d) 0 0/300% 100%;background-clip:text;color:transparent;animation:s-shift 9s linear infinite}\n",
        "neon" => ".st-profile-name{color:#fff;text-shadow:0 0 4px #fff,0 0 10px var(--ac),0 0 22px var(--ac),0 0 40px var(--a2)}\n",
        "glitch" => ".st-profile-name{text-shadow:2px 0 #0ff,-2px 0 #f0f;animation:s-glitch 4s infinite}\n",
        "retro" => ".st-profile-name{color:var(--at);text-shadow:2px 2px 0 var(--a2),4px 4px 0 rgba(0,0,0,.25)}\n",
        "accent" => ".st-profile-name{color:var(--at)}\n",
        _ => "",
    };
    let shape = match t.s("avatar_shape") {
        "round" => "border-radius:22px".to_string(),
        "circle" => "border-radius:50%".into(),
        "blob" => "border-radius:62% 38% 46% 54%/48% 60% 40% 52%".into(),
        "hex" => "clip-path:polygon(25% 4%,75% 4%,100% 50%,75% 96%,25% 96%,0 50%)".into(),
        "star" => {
            "clip-path:polygon(50% 0,63% 33%,98% 35%,70% 57%,80% 92%,50% 72%,20% 92%,30% 57%,2% 35%,37% 33%)".into()
        }
        "heart" => format!("mask:{} center/contain no-repeat", art::heart_mask()),
        _ => "border-radius:0".into(),
    };
    let clipped = ["hex", "star", "heart"].contains(&t.s("avatar_shape"));
    *css += &format!(".profile .profile-pic :is(img,.st-avatar-placeholder){{{shape}}}\n");
    if t.b("friends_same") {
        *css += &format!(
            ".friends-grid .person img,.comments-table td:first-child img{{{shape};aspect-ratio:1;object-fit:cover}}\n"
        );
    }
    *css += &match (t.s("avatar_frame"), clipped) {
        ("" | "none", _) => String::new(),
        // shaped avatars would cut off a normal border, so we outline them with a shadow
        (_, true) => ".profile .profile-pic{filter:drop-shadow(0 0 2px var(--ac)) drop-shadow(0 0 6px var(--a2))}\n".into(),
        ("gradient", _) => format!(".profile .profile-pic a,.profile .profile-pic>img{{display:block}}\n.profile .profile-pic a{{padding:5px;background:linear-gradient(135deg,var(--ac),var(--a2));{shape}}}\n"),
        ("neon", _) => ".profile .profile-pic :is(img,.st-avatar-placeholder){box-shadow:0 0 0 2px var(--ac),0 0 18px var(--ac)}\n".into(),
        ("polaroid", _) => ".profile .profile-pic{background:#fff;padding:8px 8px 26px;box-shadow:0 4px 12px rgba(0,0,0,.35);rotate:-3deg;box-sizing:border-box}\n".into(),
        _ => ".profile .profile-pic :is(img,.st-avatar-placeholder){box-shadow:0 0 0 4px var(--ac)}\n".into(),
    };
    *css += match t.s("avatar_anim") {
        "spin" => ".profile .profile-pic :is(img,.st-avatar-placeholder){animation:s-spin 14s linear infinite}\n",
        "float" => ".profile .profile-pic{animation:s-float 5s ease-in-out infinite}\n",
        "pulse" => ".profile .profile-pic{animation:s-pulse 3s ease-in-out infinite}\n",
        "glitch" => ".profile .profile-pic :is(img,.st-avatar-placeholder){animation:s-glitch 5s infinite}\n",
        "hue" => ".profile .profile-pic :is(img,.st-avatar-placeholder){animation:s-hue 10s linear infinite}\n",
        _ => "",
    };
}

fn effects(t: &V, css: &mut String, notes: &mut Notes, ac: &str) {
    let kind = t.s("fx");
    if !kind.is_empty() && kind != "none" {
        let glyph = if t.s("fx_glyph").is_empty() { "★".to_string() } else { art::cut(t.s("fx_glyph"), 4) };
        let (w, h) = (art::TILE_W, art::TILE_H);
        let z = if t.b("fx_front") { 5 } else { 0 };
        *css += &format!("html::before,html::after{{content:\"\";position:fixed;inset:-{h}px -{w}px;z-index:{z};pointer-events:none;background-size:{w}px {h}px}}\n");
        for (i, l) in
            art::particles(kind, &t.c("fx_color", ac), t.n("fx_density", 1, 10, 4), t.n("fx_speed", 1, 10, 5), &glyph)
                .iter()
                .enumerate()
        {
            let side = if i == 0 { "before" } else { "after" };
            let mode = if l.twinkle { "ease-in-out infinite alternate" } else { "linear infinite" };
            *css += &format!("html::{side}{{background-image:{};animation:s-p{i} {:.1}s {mode}}}\n", l.image, l.secs);
            *css += &if l.twinkle {
                format!(
                    "@keyframes s-p{i}{{from{{opacity:{}}}to{{opacity:{}}}}}\n",
                    if i == 0 { ".15" } else { "1" },
                    if i == 0 { "1" } else { ".15" }
                )
            } else {
                format!("@keyframes s-p{i}{{to{{transform:translate({}px,{}px)}}}}\n", l.dx * w, l.dy * h)
            };
        }
    }
    if t.b("scanlines") {
        *css += "body::before{content:\"\";position:fixed;inset:0;z-index:6;pointer-events:none;background:repeating-linear-gradient(rgba(0,0,0,.22) 0 1px,transparent 1px 3px)}\n";
    }
    if t.b("vignette") {
        *css += "body::after{content:\"\";position:fixed;inset:0;z-index:0;pointer-events:none;background:radial-gradient(transparent 55%,rgba(0,0,0,.6))}\n";
    }
    let cur = if t.s("cursor") == "url" {
        let u = img_url(t.s("cursor_url"));
        if u.is_none() && !t.s("cursor_url").is_empty() {
            notes.bad(tr!(
                "курсор не покажется: нужна прямая ссылка на картинку, https://…",
                "the cursor won't show: it needs a direct image link, https://…"
            ));
        }
        u.map(|u| format!("url(\"{u}\")"))
    } else {
        art::cursor(t.s("cursor"), &t.c("cursor_color", ac))
    };
    if let Some(c) = cur {
        *css += &format!("body,body *{{cursor:{c},auto}}\n");
    }
}
