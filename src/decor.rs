//! extra stuff on top of the theme: intro, icons, labels, avatar frames, noise and other small things.

use crate::art::{self, svg, uri};
use crate::theme::{img_url, Notes, V};

/// site labels you can replace: key, block, what to hide in it
pub const LABELS: &[(&str, &str, &str)] = &[
    ("lb_contact", ".contact .heading", "h4"),
    ("lb_interests", ".interests-section .heading", "h4"),
    ("lb_links", ".table-section:not(.interests-section) .heading", "h4"),
    ("lb_blurbs", ".blurbs .heading", "h4"),
    ("lb_friends", ".friends:not(.st-profile-comments) .heading", "h4"),
    ("lb_comments", ".st-profile-comments .heading", "h4"),
    ("lb_about", ".blurbs .section:nth-child(1)", ".blurb-header"),
    ("lb_meet", ".blurbs .section:nth-child(2)", ".blurb-header"),
    ("lb_general", ".interests-table tr:nth-child(1) .label-col", "p"),
    ("lb_music", ".interests-table tr:nth-child(2) .label-col", "p"),
    ("lb_movies", ".interests-table tr:nth-child(3) .label-col", "p"),
    ("lb_tv", ".interests-table tr:nth-child(4) .label-col", "p"),
    ("lb_books", ".interests-table tr:nth-child(5) .label-col", "p"),
    ("lb_heroes", ".interests-table tr:nth-child(6) .label-col", "p"),
];

/// text inside content:"…". the site won't let backslashes and brackets through
fn quoted(s: &str) -> String {
    art::cut(
        &s.chars().filter(|c| !"\\{}<>\n\r".contains(*c)).map(|c| if c == '"' { '”' } else { c }).collect::<String>(),
        60,
    )
}

fn url(t: &V, key: &str, notes: &mut Notes, ru: &str, en: &str) -> Option<String> {
    let u = img_url(t.s(key));
    if u.is_none() && !t.s(key).is_empty() {
        let what = if crate::en() { en } else { ru };
        notes.bad(tf!(
            "{what} не покажется: нужна прямая ссылка на картинку, https://…",
            "{what} won't show: it needs a direct image link, https://…"
        ));
    }
    u
}

// icons

const PIXEL: [[u8; 8]; 6] = [
    [0x30, 0x78, 0x78, 0x30, 0x02, 0x7f, 0xfa, 0xf8],
    [0x18, 0x18, 0x3c, 0xff, 0x7e, 0x3c, 0x66, 0xc3],
    [0x00, 0xff, 0xc3, 0xa5, 0x99, 0x81, 0xff, 0x00],
    [0x08, 0x0c, 0xfe, 0xff, 0xff, 0xfe, 0x0c, 0x08],
    [0x7e, 0xff, 0xdb, 0xff, 0x7e, 0x30, 0x20, 0x00],
    [0x3c, 0x7e, 0xff, 0x81, 0x81, 0xff, 0x7e, 0x3c],
];

/// icon shape on a 24×24 grid
fn glyph(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "hearts" => "M12 21C5 15 2 12 2 8a5 5 0 0 1 10-2 5 5 0 0 1 10 2c0 4-3 7-10 13z",
        "skulls" => "M12 2a9 9 0 0 0-9 9c0 3 2 5 4 6v5h3v-3h1v3h2v-3h1v3h3v-5c2-1 4-3 4-6a9 9 0 0 0-9-9zM8 9a2.5 2.5 0 1 1 0 5 2.5 2.5 0 0 1 0-5zm8 0a2.5 2.5 0 1 1 0 5 2.5 2.5 0 0 1 0-5zm-4 5l1.5 2.5h-3z",
        "bows" => "M12 8C8 3 3 3 2 5v9c1 2 6 2 8-1l-4 9 4-1 2-6 2 6 4 1-4-9c2 3 7 3 8 1V5c-1-2-6-2-10 3zM10 9h4v4h-4z",
        "stars" => "M12 1l3.2 7.3 7.8.8-5.9 5.2 1.7 7.7-6.8-4-6.8 4 1.7-7.7L1 9.1l7.8-.8z",
        "crosses" => "M10 1h4v6h6v4h-6v12h-4V11H4V7h6z",
        "bats" => "M12 8l1.5-3 1 3c2-3 6-4 9.5-3-2 2-2 5-2 8-2-2-5-1-6 1l-1.5-1-2.5 6-2.5-6L8 14c-1-2-4-3-6-1 0-3 0-6-2-8 3.5-1 7.5 0 9.5 3l1-3z",
        "paws" => "M12 11c4 0 7 4 6.5 7.5S15 21 12 20s-6 2-6.5-1.5S8 11 12 11zM5 8a2.2 3 0 1 1 0 6 2.2 3 0 0 1 0-6zm14 0a2.2 3 0 1 1 0 6 2.2 3 0 0 1 0-6zM9 2a2.2 3.2 0 1 1 0 6.4A2.2 3.2 0 0 1 9 2zm6 0a2.2 3.2 0 1 1 0 6.4A2.2 3.2 0 0 1 15 2z",
        "flowers" => "M12 8a4 4 0 1 1 4-1 4 4 0 1 1 1 7 4 4 0 1 1-5 5 4 4 0 1 1-5-5 4 4 0 1 1 1-7 4 4 0 1 1 4 1zm0 2a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z",
        _ => return None,
    })
}

fn icons(t: &V, css: &mut String, notes: &mut Notes, color: &str) {
    // the site hides some buttons, so we go by the picture and not by the position
    const NAMES: [&str; 8] =
        ["group_add", "award_star_add", "email", "arrow_right", "email_add", "exclamation", "rosette", "flag_red"];
    let nth = |i: usize| format!(".contact .icon[src$=\"/{}.png\"]", NAMES[i]);
    let set = t.s("icon_set");
    if set == "pixel" {
        for (i, rows) in PIXEL.iter().enumerate() {
            let d: String = rows
                .iter()
                .enumerate()
                .flat_map(|(y, r)| {
                    (0..8).filter(move |x| r >> (7 - x) & 1 == 1).map(move |x| format!("M{x} {y}h1v1h-1z"))
                })
                .collect();
            *css += &format!(
                "{}{{content:{}}}\n",
                nth(i),
                uri(&svg(8, 8, &format!("<path shape-rendering='crispEdges' fill='{color}' d='{d}'/>")))
            );
        }
    } else if set == "url" {
        let list: Vec<&str> =
            t.list("icon_urls").iter().map(|x| V(x).s("url")).filter(|u| !u.is_empty()).take(8).collect();
        let good: Vec<String> = list.iter().filter_map(|u| img_url(u)).collect();
        if good.len() < list.len() {
            notes.bad(tr!(
                "один из значков не покажется: нужна прямая ссылка на картинку, https://…",
                "one of the icons won't show: it needs a direct image link, https://…"
            ));
        }
        match good.as_slice() {
            [] => {}
            [one] => *css += &format!(".contact .icon{{content:url(\"{one}\")}}\n"),
            many => (0..8).for_each(|i| *css += &format!("{}{{content:url(\"{}\")}}\n", nth(i), many[i % many.len()])),
        }
    } else if let Some(d) = glyph(set) {
        *css += &format!(
            ".contact .icon{{content:{}}}\n",
            uri(&svg(24, 24, &format!("<path fill='{color}' fill-rule='evenodd' d='{d}'/>")))
        );
    }
}

// picture frame on the avatar

/// pattern around the edge. the avatar sits in the middle, size is the frame in % of the avatar
fn wreath(kind: &str, size: i64, round: bool, c1: &str, c2: &str) -> Option<String> {
    let half = 10_000.0 / size as f32;
    let (n, body) = match kind {
        "lace" => (if round { 22 } else { 24 }, format!("<circle r='12' fill='{c1}'/><circle r='7' fill='none' stroke='{c2}' stroke-width='1.5'/><circle r='2.5' fill='{c2}'/>")),
        "hearts" => (16, format!("<path transform='translate(-11 -11)scale(.9)' fill='{c1}' stroke='{c2}' d='{}'/>", glyph("hearts")?)),
        "stars" => (16, format!("<path transform='translate(-11 -11)scale(.9)' fill='{c1}' stroke='{c2}' d='{}'/>", glyph("stars")?)),
        "flowers" => (14, format!("<path transform='translate(-13 -13)scale(1.1)' fill='{c1}' stroke='{c2}' d='{}'/>", glyph("flowers")?)),
        "thorns" => (20, format!("<path d='M-17 0Q0-7 17 0M-6-3L0-16 4-3M2 1l6 12L10 1' fill='none' stroke='{c1}' stroke-width='3'/><path d='M-17 2Q0 8 17 2' fill='none' stroke='{c2}' stroke-width='2'/>")),
        "ears" => {
            // outer edge, tip, inner edge, in halves of the avatar
            let tip = (98.0 / half).min(1.45);
            let p = if round { [(0.93, 0.4), (0.84, tip), (0.34, 0.92)] } else { [(0.97, 0.76), (0.8, tip), (0.36, 0.76)] };
            let mid = p.iter().fold((0.0, 0.0), |m, q| (m.0 + q.0 / 3.0, m.1 + q.1 / 3.0));
            let ear = |side: f32, k: f32, c: &str| {
                let [o, t, i] = p.map(|q| (100.0 + side * half * (mid.0 + (q.0 - mid.0) * k), 100.0 - half * (mid.1 + (q.1 - mid.1) * k)));
                format!("<path fill='{c}' stroke='{c}' stroke-width='3' stroke-linejoin='round' d='M{:.0} {:.0}L{:.0} {:.0} {:.0} {:.0}z'/>", o.0, o.1, t.0, t.1 + 2.0, i.0, i.1)
            };
            let one = |s: f32| ear(s, 1.0, c1) + &ear(s, 0.5, c2);
            return Some(svg(200, 200, &(one(-1.0) + &one(1.0))));
        }
        _ => return None,
    };
    let mut o = format!("<defs><g id='a'>{body}</g></defs>");
    for i in 0..n {
        let k = i as f32 / n as f32;
        let (x, y, a) = if round {
            let f = k * std::f32::consts::TAU;
            (100.0 + half * f.sin(), 100.0 - half * f.cos(), k * 360.0)
        } else {
            let (side, p) = ((k * 4.0) as i32, (k * 4.0).fract() * 2.0 * half);
            match side {
                0 => (100.0 - half + p, 100.0 - half, 0.0),
                1 => (100.0 + half, 100.0 - half + p, 90.0),
                2 => (100.0 + half - p, 100.0 + half, 180.0),
                _ => (100.0 - half, 100.0 + half - p, 270.0),
            }
        };
        o += &format!("<use href='#a' transform='translate({x:.0} {y:.0})rotate({a:.0})'/>");
    }
    Some(svg(200, 200, &o))
}

fn avatar(t: &V, css: &mut String, notes: &mut Notes, ac: &str, a2: &str) {
    let size = t.n("ava_over_size", 100, 170, 125);
    let round = !matches!(t.s("avatar_shape"), "" | "square" | "round");
    let image = if t.s("ava_over") == "url" {
        url(t, "ava_over_url", notes, "рамка авы", "the avatar frame").map(|u| format!("url(\"{u}\")"))
    } else {
        wreath(t.s("ava_over"), size, round, ac, a2).map(|s| uri(&s))
    };
    let Some(image) = image else { return };
    let both = t.b("friends_same");
    let (who, after) = if both {
        (".profile .profile-pic,.friends-grid .person>a", ".profile .profile-pic::after,.friends-grid .person>a::after")
    } else {
        (".profile .profile-pic", ".profile .profile-pic::after")
    };
    *css += &format!("{who}{{position:relative;display:block}}\n{after}{{content:\"\";position:absolute;inset:-{:.1}%;pointer-events:none;background:{image} center/100% 100% no-repeat}}\n", (size - 100) as f32 / 2.0);
}

// noise

fn noise(t: &V, css: &mut String) {
    let (freq, octaves, size, anim) = match t.s("noise") {
        "grain" => (".8", 2, 200, "s-grain .7s steps(1) infinite"),
        "vhs" => (".004 .7", 1, 400, "s-vhs 5s linear infinite"),
        "static" => ("1.1", 1, 140, "s-grain .3s steps(1) infinite"),
        _ => return,
    };
    let image = uri(&svg(size, size, &format!("<filter id='n'><feTurbulence type='fractalNoise' baseFrequency='{freq}' numOctaves='{octaves}' stitchTiles='stitch'/><feColorMatrix values='0 0 0 0 .5 0 0 0 0 .5 0 0 0 0 .5 3 0 0 0 -1.2'/></filter><path filter='url(#n)' d='M0 0h{size}v{size}H0z'/>")));
    *css += &format!(".container::after{{content:\"\";position:fixed;inset:-{size}px;z-index:7;pointer-events:none;opacity:{:.2};background:{image};animation:{anim}}}\n", t.n("noise_a", 5, 80, 25) as f32 / 100.0);
}

// friends, scrolling, menu

fn friends(t: &V, css: &mut String) {
    const TILT: &str =
        ".friends-grid .person:nth-child(2n){rotate:2deg}\n.friends-grid .person:nth-child(3n){rotate:-2.5deg}\n";
    let look = match t.s("friend_style") {
        "wanted" => ".friends-grid .person{background:#e9d9b4;color:#3a2a14;padding:5px;box-shadow:0 3px 7px rgba(0,0,0,.45)}\n.friends-grid .person::before{content:\"WANTED\";display:block;font:700 13px Georgia,serif;letter-spacing:1px}\n.friends-grid .person a{color:#3a2a14}\n.friends-grid .person img{border-radius:0}\n",
        "polaroid" => ".friends-grid .person{display:flex;flex-direction:column-reverse;justify-content:flex-end;background:#fff;padding:6px 6px 2px;box-shadow:0 3px 8px rgba(0,0,0,.35)}\n.friends-grid .person a{color:#333}\n.friends-grid .person img{border-radius:0}\n",
        "pins" => ".friends-grid .person{position:relative;background:var(--c2);padding:12px 5px 4px;box-shadow:0 3px 7px rgba(0,0,0,.35)}\n.friends-grid .person::before{content:\"\";position:absolute;top:-4px;left:calc(50% - 6px);width:12px;height:12px;border-radius:50%;background:radial-gradient(circle at 35% 30%,#fff,var(--ac) 45%);box-shadow:1px 3px 3px rgba(0,0,0,.4)}\n",
        _ => return,
    };
    *css += look;
    *css += TILT;
}

fn long(t: &V, css: &mut String) {
    let who = match t.s("long_box") {
        "comments" => ".st-profile-comments .inner",
        "blurbs" => ".blurbs .inner",
        "all" => ".st-profile-comments .inner,.blurbs .inner,.interests-section .inner",
        _ => return,
    };
    *css += &format!(
        ":is({who}){{max-height:{}px;overflow-y:auto;scrollbar-color:var(--ac) transparent;scrollbar-width:thin}}\n",
        t.n("long_h", 120, 900, 400)
    );
}

// intro

/// opens on its own. only the animation makes it visible, so with motion turned off in the system it never shows up
fn intro(t: &V, css: &mut String, extra: &mut String, notes: &mut Notes) {
    let kind = t.s("intro");
    if !["curtain", "blinds", "fade", "tv", "circle"].contains(&kind) {
        return;
    }
    let wait = t.n("intro_secs", 1, 8, 2);
    let p = |x: f32| format!("{:.0}%", (wait as f32 + x) / (wait as f32 + 1.2) * 100.0);
    let color = t.c("intro_color", "#101010");
    let image = url(t, "intro_image", notes, "картинка заставки", "the intro picture");
    *css += &format!(".ntr{{position:fixed;inset:0;z-index:99;visibility:hidden;pointer-events:none;overflow:hidden;animation:s-ntr {wait}.2s linear both}}\n@keyframes s-ntr{{0%,99%{{visibility:visible}}100%{{visibility:hidden}}}}\n");
    let back = match &image {
        Some(u) => format!("{color} url(\"{u}\") center/cover"),
        None if kind == "curtain" => format!("repeating-linear-gradient(90deg,rgba(255,255,255,.13) 0 14px,rgba(0,0,0,.22) 44px,rgba(255,255,255,.13) 72px),{color}"),
        None => color,
    };
    // two halves: one picture for the whole screen, each half shows its own part
    let (a, b, go_a, go_b) = match kind {
        "curtain" => (
            "clip-path:inset(0 50% 0 0)",
            "clip-path:inset(0 0 0 50%)",
            "transform:translateX(-50%)",
            "transform:translateX(50%)",
        ),
        "blinds" | "tv" => (
            "clip-path:inset(0 0 50% 0)",
            "clip-path:inset(50% 0 0 0)",
            "transform:translateY(-50%)",
            "transform:translateY(50%)",
        ),
        "circle" => ("clip-path:circle(75%)", "display:none", "clip-path:circle(0)", "opacity:0"),
        _ => ("", "display:none", "opacity:0", "opacity:0"),
    };
    let (start, ease) = if kind == "tv" { (0.75, "cubic-bezier(.7,0,1,.5)") } else { (0.1, "ease-in-out") };
    *css += &format!(".ntr i{{position:absolute;inset:0;background:{back}}}\n");
    for (n, side, go) in [(1, a, go_a), (2, b, go_b)] {
        *css += &format!(".ntr i:nth-child({n}){{{side};animation:s-ntr{n} {wait}.2s {ease} both}}\n@keyframes s-ntr{n}{{{}{{{}}}100%{{{go}}}}}\n", format_args!("0%,{}", p(start)), if kind == "circle" && n == 1 { "clip-path:circle(75%)" } else if go.starts_with("opacity") { "opacity:1" } else { "transform:none" });
    }
    if kind == "tv" {
        *css += &format!(".ntr u{{position:absolute;left:0;right:0;top:calc(50% - 2px);height:4px;background:#fff;box-shadow:0 0 22px 6px #fff;animation:s-ntru {wait}.2s ease-out both}}\n@keyframes s-ntru{{0%,{}{{transform:scaleX(0)}}{}{{transform:none;opacity:1}}100%{{opacity:0}}}}\n", p(0.0), p(0.5));
    }
    let text = art::esc(&art::cut(t.s("intro_text"), 80));
    if !text.is_empty() {
        *css += &format!(".ntr b{{position:absolute;left:5%;right:5%;top:50%;translate:0 -50%;text-align:center;font:700 46px var(--fh);color:var(--ht);text-shadow:0 2px 14px rgba(0,0,0,.6);animation:s-ntrb {wait}.2s ease both}}\n@keyframes s-ntrb{{0%{{opacity:0}}12%,{}{{opacity:1}}{},100%{{opacity:0}}}}\n", p(-0.3), p(0.1));
    }
    *extra += &format!(
        "<div class=\"ntr\"><i></i><i></i>{}{}</div>\n",
        if kind == "tv" { "<u></u>" } else { "" },
        if text.is_empty() { String::new() } else { format!("<b>{text}</b>") }
    );
}

// all together

pub fn add(t: &V, css: &mut String, extra: &mut String, notes: &mut Notes, foreign: bool, ac: &str, a2: &str) {
    for (key, block, hide) in LABELS {
        let s = quoted(t.s(key));
        if s.is_empty() {
            continue;
        }
        let head = key.starts_with("lb_") && *hide == "h4";
        let pre = if head && !foreign && t.s("head_style") == "terminal" { "> " } else { "" };
        let up = if head && t.b("head_upper") { ";text-transform:uppercase" } else { "" };
        let color = if *hide == ".blurb-header" { ";display:block;color:var(--at)" } else { "" };
        *css += &format!(
            "{block} {hide}{{display:none}}\n{block}::before{{content:\"{pre}{s}\";font-weight:700{color}{up}}}\n"
        );
    }
    let tint = "grayscale(1) sepia(1) saturate(6) hue-rotate(var(--ih))";
    let fx = match t.s("img_fx") {
        "gray" => "grayscale(1)",
        "sepia" => "sepia(.85)",
        "tint" => tint,
        "ink" => "grayscale(1) contrast(1.9)",
        "dim" => "brightness(.65) saturate(.7)",
        _ => "",
    };
    if !fx.is_empty() {
        const WHO: &str = ".profile :is(.profile-pic,.person,.comments-table td:first-child) img";
        *css += &format!("{WHO}{{filter:{fx};transition:filter .3s}}\n");
        if t.b("img_hover") {
            *css += &format!("{WHO}:hover{{filter:none}}\n");
        }
    }
    icons(t, css, notes, &t.c("icon_color", ac));
    if let Some(u) = url(t, "logo_image", notes, "логотип", "the logo") {
        *css += &format!(".logo-img{{content:url(\"{u}\");object-fit:contain}}\n");
    }
    let sep = t.s("nav_sep");
    if !sep.is_empty() && sep != "none" && sep.chars().count() <= 2 && !sep.contains(['"', '\\', '<', '{', '}']) {
        *css += &format!(".site-navigation>.links li:not(:last-child)::after{{content:\"{sep}\"}}\n");
    }
    if t.b("sel_fx") {
        *css += "::selection{background:var(--ac);color:var(--ht)}\n";
    }
    if t.b("scroll_fx") {
        // the window scrollbar belongs to the site itself, so on desktop we scroll the page inside the profile
        *css += "@media(min-width:821px){html{position:fixed;inset:0;overflow-y:auto;scrollbar-color:var(--ac) var(--pn)}}\n";
    }
    noise(t, css);
    if !foreign {
        avatar(t, css, notes, ac, a2);
        friends(t, css);
        long(t, css);
        if let Some(u) = url(t, "card_image", notes, "картинка в блоках", "the block picture") {
            *css += &format!("{}{{background-image:linear-gradient(var(--cd),var(--cd)),url(\"{u}\");background-size:cover;background-position:center}}\n", crate::theme::CARDS);
        }
        if t.b("taskbar") {
            *css += "@media(min-width:821px){.container{padding-bottom:64px}.profile .contact.contact-box,.profile .contact.contact-box:hover{position:fixed;left:0;right:0;bottom:0;z-index:8;margin:0;display:flex;align-items:center;border:0;border-top:2px solid rgba(255,255,255,.45);border-radius:0;box-shadow:0 -2px 8px rgba(0,0,0,.35);background:linear-gradient(var(--ac),var(--a2));transform:none}.contact-box .heading{flex:none;margin:0;padding:8px 22px;border-radius:0 14px 14px 0;background:linear-gradient(rgba(255,255,255,.35),transparent),var(--nv)}.contact-box .heading::after{content:none}.contact-box .inner,.contact-box .f-row{display:flex;flex-wrap:wrap;gap:4px 14px;padding:4px 8px}.contact-box .inner a{color:var(--ht)}}\n";
        }
    }
    intro(t, css, extra, notes);
}
