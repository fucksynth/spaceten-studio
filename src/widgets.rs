//! blocks for "about me" and "who i'd like to meet": players, github, telegram and the rest.

use crate::art::{self, cut, esc, Card};
use crate::theme::{img_url, link_url, Notes, V};
use crate::{collect, fetch};
use serde_json::Value;

pub struct Out {
    pub about: String,
    pub meet: String,
    pub code: String,
    pub css: String,
}

const BASE: &str = r#".sw{position:relative;margin:10px 0;padding:11px;border-radius:var(--rd);background:var(--c1);border:1px solid var(--bc);color:var(--tx);line-height:1.4;overflow:hidden}
.sw *{box-sizing:border-box}
.sw .st{font:700 110% var(--fh);margin-bottom:7px;color:var(--at)}
.sw .sm{opacity:.75;font-size:90%}
.sw .ic{width:54px;height:54px;border-radius:50%;object-fit:cover;flex:none}
.sw .rw{display:flex;gap:11px;align-items:center}
.sw .gr{flex:1;min-width:0}
.sw .nu{display:flex;flex-wrap:wrap;gap:4px 16px;margin-top:8px}
.sw .nu b{color:var(--at)}
.sw .bt{display:inline-block;margin-top:8px;padding:4px 13px;border-radius:99px;background:var(--ac);color:var(--ht)!important;font-weight:700}
.sw iframe{margin:0;border-radius:8px}
"#;

const MUSIC: &str = r#".mu .cv{width:84px;height:84px;object-fit:cover;flex:none;display:block;background:linear-gradient(135deg,var(--ac),var(--a2))}
.mu .tt{font-weight:700;overflow:hidden;text-overflow:ellipsis}
.mu iframe,.mu details{margin-top:10px}
.mu summary{cursor:pointer;display:inline-block;list-style:none;padding:4px 13px;border-radius:99px;background:var(--ac);color:var(--ht);font-weight:700}
.eq{display:flex;align-items:flex-end;gap:2px;height:26px}
.eq i{flex:1;max-width:7px;height:45%;background:var(--ac);animation:s-eq 1s ease-in-out infinite}
.eq i:nth-child(2n){height:80%;animation-duration:.7s}
.eq i:nth-child(3n){height:60%;animation-duration:1.3s}
.eq i:nth-child(5n){animation-duration:.5s}
"#;

fn skin_css(s: &str) -> &'static str {
    match s {
        "amp" => {
            r#".amp{background:linear-gradient(#4a4a5e,#26263a);border:2px solid;border-color:#8a8aa5 #111 #111 #8a8aa5;border-radius:3px;color:#dfe3ff}
.amp .bar{display:flex;justify-content:space-between;font:700 10px monospace;letter-spacing:2px;margin-bottom:7px;color:#ffd76a}
.amp .lcd{background:#000;border:2px solid;border-color:#111 #777 #777 #111;padding:7px;color:#1dfc4a;font:13px monospace;overflow:hidden}
.amp .lcd div:first-child{white-space:nowrap;animation:s-run 12s linear infinite}
.amp .eq{margin-top:6px}
.amp .eq i{background:linear-gradient(#ff4d3d,#ffe14d 40%,#1dfc4a)}
"#
        }
        "vinyl" => {
            r#".vinyl .sl{position:relative;width:150px;height:96px;flex:none}
.vinyl .cv{position:absolute;left:0;top:0;width:96px;height:96px;z-index:1;box-shadow:3px 0 9px rgba(0,0,0,.5)}
.vinyl .dk{position:absolute;right:0;top:2px;width:92px;height:92px;border-radius:50%;background:radial-gradient(circle,#111 4%,var(--ac) 5% 30%,#111 31%,#333 33%,#111 36%,#2c2c2c 50%,#111 53%,#333 68%,#111);animation:s-spin 3s linear infinite}
.vinyl .dk::after{content:"";position:absolute;inset:0;border-radius:50%;background:conic-gradient(transparent,rgba(255,255,255,.35) 8%,transparent 16% 50%,rgba(255,255,255,.35) 58%,transparent 66%)}
"#
        }
        "tape" => {
            r#".tape{background:linear-gradient(#3b3b45,#1e1e26);border-radius:10px;color:#222}
.tape .lb{background:linear-gradient(#fff8e6 62%,var(--ac) 62% 80%,var(--a2) 80%);border-radius:6px;padding:9px 12px 40px;min-height:112px}
.tape .wn{position:absolute;left:50%;top:62px;translate:-50% 0;width:170px;height:46px;border-radius:24px;background:#16161c;display:flex;justify-content:space-between;padding:6px 12px}
.tape .wn i{width:34px;height:34px;border-radius:50%;border:6px dashed #fff;background:#555;animation:s-spin 5s linear infinite}
.tape .sm{color:#444}
"#
        }
        "pod" => {
            r#".pod{width:210px;margin:10px auto;padding:13px;border-radius:22px;background:linear-gradient(160deg,#fff,#cfd3da);border:1px solid #aab;color:#222;text-align:center}
.pod .sc{background:#dfe9f2;border:2px solid #556;border-radius:7px;padding:8px;height:150px;overflow:hidden;font-size:11px}
.pod .cv{margin:0 auto 6px}
.pod .wh{width:112px;height:112px;margin:13px auto 0;border-radius:50%;background:#f7f7fa;box-shadow:inset 0 0 0 1px #bbc,0 1px 3px rgba(0,0,0,.25);display:grid;place-items:center}
.pod .wh a{width:42px;height:42px;border-radius:50%;background:linear-gradient(#d4d8e0,#fff);display:grid;place-items:center;color:#556!important}
"#
        }
        "term" => {
            r#".term{background:#050805;color:var(--ac);border:1px solid var(--ac);border-radius:0;font-family:'Courier New',monospace}
.term .pg{height:12px;border:1px solid var(--ac);margin-top:8px;padding:1px}
.term .pg i{display:block;width:42%;height:100%;background:repeating-linear-gradient(90deg,var(--ac) 0 6px,transparent 6px 8px);animation:s-bar 40s linear infinite}
"#
        }
        "aero" => {
            r#".aero{background:linear-gradient(rgba(255,255,255,.75),rgba(255,255,255,.15) 49%,rgba(0,60,120,.12) 51%,rgba(255,255,255,.35)),var(--ac);border:1px solid #fff;border-radius:16px;box-shadow:0 5px 16px rgba(0,40,90,.35),inset 0 0 12px rgba(255,255,255,.6);color:#05263f}
.aero .cv{border-radius:12px;border:2px solid #fff}
.aero .bl{width:44px;height:44px;flex:none;border-radius:50%;display:grid;place-items:center;color:#fff!important;background:radial-gradient(circle at 50% 18%,#fff,transparent 42%),radial-gradient(circle at 50% 100%,#8ff,var(--a2) 62%);box-shadow:0 2px 6px rgba(0,0,0,.4)}
"#
        }
        _ => {
            r#".glas{background:linear-gradient(135deg,rgba(255,255,255,.25),rgba(255,255,255,.04)),var(--cd);border:1px solid rgba(255,255,255,.35);border-radius:18px}
.glas .cv{border-radius:12px;box-shadow:0 5px 15px rgba(0,0,0,.4)}
.glas .pg{height:5px;border-radius:9px;background:var(--c2);margin-top:10px;overflow:hidden}
.glas .pg i{display:block;width:42%;height:100%;border-radius:9px;background:linear-gradient(90deg,var(--ac),var(--a2));animation:s-bar 60s linear infinite}
"#
        }
    }
}

const SHELF: &str = r#".shelf{display:flex;height:178px;padding:14px 11px;perspective:700px}
.shelf a{flex:1 1 0;min-width:0;transition:flex .45s;position:relative}
.shelf a:hover{flex:0 0 152px}
.shelf img{width:142px!important;max-width:none!important;height:142px!important;object-fit:cover;transform:rotateY(38deg);transform-origin:left;transition:transform .45s;box-shadow:-5px 4px 12px rgba(0,0,0,.45);border-radius:3px}
.shelf a:hover img{transform:none}
.shelf span{position:absolute;left:0;bottom:0;width:142px;padding:3px 6px;font-size:11px;background:rgba(0,0,0,.72);color:#fff;opacity:0;transition:opacity .3s}
.shelf a:hover span{opacity:1}
"#;

fn num(v: &Value) -> String {
    let n = v.as_i64().unwrap_or(0);
    match n {
        1_000_000.. => format!("{:.1}M", n as f64 / 1e6),
        10_000.. => format!("{}K", n / 1000),
        1000.. => format!("{:.1}K", n as f64 / 1e3),
        _ => n.to_string(),
    }
}

fn pic(u: &str) -> String {
    img_url(u).map(|u| format!("<img class=\"ic\" alt=\"\" src=\"{}\">", esc(&u))).unwrap_or_default()
}

fn a(href: &str, class: &str, body: &str) -> String {
    match link_url(href) {
        Some(h) => format!(
            "<a{} href=\"{}\">{body}</a>",
            if class.is_empty() { String::new() } else { format!(" class=\"{class}\"") },
            esc(&h)
        ),
        None => format!("<span class=\"{class}\">{body}</span>"),
    }
}

fn music(w: &V, notes: &mut Notes) -> Option<(String, &'static str)> {
    let Some(e) = fetch::embed(w.s("url")) else {
        if !w.s("url").is_empty() {
            notes.bad(tr!("плеер: ссылка не та. нужен трек с youtube, spotify, soundcloud, deezer, mixcloud или apple music", "player: wrong link. it takes tracks from youtube, spotify, soundcloud, deezer, mixcloud or apple music"));
        }
        return None;
    };
    let title = if w.s("title").is_empty() { e.service } else { w.s("title") };
    let (tt, ar) = (esc(&cut(title, 80)), esc(&cut(w.s("artist"), 60)));
    let cover = img_url(w.s("cover"))
        .map(|u| format!("<img class=\"cv\" alt=\"\" src=\"{}\">", esc(&u)))
        .unwrap_or_else(|| "<span class=\"cv\"></span>".into());
    let mut mode = w.s("mode");
    if mode == "hidden" && e.yt.is_none() {
        notes.warn(tf!(
            "{} не умеет играть фоном, поэтому плеер обычный. для фона кинь ссылку с youtube",
            "{} can't play in the background, so it's a regular player. use a youtube link for that",
            e.service
        ));
        mode = "open";
    }
    let mut q = vec![];
    if let Some(id) = &e.yt {
        if w.b("autoplay") || mode == "hidden" {
            q.push("autoplay=1".to_string());
        }
        if w.b("repeat") {
            q.push(format!("loop=1&amp;playlist={id}"));
        }
    }
    let src = format!("{}{}{}", esc(&e.src), if q.is_empty() { "" } else { "?" }, q.join("&amp;"));
    let frame = match mode {
        "hidden" => format!("<iframe width=\"0\" height=\"0\" src=\"{src}\"></iframe>"),
        "drawer" => tf!(
            "<details><summary>▶ врубить</summary><iframe height=\"{}\" src=\"{src}\"></iframe></details>",
            "<details><summary>▶ play</summary><iframe height=\"{}\" src=\"{src}\"></iframe></details>",
            e.height
        ),
        _ => format!("<iframe height=\"{}\" src=\"{src}\"></iframe>", e.height),
    };
    let play = a(&e.page, "bt", tr!("▶ открыть трек", "▶ open track"));
    let play = if mode == "hidden" { play } else { String::new() };
    let eq = format!("<div class=\"eq\">{}</div>", "<i></i>".repeat(16));
    let info = format!("<div class=\"tt\">{tt}</div><div class=\"sm\">{ar}</div>");
    let skin =
        ["amp", "vinyl", "tape", "pod", "term", "aero"].into_iter().find(|s| *s == w.s("skin")).unwrap_or("glas");
    let dash = if ar.is_empty() { tt.clone() } else { format!("{ar} — {tt}") };
    let body = match skin {
        "amp" => format!("<div class=\"bar\"><span>{}</span><span>_ □ ×</span></div><div class=\"lcd\"><div>♪ {dash} ♪</div>{eq}</div>{play}", e.service.to_uppercase()),
        "vinyl" => format!("<div class=\"rw\"><div class=\"sl\">{cover}<div class=\"dk\"></div></div><div class=\"gr\">{info}{play}</div></div>"),
        "tape" => format!("<div class=\"lb\">{info}</div><div class=\"wn\"><i></i><i></i></div>{play}"),
        "pod" => format!("<div class=\"sc\">{cover}{info}</div><div class=\"wh\">{}</div>", a(&e.page, "", "▶")),
        "term" => format!("<div>$ play --now</div><div class=\"tt\">♪ {dash}</div><div class=\"pg\"><i></i></div>{play}"),
        "aero" => format!("<div class=\"rw\">{cover}<div class=\"gr\">{info}{eq}</div>{}</div>", a(&e.page, "bl", "▶")),
        _ => format!("<div class=\"rw\">{cover}<div class=\"gr\">{info}<div class=\"pg\"><i></i></div>{play}</div></div>"),
    };
    Some((format!("<div class=\"sw mu {skin}\">{body}{frame}</div>"), skin))
}

fn days(d: &Value) -> Vec<(u8, u8, u8)> {
    let n = |v: &Value| v.as_u64().unwrap_or(0).min(60) as u8;
    d["days"]
        .as_array()
        .map(|a| a.iter().map(|x| (n(&x[0]).min(6), n(&x[1]), n(&x[2]).min(4))).collect())
        .unwrap_or_default()
}

/// a date like "2026-12-31": label and seconds since 1970
fn date(s: &str) -> Option<(String, i64)> {
    let p: Vec<i64> = s.split('-').filter_map(|x| x.parse().ok()).collect();
    let &[y, m, d] = p.as_slice() else { return None };
    if !(1970..=2200).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let (yy, mm) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    let days = 365 * yy + yy / 4 - yy / 100 + yy / 400 + (153 * mm + 2) / 5 + d - 1 - 719_468;
    let names = tr!(
        "января февраля марта апреля мая июня июля августа сентября октября ноября декабря",
        "january february march april may june july august september october november december"
    );
    let name = names.split(' ').nth(m as usize - 1)?;
    Some((if crate::en() { format!("{name} {d}, {y}") } else { format!("{d} {name} {y}") }, days * 86_400))
}

pub fn render(t: &V, notes: &mut Notes, panel: &str, tx: &str, ac: &str) -> Out {
    let mut o = Out { about: String::new(), meet: String::new(), code: String::new(), css: String::new() };
    let mut css: Vec<String> = vec![];
    let need = |css: &mut Vec<String>, s: &str| {
        if !css.iter().any(|x| x == s) {
            css.push(s.to_string());
        }
    };
    let base = t.s("live_base").trim_end_matches('/');
    let live_ok = img_url(&format!("{base}/x.svg")).is_some() && base.starts_with("https://");
    let colors = format!("bg={}&fg={}&ac={}", &panel[1..], &tx[1..], &ac[1..]);
    if !base.is_empty() && !live_ok {
        notes.bad(tr!(
            "адрес сервера должен быть с https:// и без порта, другие сайт не пускает",
            "the server address must start with https:// and have no port, the site blocks the rest"
        ));
    }

    for (i, w) in t.list("widgets").iter().enumerate().take(40) {
        let w = V(w);
        if w.b("off") {
            continue;
        }
        let d = &w.0["data"];
        let ds = |k: &str| d[k].as_str().unwrap_or("");
        let title = if w.s("title").is_empty() {
            String::new()
        } else {
            format!("<div class=\"st\">{}</div>", esc(&cut(w.s("title"), 80)))
        };
        let kind = w.s("kind");
        let live = |id: &str, href: &str| {
            a(
                href,
                "",
                &format!(
                    "<img alt=\"\" width=\"460\" src=\"{}\">",
                    esc(&format!("{base}/live/{kind}/{id}.svg?{colors}{}", if crate::en() { "&l=en" } else { "" }))
                ),
            )
        };
        let use_live = w.b("live") && live_ok;
        if w.b("live") && base.is_empty() && ["github", "telegram", "discord", "steam"].contains(&kind) {
            notes.warn(tr!(
                "автообновление включено, а адреса сервера нет: пока цифры будут сегодняшние",
                "auto-update is on but there's no server address: the numbers stay as of today"
            ));
        }
        let html = match kind {
            "music" => {
                let Some((h, skin)) = music(&w, notes) else { continue };
                need(&mut css, MUSIC);
                need(&mut css, skin_css(skin));
                h
            }
            "github" if d["login"].is_string() => {
                let url = format!("https://github.com/{}", ds("login"));
                if use_live {
                    live(ds("login"), &url)
                } else {
                    let mut h = format!("<div class=\"rw\">{}<div class=\"gr\"><b>{}</b><div class=\"sm\">@{} · GitHub</div></div></div>", pic(ds("avatar")), a(&url, "", &esc(ds("name"))), esc(ds("login")));
                    if !ds("bio").is_empty() {
                        h += &format!("<div>{}</div>", esc(ds("bio")));
                    }
                    let dd = days(d);
                    if w.b("heat") && !dd.is_empty() {
                        css.push(format!(".gh{i}{{height:0;padding-bottom:13.2%;margin-top:9px;background:{} 0 0/100% auto no-repeat}}\n", art::uri(&art::heat(&dd, ac, tx))));
                        h += &format!("<div class=\"gh{i}\"></div>");
                    }
                    h += &tf!("<div class=\"nu\"><span><b>{}</b> репозиториев</span><span><b>{}</b> звёзд</span><span><b>{}</b> подписчиков</span></div>", "<div class=\"nu\"><span><b>{}</b> repos</span><span><b>{}</b> stars</span><span><b>{}</b> followers</span></div>", num(&d["repos"]), num(&d["stars"]), num(&d["followers"]));
                    let n = w.n("count", 0, 6, 3) as usize;
                    for r in d["top"].as_array().into_iter().flatten().take(n) {
                        let g = |k: &str| r[k].as_str().unwrap_or("");
                        need(&mut css, ".sw .rp{margin-top:7px;padding-top:7px;border-top:1px dashed var(--bc)}\n");
                        h += &format!(
                            "<div class=\"rp\">{} <span class=\"sm\">★ {} {}</span><div class=\"sm\">{}</div></div>",
                            a(g("url"), "", &esc(g("name"))),
                            num(&r["stars"]),
                            esc(g("lang")),
                            esc(g("about"))
                        );
                    }
                    format!("<div class=\"sw\">{title}{h}</div>")
                }
            }
            "telegram" if d["name"].is_string() => {
                let url = format!("https://t.me/{}", ds("name"));
                if use_live {
                    live(ds("name"), &url)
                } else {
                    let subs = if ds("subs").is_empty() {
                        String::new()
                    } else {
                        tf!(" · {} подписчиков", " · {} followers", esc(ds("subs")))
                    };
                    let mut h = format!(
                        "<div class=\"rw\">{}<div class=\"gr\"><b>{}</b><div class=\"sm\">@{}{subs}</div></div></div>",
                        pic(ds("avatar")),
                        esc(ds("title")),
                        esc(ds("name"))
                    );
                    if w.b("post") && !ds("post").is_empty() {
                        need(&mut css, ".sw .ps{margin-top:9px;padding:8px 11px;border-left:3px solid var(--ac);background:var(--c1)}\n");
                        h += &format!("<div class=\"ps\">{}</div>", esc(ds("post")));
                    } else if !ds("about").is_empty() {
                        h += &format!("<div>{}</div>", esc(ds("about")));
                    }
                    format!(
                        "<div class=\"sw\">{title}{h}{}</div>",
                        a(&url, "bt", tr!("открыть в telegram", "open in telegram"))
                    )
                }
            }
            "discord" if d["code"].is_string() => {
                let url = format!("https://discord.gg/{}", ds("code"));
                if use_live {
                    live(ds("code"), &url)
                } else {
                    tf!("<div class=\"sw\">{title}<div class=\"rw\">{}<div class=\"gr\"><b>{}</b><div class=\"sm\">{}</div><div class=\"nu\"><span><b>{}</b> в сети</span><span><b>{}</b> участников</span></div></div></div>{}</div>", "<div class=\"sw\">{title}<div class=\"rw\">{}<div class=\"gr\"><b>{}</b><div class=\"sm\">{}</div><div class=\"nu\"><span><b>{}</b> online</span><span><b>{}</b> members</span></div></div></div>{}</div>", pic(ds("avatar")), esc(ds("title")), esc(ds("about")), num(&d["online"]), num(&d["members"]), a(&url, "bt", tr!("залететь на сервер", "join the server")))
                }
            }
            "steam" if d["user"].is_string() => {
                if use_live {
                    live(ds("user"), ds("url"))
                } else {
                    let mut h = format!(
                        "<div class=\"rw\">{}<div class=\"gr\"><b>{}</b><div class=\"sm\">Steam · {}</div></div></div>",
                        pic(ds("avatar")),
                        a(ds("url"), "", &esc(ds("title"))),
                        esc(ds("state"))
                    );
                    for g in d["games"].as_array().into_iter().flatten().take(3) {
                        let s = |k: &str| g[k].as_str().unwrap_or("");
                        h += &tf!(
                            "<div class=\"nu\">{} <span class=\"sm\">{} ч</span></div>",
                            "<div class=\"nu\">{} <span class=\"sm\">{} h</span></div>",
                            a(s("url"), "", &esc(s("name"))),
                            esc(s("hours"))
                        );
                    }
                    format!("<div class=\"sw\">{title}{h}</div>")
                }
            }
            "lastfm" if d["user"].is_string() => {
                need(&mut css, ".fm img{display:block;width:100%;height:auto}\n");
                let src = format!("{}?user={}&count={}&width=460&radius=0&bg_color={}&text_color={}&artist_color={}&meta_color={}&accent_color={}", fetch::LASTFM, ds("user"), w.n("count", 1, 10, 3), &panel[1..], &tx[1..], &tx[1..], &tx[1..], &ac[1..]);
                format!(
                    "<div class=\"sw fm\">{title}{}</div>",
                    a(
                        &format!("https://www.last.fm/user/{}", ds("user")),
                        "",
                        &format!("<img alt=\"last.fm\" src=\"{}\">", esc(&src))
                    )
                )
            }
            "anime" if d["user"].is_string() => {
                need(&mut css, ".an .al{display:flex;flex-wrap:wrap;gap:8px;margin-top:9px}\n.an .al a{width:calc(33.3% - 6px);font-size:90%;overflow:hidden}\n.an .al img{display:block;width:100%!important;height:auto;aspect-ratio:2/3;object-fit:cover;border-radius:calc(var(--rd)/2)}\n");
                let show = if w.s("show") == "now" { "now" } else { "fav" };
                let list: String = d[show]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .take(w.n("count", 0, 12, 6) as usize)
                    .filter_map(|x| {
                        let x = V(x);
                        Some(a(
                            x.s("href"),
                            "",
                            &format!(
                                "<img alt=\"\" src=\"{}\"><span>{}</span>",
                                esc(&img_url(x.s("url"))?),
                                esc(x.s("label"))
                            ),
                        ))
                    })
                    .collect();
                if list.is_empty() && w.n("count", 0, 12, 6) > 0 {
                    notes.warn(if show == "now" {
                        tr!(
                            "аниме: в «смотрю» пусто, выбери «любимое»",
                            "anime: nothing in \"watching\", pick \"favorites\""
                        )
                    } else {
                        tr!(
                            "аниме: в любимом пусто, выбери «смотрю сейчас»",
                            "anime: no favorites there, pick \"watching now\""
                        )
                    });
                }
                let list = if list.is_empty() { list } else { format!("<div class=\"al\">{list}</div>") };
                let head = format!(
                    "<div class=\"rw\">{}<div class=\"gr\"><b>{}</b><div class=\"sm\">{}</div>",
                    pic(ds("avatar")),
                    a(ds("url"), "", &esc(ds("user"))),
                    esc(ds("site"))
                );
                tf!("<div class=\"sw an {show}\">{title}{head}<div class=\"sm\">просмотрено: {}</div></div></div>{list}</div>", "<div class=\"sw an {show}\">{title}{head}<div class=\"sm\">watched: {}</div></div></div>{list}</div>", num(&d["done"]))
            }
            "presence" if d["id"].is_string() => {
                need(&mut css, ".pr img{display:block;width:100%;height:auto}\n");
                // lanyard draws the card itself and keeps it live, we only pass the colors
                let dark = art::rgb(panel).map_or(true, |(r, g, b)| (r as u32 * 3 + g as u32 * 6 + b as u32) < 1280);
                let src = format!(
                    "https://lanyard.cnrad.dev/api/{}?theme={}&bg={}&borderRadius=0px&animated=false&hideDiscrim=true&idleMessage=chilling",
                    ds("id"),
                    if dark { "dark" } else { "light" },
                    &panel[1..]
                );
                format!(
                    "<div class=\"sw pr\">{title}{}</div>",
                    a(
                        &format!("https://discord.com/users/{}", ds("id")),
                        "",
                        &format!("<img alt=\"discord\" src=\"{}\">", esc(&src))
                    )
                )
            }
            "films" if d["user"].is_string() => {
                need(&mut css, ".lb .al{display:flex;flex-wrap:wrap;gap:8px;margin-top:9px}\n.lb .al a{width:calc(25% - 6px);font-size:85%;overflow:hidden}\n.lb .al img{display:block;width:100%!important;height:auto;aspect-ratio:2/3;object-fit:cover;border-radius:calc(var(--rd)/2)}\n.lb .al i{display:block;font-style:normal;color:var(--at)}\n");
                let list: String = d["items"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .take(w.n("count", 1, 12, 4) as usize)
                    .filter_map(|x| {
                        let x = V(x);
                        let st = x.0["stars"].as_f64().unwrap_or(0.0);
                        let stars = if st > 0.0 {
                            "★".repeat(st as usize) + if st.fract() > 0.0 { "½" } else { "" }
                        } else {
                            String::new()
                        };
                        Some(a(
                            x.s("href"),
                            "",
                            &format!(
                                "<img alt=\"\" src=\"{}\"><span>{}</span><i>{stars}</i>",
                                esc(&img_url(x.s("url"))?),
                                esc(x.s("label"))
                            ),
                        ))
                    })
                    .collect();
                if list.is_empty() {
                    notes.warn(tr!("letterboxd: в дневнике пока пусто", "letterboxd: the diary is empty for now"));
                    continue;
                }
                tf!(
                    "<div class=\"sw lb\">{title}<div class=\"sm\">недавно смотрел · {}</div><div class=\"al\">{list}</div></div>",
                    "<div class=\"sw lb\">{title}<div class=\"sm\">recently watched · {}</div><div class=\"al\">{list}</div></div>",
                    a(ds("url"), "", "letterboxd")
                )
            }
            "bluesky" if d["handle"].is_string() => {
                let url = format!("https://bsky.app/profile/{}", ds("handle"));
                let mut h = tf!(
                    "<div class=\"rw\">{}<div class=\"gr\"><b>{}</b><div class=\"sm\">@{} · Bluesky</div><div class=\"nu\"><span><b>{}</b> подписчиков</span><span><b>{}</b> постов</span></div></div></div>",
                    "<div class=\"rw\">{}<div class=\"gr\"><b>{}</b><div class=\"sm\">@{} · Bluesky</div><div class=\"nu\"><span><b>{}</b> followers</span><span><b>{}</b> posts</span></div></div></div>",
                    pic(ds("avatar")),
                    esc(ds("title")),
                    esc(ds("handle")),
                    num(&d["followers"]),
                    num(&d["posts"])
                );
                if w.b("post") && !ds("post").is_empty() {
                    need(&mut css, ".sw .ps{margin-top:9px;padding:8px 11px;border-left:3px solid var(--ac);background:var(--c1)}\n");
                    h += &format!("<div class=\"ps\">{}</div>", esc(ds("post")));
                } else if !ds("about").is_empty() {
                    h += &format!("<div>{}</div>", esc(ds("about")));
                }
                format!(
                    "<div class=\"sw\">{title}{h}{}</div>",
                    a(&url, "bt", tr!("открыть в bluesky", "open in bluesky"))
                )
            }
            "chess" if d["user"].is_string() => {
                let r = |k: &str| d[k].as_i64().map_or("—".to_string(), |n| n.to_string());
                tf!(
                    "<div class=\"sw\">{title}<div class=\"rw\">{}<div class=\"gr\"><b>{}</b><div class=\"sm\">{} · шахматы</div><div class=\"nu\"><span><b>{}</b> пуля</span><span><b>{}</b> блиц</span><span><b>{}</b> рапид</span></div></div></div></div>",
                    "<div class=\"sw\">{title}<div class=\"rw\">{}<div class=\"gr\"><b>{}</b><div class=\"sm\">{} · chess</div><div class=\"nu\"><span><b>{}</b> bullet</span><span><b>{}</b> blitz</span><span><b>{}</b> rapid</span></div></div></div></div>",
                    pic(ds("avatar")),
                    a(ds("url"), "", &esc(ds("user"))),
                    esc(ds("site")),
                    r("bullet"),
                    r("blitz"),
                    r("rapid")
                )
            }
            "minecraft" if d["name"].is_string() => {
                need(&mut css, ".mc{text-align:center}\n.mc img{display:inline-block;width:auto;height:160px;image-rendering:pixelated}\n.mc b{display:block;margin-top:6px;font-family:var(--fh)}\n");
                // the skin is drawn live, change it in the game and the profile follows
                format!(
                    "<div class=\"sw mc\">{title}{}<b>{}</b></div>",
                    a(
                        &format!("https://namemc.com/profile/{}", ds("name")),
                        "",
                        &format!("<img alt=\"\" src=\"https://mc-heads.net/body/{}/160\">", esc(ds("uuid")))
                    ),
                    esc(ds("name"))
                )
            }
            "date" => {
                let Some((day, at)) = date(w.s("date")) else {
                    notes.warn(tr!("отсчёт: выбери дату", "countdown: pick a date"));
                    continue;
                };
                need(&mut css, ".dt{text-align:center}\n.dt b{display:block;font:700 150% var(--fh);color:var(--at)}\n.dt img{display:inline-block;width:auto;height:26px;margin-top:8px}\n");
                format!("<div class=\"sw dt\">{title}<b>{day}</b><img alt=\"\" src=\"https://img.shields.io/date/{at}?label=&amp;style=flat-square&amp;color={}\"></div>", &ac[1..])
            }
            "github" | "telegram" | "discord" | "steam" | "lastfm" | "anime" | "presence" | "films" | "bluesky"
            | "chess" | "minecraft" => {
                if !w.s("q").is_empty() {
                    notes.warn(tr!(
                        "одна карточка пустая: впиши в неё ник или ссылку",
                        "one card is empty: give it a nick or a link"
                    ));
                }
                continue;
            }
            "tpl" => {
                for f in d["fonts"]
                    .as_array()
                    .filter(|_| w.b("fonts"))
                    .into_iter()
                    .flatten()
                    .filter_map(|f| f.as_str())
                    .take(3)
                {
                    if let Ok(x) = fetch::font(f) {
                        need(&mut css, &x[1..]);
                    }
                }
                let c = collect::fill(d, &w.0["values"], "css").replace("</", "");
                css.push(format!("{c}\n"));
                let h = collect::fill(d, &w.0["values"], "html");
                if h.is_empty() {
                    continue;
                }
                h
            }
            "links" => {
                need(&mut css, ".lk{display:flex;flex-wrap:wrap;gap:7px}\n.lk a{display:inline-flex;align-items:center;gap:7px;padding:5px 12px;border-radius:99px;background:var(--c2);border:1px solid var(--bc);font-weight:700;transition:transform .2s}\n.lk a:hover{transform:translateY(-2px)}\n.lk img{width:17px;height:17px}\n");
                let col = t.c("link", ac);
                let mut h = String::new();
                for l in w.list("items").iter().take(20) {
                    let l = V(l);
                    let Some(u) = link_url(l.s("url")) else { continue };
                    let icon = l.s("icon").to_lowercase();
                    let icon = if !icon.is_empty() && icon.chars().all(|c| c.is_ascii_alphanumeric()) {
                        format!("<img alt=\"\" src=\"https://cdn.simpleicons.org/{icon}/{}\">", &col[1..])
                    } else {
                        String::new()
                    };
                    h += &a(
                        &u,
                        "",
                        &format!(
                            "{icon}{}",
                            esc(&cut(if l.s("label").is_empty() { l.s("url") } else { l.s("label") }, 40))
                        ),
                    );
                }
                if h.is_empty() {
                    continue;
                }
                format!("<div class=\"sw\">{title}<div class=\"lk\">{h}</div></div>")
            }
            "shelf" => {
                need(&mut css, SHELF);
                let h: String = w
                    .list("items")
                    .iter()
                    .take(12)
                    .filter_map(|x| {
                        let x = V(x);
                        let u = img_url(x.s("url"))?;
                        Some(a(
                            if x.s("href").is_empty() { &u } else { x.s("href") },
                            "",
                            &format!("<img alt=\"\" src=\"{}\"><span>{}</span>", esc(&u), esc(&cut(x.s("label"), 50))),
                        ))
                    })
                    .collect();
                if h.is_empty() {
                    continue;
                }
                format!("{title}<div class=\"sw shelf\">{h}</div>")
            }
            "gallery" => {
                need(&mut css, ".gl{display:flex;gap:8px;overflow-x:auto;scroll-snap-type:x mandatory}\n.gl img{height:170px!important;width:auto;max-width:none!important;border-radius:calc(var(--rd)/2);scroll-snap-align:start;flex:none}\n");
                let h: String = w
                    .list("items")
                    .iter()
                    .take(16)
                    .filter_map(|x| img_url(V(x).s("url")))
                    .map(|u| a(&u, "", &format!("<img alt=\"\" src=\"{}\">", esc(&u))))
                    .collect();
                if h.is_empty() {
                    continue;
                }
                format!("<div class=\"sw\">{title}<div class=\"gl\">{h}</div></div>")
            }
            "bars" => {
                need(&mut css, ".br{margin-top:7px}\n.br div{height:10px;border-radius:9px;background:var(--c2);overflow:hidden}\n.br i{display:block;height:100%;border-radius:9px;background:linear-gradient(90deg,var(--ac),var(--a2))}\n.br b{float:right;color:var(--at)}\n");
                let h: String = w
                    .list("items")
                    .iter()
                    .take(12)
                    .map(|x| {
                        let x = V(x);
                        let n = x.n("value", 0, 100, 50);
                        format!(
                            "<div class=\"br\"><span>{}</span><b>{n}%</b><div><i style=\"width:{n}%\"></i></div></div>",
                            esc(&cut(x.s("label"), 40))
                        )
                    })
                    .collect();
                format!("<div class=\"sw\">{title}{h}</div>")
            }
            "blink" => {
                need(&mut css, ".bk{display:flex;flex-wrap:wrap;gap:6px;align-items:center}\n.bk .st{width:100%;margin:0}\n.bk span{padding:2px 10px;border:2px dashed var(--ac);background:var(--a2);color:var(--ht);font:700 11px/15px var(--fh);animation:s-swap 1s steps(1) infinite}\n.bk span:nth-of-type(2n){background:var(--ac);border-color:var(--a2);animation-delay:-.5s}\n.bk.mark span{padding:9px 12px;border:5px dotted var(--ht);background-clip:padding-box;animation:none}\n.bk img{display:block;width:auto!important;max-width:150px;height:auto;max-height:60px;image-rendering:pixelated}\n");
                let h: String = w
                    .list("items")
                    .iter()
                    .take(20)
                    .filter_map(|x| {
                        let x = V(x);
                        match x.s("url") {
                            "" if x.s("label").trim().is_empty() => None,
                            "" => Some(format!("<span>{}</span>", esc(&cut(x.s("label"), 40)))),
                            u => img_url(u)
                                .map(|u| format!("<img alt=\"{}\" src=\"{}\">", esc(&cut(x.s("label"), 40)), esc(&u))),
                        }
                    })
                    .collect();
                if h.is_empty() {
                    continue;
                }
                format!("<div class=\"sw bk{}\">{title}{h}</div>", if w.s("look") == "mark" { " mark" } else { "" })
            }
            "tags" => {
                need(&mut css, ".tg span{display:inline-block;margin:3px 5px 3px 0;padding:3px 10px;border-radius:99px;border:1px solid var(--ac);background:var(--c2)}\n");
                let h: String = w
                    .s("text")
                    .split([',', '\n'])
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .take(40)
                    .map(|s| format!("<span>{}</span>", esc(&cut(s, 40))))
                    .collect();
                format!("<div class=\"sw tg\">{title}{h}</div>")
            }
            "quote" => {
                need(&mut css, ".qt{font-style:italic;font-size:115%;padding-left:46px}\n.qt::before{content:\"“\";position:absolute;left:10px;top:-4px;font:64px Georgia,serif;color:var(--at)}\n");
                format!("<div class=\"sw qt\">{}<div class=\"sm\">{}</div></div>", esc(w.s("text")), esc(w.s("title")))
            }
            "marquee" => {
                need(&mut css, ".mq{padding:6px 0;font-weight:700;color:var(--at)}\n");
                format!(
                    "<div class=\"sw mq\"><marquee scrollamount=\"{}\">{}</marquee></div>",
                    w.n("speed", 1, 20, 5),
                    esc(&w.s("text").replace('\n', "   "))
                )
            }
            "spoiler" => {
                need(&mut css, ".sp summary{cursor:pointer;font-weight:700;color:var(--at)}\n.sp[open] summary{margin-bottom:7px}\n");
                format!(
                    "<details class=\"sw sp\"><summary>{}</summary>{}</details>",
                    esc(if w.s("title").is_empty() { tr!("открыть", "open") } else { w.s("title") }),
                    esc(w.s("text"))
                )
            }
            "html" => {
                let h = w.s("text");
                let low = h.to_lowercase();
                for bad in [
                    "<script", "<form", "<input", "<svg", "<video", "<audio", "<button", "<object", "<embed",
                    "onclick=",
                ] {
                    if low.contains(bad) {
                        notes.warn(tf!(
                            "в твоём html есть «{}», сайт такое вырезает",
                            "your html has \"{}\", the site cuts that out",
                            bad.trim_start_matches('<')
                        ));
                    }
                }
                h.to_string()
            }
            _ => {
                if w.s("text").is_empty() && title.is_empty() {
                    continue;
                }
                let body = esc(w.s("text"));
                if w.b("plain") {
                    format!("{title}<div>{body}</div>")
                } else {
                    format!("<div class=\"sw\">{title}{body}</div>")
                }
            }
        };
        if html.contains("class=\"sw") {
            need(&mut css, BASE);
        }
        // spaceten web desktop asks for marks while you edit right on the page: that's how a click finds its widget.
        // they never go up to the profile
        let html = if t.b("__mark") { format!("<div class=\"stw stw-{i}\">{html}</div>") } else { html };
        let slot = match w.s("slot") {
            "meet" => &mut o.meet,
            "code" => &mut o.code,
            _ => &mut o.about,
        };
        if !slot.is_empty() {
            slot.push('\n');
        }
        slot.push_str(&html);
    }
    // general rules go first, otherwise they override the player looks
    css.sort_by_key(|c| {
        if c == BASE {
            0
        } else if c == MUSIC {
            1
        } else {
            2
        }
    });
    o.css = css.concat();
    if t.b("__mark") {
        o.css += ".stw{display:contents}
";
    }
    if o.css.contains("class=\"st\"")
        || (!o.css.contains(BASE) && (o.about.contains("class=\"st\"") || o.meet.contains("class=\"st\"")))
    {
        o.css += ".st{font:700 110% var(--fh);margin:8px 0;color:var(--at)}\n";
    }
    o
}

pub fn live_card(kind: &str, id: &str) -> Result<Card<'static>, String> {
    let s = |d: &Value, k: &str| d[k].as_str().unwrap_or("").to_string();
    let img = |d: &Value| fetch::inline_image(d["avatar"].as_str().unwrap_or(""));
    Ok(match kind {
        "github" => {
            let d = fetch::github(id)?;
            Card {
                tag: "GitHub",
                title: s(&d, "name"),
                sub: format!("@{}", s(&d, "login")),
                text: s(&d, "bio"),
                stats: vec![
                    (num(&d["repos"]), tr!("репозиториев", "repos").into()),
                    (num(&d["stars"]), tr!("звёзд", "stars").into()),
                    (num(&d["followers"]), tr!("подписчиков", "followers").into()),
                ],
                avatar: img(&d),
                days: days(&d),
            }
        }
        "telegram" => {
            let d = fetch::telegram(id)?;
            let text = if s(&d, "post").is_empty() { s(&d, "about") } else { s(&d, "post") };
            let stats = if s(&d, "subs").is_empty() {
                vec![]
            } else {
                vec![(s(&d, "subs"), tr!("подписчиков", "followers").into())]
            };
            Card {
                tag: "Telegram",
                title: s(&d, "title"),
                sub: format!("@{}", s(&d, "name")),
                text,
                stats,
                avatar: img(&d),
                days: vec![],
            }
        }
        "discord" => {
            let d = fetch::discord(id)?;
            Card {
                tag: "Discord",
                title: s(&d, "title"),
                sub: String::new(),
                text: s(&d, "about"),
                stats: vec![
                    (num(&d["online"]), tr!("в сети", "online").into()),
                    (num(&d["members"]), tr!("участников", "members").into()),
                ],
                avatar: img(&d),
                days: vec![],
            }
        }
        "steam" => {
            let d = fetch::steam(id)?;
            let g: Vec<String> = d["games"].as_array().into_iter().flatten().map(|g| s(g, "name")).collect();
            Card {
                tag: "Steam",
                title: s(&d, "title"),
                sub: s(&d, "state"),
                text: g.join(" · "),
                stats: vec![],
                avatar: img(&d),
                days: vec![],
            }
        }
        _ => return Err(tr!("нет такой карточки", "no such card").into()),
    })
}
