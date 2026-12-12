//! open data for the cards: music, github, telegram, discord, steam, fonts.
//! no keys, no logins, all addresses are hardcoded.

use crate::art::cut;
use base64::Engine;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::Read;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0 Safari/537.36";
/// other addresses can only be set at build time, that's how we test login, upload and updates on a copy
pub const SITE: &str = match option_env!("SPACETEN_SITE") {
    Some(s) => s,
    None => "https://144.31.192.138",
};
const RELEASE: &str = match option_env!("SPACETEN_RELEASE") {
    Some(s) => s,
    None => "https://api.github.com/repos/fucksynth/spaceten-studio/releases/latest",
};
#[cfg(feature = "window")]
const FILES: &str = match option_env!("SPACETEN_FILES") {
    Some(s) => s,
    None => "https://github.com/fucksynth/spaceten-studio/releases/download/",
};
pub const LASTFM: &str = "https://lastfm-recently-played.jeffreyca.workers.dev/svg";
type R<T> = Result<T, String>;

fn agent() -> &'static ureq::Agent {
    static A: OnceLock<ureq::Agent> = OnceLock::new();
    A.get_or_init(|| {
        let tls = native_tls::TlsConnector::new().expect("TLS");
        ureq::AgentBuilder::new().tls_connector(Arc::new(tls)).timeout(Duration::from_secs(15)).user_agent(UA).build()
    })
}

/// asks the site through someone else: path in, body or http status out (0 means no connection).
/// none means they can't right now, then we go ourselves
pub type Pull = fn(&str) -> Option<Result<Vec<u8>, u16>>;
static PULL: OnceLock<Pull> = OnceLock::new();

/// spaceten web desktop already has the site open, with your login, your proxy and a browser that trusts the site.
/// so the site's api goes through it: closed profiles of your friends open, and nothing depends on windows certificates
pub fn set_pull(f: Pull) {
    let _ = PULL.set(f);
}

fn fail(code: u16) -> String {
    match code {
        0 => tr!("до сервиса не достучаться, проверь инет", "can't reach the service, check your internet").to_string(),
        404 => tr!("ничего не нашлось", "nothing found").to_string(),
        403 | 429 => {
            tr!("сервис просит притормозить, попробуй чуть позже", "the service says slow down, try a bit later")
                .to_string()
        }
        c => tf!("сервис выдал ошибку {c}", "the service threw error {c}"),
    }
}

fn bytes(url: &str, max: u64) -> R<(String, Vec<u8>)> {
    if let (Some(f), Some(path)) =
        (PULL.get(), url.strip_prefix(SITE).filter(|p| p.starts_with("/api/v1/") && !p.starts_with("/api/v1/media/")))
    {
        if let Some(r) = f(path) {
            return r.map(|b| ("application/json".into(), b)).map_err(fail);
        }
    }
    let mut q = agent().get(url).set("Accept-Language", "en,ru;q=0.8");
    // github only gives the activity graph to this kind of request, and telegram changes its answer because of it
    if url.starts_with("https://github.com/") {
        q = q.set("X-Requested-With", "XMLHttpRequest");
    }
    // chess.com's shield blocks a browser name coming from something that isn't a browser, an honest name goes through
    if url.starts_with("https://api.chess.com/") {
        q = q.set("User-Agent", concat!("spaceten-studio/", env!("CARGO_PKG_VERSION")));
    }
    let r = q.call().map_err(|e| match e {
        ureq::Error::Status(c, _) => fail(c),
        ureq::Error::Transport(_) => fail(0),
    })?;
    let ct = r.content_type().to_string();
    let mut v = vec![];
    r.into_reader()
        .take(max)
        .read_to_end(&mut v)
        .map_err(|_| tr!("связь оборвалась", "connection dropped").to_string())?;
    Ok((ct, v))
}

fn text(url: &str) -> R<String> {
    Ok(String::from_utf8_lossy(&bytes(url, 4_000_000)?.1).into_owned())
}

pub fn get_json(url: &str) -> R<Value> {
    serde_json::from_str(&text(url)?)
        .map_err(|_| tr!("сервис ответил чем-то странным", "the service replied with something weird").to_string())
}

/// the whole picture inside a string, live cards need that
pub fn inline_image(url: &str) -> Option<String> {
    if !url.starts_with("https://") {
        return None;
    }
    let (ct, b) = bytes(url, 600_000).ok()?;
    ct.starts_with("image/")
        .then(|| format!("data:{ct};base64,{}", base64::engine::general_purpose::STANDARD.encode(b)))
}

pub fn cached(key: &str, secs: u64, f: impl FnOnce() -> R<Value>) -> R<Value> {
    // failures are remembered too, for a minute: a dead service shouldn't make every edit wait for its timeout
    static C: OnceLock<Mutex<HashMap<String, (Instant, R<Value>)>>> = OnceLock::new();
    let c = C.get_or_init(Default::default);
    if let Some((t, v)) = c.lock().unwrap().get(key) {
        if t.elapsed().as_secs() < if v.is_ok() { secs } else { secs.min(60) } {
            return v.clone();
        }
    }
    let v = f();
    let mut m = c.lock().unwrap();
    if m.len() > 400 {
        m.clear();
    }
    m.insert(key.to_string(), (Instant::now(), v.clone()));
    v
}

fn between<'a>(s: &'a str, a: &str, b: &str) -> Option<&'a str> {
    let i = s.find(a)? + a.len();
    let j = s[i..].find(b)? + i;
    Some(&s[i..j])
}

fn plain(html: &str) -> String {
    let html = html.replace("<br/>", " ").replace("<br>", " ");
    let mut o = String::new();
    let mut tag = false;
    for c in html.chars() {
        match c {
            '<' => tag = true,
            '>' => tag = false,
            c if !tag => o.push(c),
            _ => {}
        }
    }
    let o = o
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#33;", "!")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&");
    o.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// last piece of the link or the nick itself, allowed characters only
pub fn handle(s: &str, extra: &str) -> R<String> {
    let s = s.trim().trim_end_matches('/');
    let s = s.split(['?', '#']).next().unwrap_or("");
    let h = s.rsplit('/').next().unwrap_or("").trim_start_matches('@');
    if h.is_empty() || h.len() > 64 || !h.chars().all(|c| c.is_ascii_alphanumeric() || extra.contains(c)) {
        return Err(tr!("проверь ник или ссылку", "check the nick or the link").into());
    }
    Ok(h.to_string())
}

pub fn github(user: &str) -> R<Value> {
    let u = handle(user, "-")?;
    cached(&format!("gh:{u}"), 900, || {
        let p = get_json(&format!("https://api.github.com/users/{u}"))?;
        let repos =
            get_json(&format!("https://api.github.com/users/{u}/repos?per_page=100&sort=pushed")).unwrap_or(json!([]));
        let mut list: Vec<&Value> =
            repos.as_array().map(|a| a.iter().filter(|r| r["fork"] != json!(true)).collect()).unwrap_or_default();
        let stars: i64 = list.iter().filter_map(|r| r["stargazers_count"].as_i64()).sum();
        let mut langs: HashMap<&str, i64> = HashMap::new();
        for r in &list {
            if let Some(l) = r["language"].as_str() {
                *langs.entry(l).or_default() += 1;
            }
        }
        let mut langs: Vec<_> = langs.into_iter().collect();
        langs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        list.sort_by_key(|r| -r["stargazers_count"].as_i64().unwrap_or(0));
        let top: Vec<Value> = list.iter().take(6).map(|r| json!({"name": r["name"], "url": r["html_url"], "stars": r["stargazers_count"], "lang": r["language"], "about": cut(r["description"].as_str().unwrap_or(""), 70)})).collect();
        let mut days = vec![];
        if let Ok(h) = text(&format!("https://github.com/users/{u}/contributions")) {
            for part in h.split("contribution-day-component-").skip(1) {
                let id = part.split('"').next().unwrap_or("");
                let mut n = id.split('-').filter_map(|x| x.parse::<u8>().ok());
                if let (Some(r), Some(c), Some(l)) =
                    (n.next(), n.next(), between(part, "data-level=\"", "\"").and_then(|x| x.parse::<u8>().ok()))
                {
                    if r < 7 && c < 54 && part.find("data-level").is_some_and(|i| i < 60) {
                        days.push(json!([r, c, l.min(4)]));
                    }
                }
            }
        }
        Ok(json!({
            "login": p["login"], "name": p["name"].as_str().filter(|s| !s.is_empty()).unwrap_or(p["login"].as_str().unwrap_or(&u)),
            "bio": cut(p["bio"].as_str().unwrap_or(""), 140), "avatar": p["avatar_url"],
            "repos": p["public_repos"], "followers": p["followers"], "stars": stars,
            "langs": langs.iter().take(5).map(|(l, n)| json!([l, n])).collect::<Vec<_>>(), "top": top, "days": days
        }))
    })
}

pub fn telegram(chan: &str) -> R<Value> {
    let u = handle(chan, "_")?;
    cached(&format!("tg:{u}"), 600, || {
        let h = text(&format!("https://t.me/s/{u}"))?;
        // private chats and closed channels have no feed, so take the regular page
        let feed = h.contains("tgme_channel_info");
        let h2 = if feed { String::new() } else { text(&format!("https://t.me/{u}"))? };
        let src = if feed { &h } else { &h2 };
        let title = between(src, "og:title\" content=\"", "\"").map(plain).unwrap_or_default();
        if title.is_empty() || title.starts_with("Telegram: Contact") || title.starts_with("Telegram: View") {
            return Err(tr!("канала нет или он закрытый", "no such channel, or it's private").into());
        }
        let about = between(src, "og:description\" content=\"", "\"").map(plain).unwrap_or_default();
        let subs = if feed {
            h.split("counter_value\">")
                .skip(1)
                .find(|p| p.split("counter_type\">").nth(1).is_some_and(|t| t.starts_with("subscriber")))
                .and_then(|p| p.split('<').next())
                .unwrap_or("")
                .to_string()
        } else {
            between(src, "tgme_page_extra\">", "<")
                .unwrap_or("")
                .chars()
                .filter(|c| c.is_ascii_digit() || *c == ' ')
                .collect::<String>()
                .trim()
                .to_string()
        };
        let post = h
            .rsplit("tgme_widget_message_wrap")
            .find_map(|p| between(p, "js-message_text\" dir=\"auto\">", "</div>").map(plain))
            .filter(|s| !s.is_empty())
            .unwrap_or_default();
        Ok(
            json!({"name": u, "title": title, "about": cut(&about, 160), "subs": subs, "post": cut(&post, 200), "avatar": format!("https://t.me/i/userpic/320/{u}.jpg")}),
        )
    })
}

pub fn discord(code: &str) -> R<Value> {
    let c = handle(code, "-_")?;
    cached(&format!("dc:{c}"), 600, || {
        let d = get_json(&format!("https://discord.com/api/v10/invites/{c}?with_counts=true"))?;
        let g = &d["guild"];
        let name = g["name"].as_str().ok_or(tr!("это инвайт не на сервер", "this invite isn't for a server"))?;
        let icon = match (g["id"].as_str(), g["icon"].as_str()) {
            (Some(i), Some(h)) => format!("https://cdn.discordapp.com/icons/{i}/{h}.png?size=128"),
            _ => String::new(),
        };
        Ok(
            json!({"code": c, "title": name, "about": cut(g["description"].as_str().unwrap_or(""), 140), "online": d["approximate_presence_count"], "members": d["approximate_member_count"], "avatar": icon}),
        )
    })
}

pub fn steam(user: &str) -> R<Value> {
    let u = handle(user, "-_")?;
    cached(&format!("st:{u}"), 600, || {
        let kind = if u.len() == 17 && u.bytes().all(|b| b.is_ascii_digit()) { "profiles" } else { "id" };
        let x = text(&format!("https://steamcommunity.com/{kind}/{u}?xml=1"))?;
        let tag = |t: &str, s: &str| {
            between(s, &format!("<{t}><![CDATA["), "]]>")
                .or_else(|| between(s, &format!("<{t}>"), "<"))
                .unwrap_or("")
                .to_string()
        };
        let name = tag("steamID", &x);
        if name.is_empty() {
            return Err(tr!("такого профиля нет", "no such profile").into());
        }
        let games: Vec<Value> = x.split("<mostPlayedGame>").skip(1).take(3).map(|g| json!({"name": tag("gameName", g), "url": tag("gameLink", g).replacen("http://", "https://", 1), "icon": tag("gameLogo", g).replacen("http://", "https://", 1), "hours": tag("hoursOnRecord", g)})).collect();
        Ok(
            json!({"user": u, "title": plain(&name), "state": plain(&tag("stateMessage", &x).replace("<br/>", " ")), "avatar": tag("avatarFull", &x).replacen("http://", "https://", 1), "url": format!("https://steamcommunity.com/{kind}/{u}"), "games": games}),
        )
    })
}

/// an open service draws the latest tracks, last.fm won't give them without a key
pub fn lastfm(user: &str) -> R<Value> {
    let u = handle(user, "-_")?;
    cached(&format!("fm:{u}"), 600, || {
        let s = text(&format!("{LASTFM}?user={u}&count=1"))?;
        if !s.contains("<svg") || !s.to_lowercase().contains(&format!("- {}</title>", u.to_lowercase())) {
            return Err(tr!(
                "такого ника на last.fm нет или список закрыт",
                "no such nick on last.fm, or the list is private"
            )
            .into());
        }
        Ok(json!({"user": u}))
    })
}

fn shikimori(u: &str) -> R<Value> {
    const S: &str = "https://shikimori.io";
    let p = get_json(&format!("{S}/api/users/{u}?is_nickname=1"))?;
    let id = p["id"].as_i64().ok_or(tr!("такого профиля нет", "no such profile"))?;
    let one = |a: &Value, img: &str| {
        let name = a["russian"].as_str().filter(|s| !s.is_empty() && !crate::en()).or(a["name"].as_str()).unwrap_or("");
        (img.starts_with("/system/")).then(|| json!({"label": cut(name, 50), "url": format!("{S}{}", img.split('?').next().unwrap_or("")), "href": format!("{S}/animes/{}", a["id"])}))
    };
    let fav = get_json(&format!("{S}/api/users/{id}/favourites")).unwrap_or_default();
    let now = get_json(&format!("{S}/api/users/{id}/anime_rates?limit=12&status=watching")).unwrap_or_default();
    let fav: Vec<Value> = fav["animes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| one(a, &a["image"].as_str()?.replace("/x64/", "/preview/")))
        .take(12)
        .collect();
    let now: Vec<Value> = now
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| one(&r["anime"], r["anime"]["image"]["preview"].as_str()?))
        .take(12)
        .collect();
    let done = p["stats"]["statuses"]["anime"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|s| s["name"] == "completed")
        .map(|s| s["size"].clone())
        .unwrap_or(json!(0));
    Ok(
        json!({"site": "Shikimori", "user": p["nickname"], "url": format!("{S}/{}", p["nickname"].as_str().unwrap_or(u)), "avatar": p["image"]["x160"], "done": done, "fav": fav, "now": now}),
    )
}

fn anilist(u: &str) -> R<Value> {
    let list = "nodes{title{romaji english} siteUrl coverImage{large}}";
    let q = format!("query($n:String){{User(name:$n){{name siteUrl avatar{{large}} statistics{{anime{{statuses{{status count}}}}}} favourites{{anime(perPage:12){{{list}}}}}}} MediaListCollection(userName:$n,type:ANIME,status:CURRENT){{lists{{entries{{media{{title{{romaji english}} siteUrl coverImage{{large}}}}}}}}}}}}");
    let r = agent().post("https://graphql.anilist.co").send_json(json!({"query": q, "variables": {"n": u}})).map_err(
        |e| match e {
            ureq::Error::Status(404, _) => tr!("такого профиля нет", "no such profile").to_string(),
            _ => {
                tr!("anilist не отвечает, попробуй чуть позже", "anilist isn't answering, try a bit later").to_string()
            }
        },
    )?;
    let d: Value = r
        .into_json()
        .map_err(|_| tr!("сервис ответил чем-то странным", "the service replied with something weird").to_string())?;
    let p = &d["data"]["User"];
    let one = |a: &Value| {
        Some(
            json!({"label": cut(a["title"]["english"].as_str().or(a["title"]["romaji"].as_str())?, 50), "url": a["coverImage"]["large"].as_str()?, "href": a["siteUrl"]}),
        )
    };
    let fav: Vec<Value> = p["favourites"]["anime"]["nodes"].as_array().into_iter().flatten().filter_map(one).collect();
    let now: Vec<Value> = d["data"]["MediaListCollection"]["lists"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|l| l["entries"].as_array().into_iter().flatten())
        .filter_map(|e| one(&e["media"]))
        .take(12)
        .collect();
    let done = p["statistics"]["anime"]["statuses"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|s| s["status"] == "COMPLETED")
        .map(|s| s["count"].clone())
        .unwrap_or(json!(0));
    let name = p["name"].as_str().ok_or(tr!("такого профиля нет", "no such profile"))?;
    Ok(
        json!({"site": "AniList", "user": name, "url": format!("https://anilist.co/user/{name}"), "avatar": p["avatar"]["large"], "done": done, "fav": fav, "now": now}),
    )
}

/// a link tells us which site it is. with just a nick we try both
pub fn anime(q: &str) -> R<Value> {
    let link = q.to_lowercase();
    let u =
        handle(q.trim().trim_end_matches('/').trim_end_matches("/list/anime").trim_end_matches("/animelist"), "-_.")?;
    cached(&format!("an:{}:{link}", crate::en()), 900, || {
        if link.contains("anilist.co") {
            anilist(&u)
        } else if link.contains("shikimori.") {
            shikimori(&u)
        } else {
            shikimori(&u).or_else(|_| anilist(&u))
        }
    })
}

/// discord status through lanyard: it only knows people who joined its server, so we check that first
pub fn presence(q: &str) -> R<Value> {
    let id = handle(q, "")?;
    if !(17..=20).contains(&id.len()) || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(tr!(
            "нужен id из дискорда: настройки → расширенные → режим разработчика, потом пкм по себе → копировать id",
            "you need your discord id: settings → advanced → developer mode, then right click yourself → copy id"
        )
        .into());
    }
    cached(&format!("ly:{id}"), 300, || {
        let v = get_json(&format!("https://api.lanyard.rest/v1/users/{id}")).map_err(|_| {
            tr!(
                "сначала зайди на сервер lanyard: discord.gg/lanyard",
                "join the lanyard server first: discord.gg/lanyard"
            )
        })?;
        if v["success"] != json!(true) {
            return Err(tr!(
                "сначала зайди на сервер lanyard: discord.gg/lanyard",
                "join the lanyard server first: discord.gg/lanyard"
            )
            .into());
        }
        Ok(json!({"id": id, "name": v["data"]["discord_user"]["username"]}))
    })
}

/// the latest films from the letterboxd feed, it's open for everyone
pub fn films(q: &str) -> R<Value> {
    let u =
        handle(q.trim().trim_end_matches('/').trim_end_matches("/films").trim_end_matches("/rss"), "_")?.to_lowercase();
    cached(&format!("lb:{u}"), 900, || {
        let x = text(&format!("https://letterboxd.com/{u}/rss/"))?;
        if !x.contains("<rss") {
            return Err(tr!("такого профиля на letterboxd нет", "no such profile on letterboxd").into());
        }
        let name = between(&x, "<title>Letterboxd - ", "</title>").map(plain).unwrap_or_else(|| u.clone());
        let items: Vec<Value> = x
            .split("<item>")
            .skip(1)
            .filter(|i| i.contains("<letterboxd:filmTitle>"))
            .filter_map(|i| {
                let t = |k: &str| between(i, &format!("<{k}>"), &format!("</{k}>")).map(plain).unwrap_or_default();
                let img = between(i, "<img src=\"", "\"")?;
                Some(json!({
                    "label": cut(&format!("{} ({})", t("letterboxd:filmTitle"), t("letterboxd:filmYear")), 60),
                    "url": img,
                    "href": t("link"),
                    "stars": t("letterboxd:memberRating").parse::<f64>().unwrap_or(0.0)
                }))
            })
            .take(12)
            .collect();
        Ok(json!({"user": u, "name": name, "url": format!("https://letterboxd.com/{u}/"), "items": items}))
    })
}

/// bluesky has an open api for profiles and posts, no login needed
pub fn bluesky(q: &str) -> R<Value> {
    let h = handle(q, "-.:")?.to_lowercase();
    let h = if h.contains('.') || h.starts_with("did:") { h } else { format!("{h}.bsky.social") };
    cached(&format!("bs:{h}"), 900, || {
        const API: &str = "https://public.api.bsky.app/xrpc";
        let p = get_json(&format!("{API}/app.bsky.actor.getProfile?actor={h}"))
            .map_err(|_| tr!("такого профиля в bluesky нет", "no such profile on bluesky"))?;
        let handle = p["handle"].as_str().ok_or(tr!("такого профиля в bluesky нет", "no such profile on bluesky"))?;
        let feed = get_json(&format!("{API}/app.bsky.feed.getAuthorFeed?actor={h}&limit=10&filter=posts_no_replies"))
            .unwrap_or_default();
        let post = feed["feed"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|i| i["reason"].is_null())
            .find_map(|i| i["post"]["record"]["text"].as_str().filter(|s| !s.trim().is_empty()))
            .unwrap_or("");
        Ok(json!({
            "handle": handle,
            "title": cut(p["displayName"].as_str().filter(|s| !s.is_empty()).unwrap_or(handle), 60),
            "about": cut(p["description"].as_str().unwrap_or(""), 200),
            "avatar": p["avatar"],
            "followers": p["followersCount"],
            "posts": p["postsCount"],
            "post": cut(post, 280)
        }))
    })
}

/// ratings from chess.com or lichess. with just a nick we try chess.com first
pub fn chess(q: &str) -> R<Value> {
    let link = q.to_lowercase();
    let u = handle(q, "-_")?;
    let lichess = || -> R<Value> {
        let p = get_json(&format!("https://lichess.org/api/user/{u}"))?;
        let r = |k: &str| p["perfs"][k]["rating"].clone();
        Ok(
            json!({"site": "lichess", "user": p["username"].as_str().unwrap_or(&u), "url": format!("https://lichess.org/@/{u}"), "avatar": "", "bullet": r("bullet"), "blitz": r("blitz"), "rapid": r("rapid")}),
        )
    };
    let chesscom = || -> R<Value> {
        let l = u.to_lowercase();
        let p = get_json(&format!("https://api.chess.com/pub/player/{l}"))?;
        let s = get_json(&format!("https://api.chess.com/pub/player/{l}/stats")).unwrap_or_default();
        let r = |k: &str| s[format!("chess_{k}")]["last"]["rating"].clone();
        Ok(
            json!({"site": "chess.com", "user": p["username"].as_str().unwrap_or(&l), "url": format!("https://www.chess.com/member/{l}"), "avatar": p["avatar"], "bullet": r("bullet"), "blitz": r("blitz"), "rapid": r("rapid")}),
        )
    };
    cached(&format!("ch:{link}"), 900, || {
        if link.contains("lichess.org") {
            lichess()
        } else if link.contains("chess.com") {
            chesscom()
        } else {
            chesscom().or_else(|_| lichess())
        }
        .map_err(|_| tr!("такого шахматиста не нашлось", "couldn't find that chess player").into())
    })
}

/// minecraft: mojang says if the nick is real, the skin picture is drawn live by mc-heads
pub fn minecraft(q: &str) -> R<Value> {
    let u = handle(q, "_")?;
    cached(&format!("mc:{u}"), 3600, || {
        let p = get_json(&format!("https://api.mojang.com/users/profiles/minecraft/{u}"))
            .map_err(|_| tr!("такого ника в minecraft нет", "no such minecraft nick"))?;
        let name = p["name"].as_str().ok_or(tr!("такого ника в minecraft нет", "no such minecraft nick"))?;
        Ok(json!({"name": name, "uuid": p["id"]}))
    })
}

pub struct Embed {
    pub src: String,
    pub page: String,
    pub service: &'static str,
    pub height: i32,
    pub yt: Option<String>,
}

/// makes the link look the way the site allows in embeds
pub fn embed(url: &str) -> Option<Embed> {
    let url = url.trim();
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let (host, path) = rest.split_once('/')?;
    let host = host.trim_start_matches("www.").trim_start_matches("m.").to_lowercase();
    let (p, q) = path.split_once('?').unwrap_or((path, ""));
    let p = p.split('#').next()?.trim_end_matches('/');
    let seg: Vec<&str> = p.split('/').collect();
    let param = |k: &str| q.split(['&', '#']).find_map(|x| x.strip_prefix(k)?.strip_prefix('='));
    let safe = |s: &str, n: usize| {
        !s.is_empty() && s.len() <= n && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
    };
    let mk = |src: String, page: String, service, height| Some(Embed { src, page, service, height, yt: None });
    match host.as_str() {
        "youtube.com" | "youtu.be" | "music.youtube.com" | "youtube-nocookie.com" => {
            let id = if host == "youtu.be" {
                seg.first().copied()
            } else if seg[0] == "watch" {
                param("v")
            } else if ["embed", "shorts", "live"].contains(&seg[0]) {
                seg.get(1).copied()
            } else {
                None
            }?;
            if id.len() != 11 || !safe(id, 11) {
                return None;
            }
            Some(Embed {
                src: format!("https://www.youtube.com/embed/{id}"),
                page: format!("https://www.youtube.com/watch?v={id}"),
                service: "YouTube",
                height: 200,
                yt: Some(id.into()),
            })
        }
        "open.spotify.com" => {
            let s: Vec<&str> = seg.iter().copied().filter(|s| *s != "embed" && !s.starts_with("intl-")).collect();
            let (kind, id) = (*s.first()?, *s.get(1)?);
            if !["track", "album", "playlist", "artist", "show", "episode"].contains(&kind)
                || id.len() != 22
                || !safe(id, 22)
            {
                return None;
            }
            mk(
                format!("https://open.spotify.com/embed/{kind}/{id}"),
                format!("https://open.spotify.com/{kind}/{id}"),
                "Spotify",
                if kind == "track" { 80 } else { 352 },
            )
        }
        "soundcloud.com" if seg.len() >= 2 && seg.len() <= 3 && seg.iter().all(|s| safe(s, 120)) => {
            mk(format!("https://soundcloud.com/{p}"), format!("https://soundcloud.com/{p}"), "SoundCloud", 166)
        }
        "mixcloud.com" if seg.len() == 2 && seg.iter().all(|s| safe(s, 120)) => {
            mk(format!("https://www.mixcloud.com/{p}/"), format!("https://www.mixcloud.com/{p}/"), "Mixcloud", 120)
        }
        "deezer.com" => {
            let i = seg.iter().position(|s| ["track", "album", "playlist"].contains(s))?;
            let id = seg.get(i + 1)?;
            if !id.bytes().all(|b| b.is_ascii_digit()) || id.is_empty() {
                return None;
            }
            mk(
                format!("https://www.deezer.com/{}/{id}", seg[i]),
                format!("https://www.deezer.com/{}/{id}", seg[i]),
                "Deezer",
                if seg[i] == "track" { 100 } else { 300 },
            )
        }
        "music.apple.com"
            if seg.len() >= 4
                && seg
                    .iter()
                    .all(|s| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || "-_.%".contains(c))) =>
        {
            let i = param("i")
                .filter(|i| i.bytes().all(|b| b.is_ascii_digit()))
                .map(|i| format!("?i={i}"))
                .unwrap_or_default();
            mk(format!("https://music.apple.com/{p}{i}"), format!("https://music.apple.com/{p}{i}"), "Apple Music", 180)
        }
        _ => None,
    }
}

pub fn music(url: &str) -> R<Value> {
    let e = embed(url).ok_or(tr!(
        "подойдут ссылки с youtube, spotify, soundcloud, deezer, mixcloud и apple music",
        "links from youtube, spotify, soundcloud, deezer, mixcloud and apple music work"
    ))?;
    cached(&format!("mu:{}", e.src), 3600, || {
        let enc: String = e
            .page
            .bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || b"-_.".contains(&b) {
                    (b as char).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect();
        let api = match e.service {
            "YouTube" => format!("https://www.youtube.com/oembed?format=json&url={enc}"),
            "Spotify" => format!("https://open.spotify.com/oembed?url={enc}"),
            "SoundCloud" => format!("https://soundcloud.com/oembed?format=json&url={enc}"),
            "Deezer" => format!("https://api.deezer.com/oembed?url={enc}"),
            "Mixcloud" => format!("https://app.mixcloud.com/oembed/?format=json&url={enc}"),
            _ => return Ok(json!({"title": "", "artist": "", "cover": "", "service": e.service})),
        };
        let d = get_json(&api)?;
        let full = d["title"].as_str().unwrap_or("").to_string();
        let author = d["author_name"].as_str().unwrap_or("").trim_end_matches(" - Topic").to_string();
        let (title, artist) = match e.service {
            "YouTube" => {
                match full.split_once(" - ").or_else(|| full.split_once(" — ")).or_else(|| full.split_once(" – ")) {
                    Some((a, t)) => (t.to_string(), a.to_string()),
                    None => (full, author),
                }
            }
            "SoundCloud" => match full.rsplit_once(" by ") {
                Some((t, a)) => (t.to_string(), a.to_string()),
                None => (full, author),
            },
            _ => (full, author),
        };
        // "(Official Video)" and the like is just clutter on a card
        let mut title = title;
        while let Some(i) = title.find(['(', '[']) {
            let tail = title[i..].to_lowercase();
            if i > 0
                && ["official", "video", "lyric", "audio", "remaster", "клип", "премьера", "hd", "4k"]
                    .iter()
                    .any(|w| tail.contains(w))
            {
                title.truncate(i);
            } else {
                break;
            }
        }
        Ok(json!({"title": title.trim(), "artist": artist.trim(), "cover": d["thumbnail_url"], "service": e.service}))
    })
}

pub const SYSTEM_FONTS: &[(&str, &str)] = &[
    ("Verdana", "Verdana,Arial,sans-serif"),
    ("Tahoma", "Tahoma,Geneva,sans-serif"),
    ("Arial", "Arial,Helvetica,sans-serif"),
    ("Comic Sans MS", "'Comic Sans MS','Comic Neue',cursive"),
    ("Georgia", "Georgia,serif"),
    ("Times New Roman", "'Times New Roman',Times,serif"),
    ("Courier New", "'Courier New',monospace"),
    ("Impact", "Impact,'Arial Narrow',sans-serif"),
    ("Trebuchet MS", "'Trebuchet MS',sans-serif"),
];

/// direct @font-face instead of @import, the site silently drops imports
pub fn font(family: &str) -> R<String> {
    let f = family.trim();
    if f.is_empty() || f.len() > 50 || !f.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ') {
        return Err(tr!(
            "название шрифта пиши латиницей, как на google fonts",
            "type the font name the way google fonts spells it"
        )
        .into());
    }
    let v = cached(&format!("ft:{f}"), 86_400, || {
        let q = f.replace(' ', "+");
        let css = text(&format!("https://fonts.googleapis.com/css2?family={q}:wght@400;700&display=swap"))
            .or_else(|_| text(&format!("https://fonts.googleapis.com/css2?family={q}&display=swap")))
            .map_err(|_| tf!("шрифта «{f}» нет на google fonts", "google fonts has no \"{f}\""))?;
        let mut faces: Vec<(String, String, String)> = vec![];
        for part in css.split("/* ").skip(1) {
            let subset = part.split(" */").next().unwrap_or("");
            if subset != "latin" && subset != "cyrillic" {
                continue;
            }
            let (Some(src), Some(w)) = (between(part, "url(", ")"), between(part, "font-weight: ", ";")) else {
                continue;
            };
            let range = between(part, "unicode-range: ", ";").unwrap_or("U+0-10FFFF").replace(", ", ",");
            match faces.iter_mut().find(|x| x.0 == src) {
                Some(x) => x.1 = "400 700".into(),
                None => faces.push((src.into(), w.into(), range)),
            }
        }
        if faces.is_empty() {
            return Err(tf!("у шрифта «{f}» нет нужных файлов", "\"{f}\" has no usable files"));
        }
        let cyr = css.contains("/* cyrillic */");
        let out: String = faces.iter().map(|(s, w, r)| format!("@font-face{{font-family:\"{f}\";font-weight:{w};font-display:swap;src:url({s}) format(\"woff2\");unicode-range:{r}}}\n")).collect();
        Ok(json!({"css": out, "cyr": cyr}))
    })?;
    Ok(format!("{}{}", if v["cyr"] == json!(true) { "+" } else { "-" }, v["css"].as_str().unwrap_or("")))
}

/// public spaceten profile page, so the preview shows the real you
pub fn profile(user: &str) -> R<Value> {
    let u = handle(user, "-_.")?;
    let p = get_json(&format!("{SITE}/api/v1/people/{u}"))?;
    let id = p["id"].as_str().unwrap_or("").to_string();
    let list =
        |path: String| get_json(&format!("{SITE}/api/v1{path}")).ok().filter(Value::is_array).unwrap_or(json!([]));
    let (friends, comments, blogs) = std::thread::scope(|s| {
        let f = s.spawn(|| list(format!("/people/{id}/friends?limit=8")));
        let c = s.spawn(|| list(format!("/people/{id}/comments?limit=5")));
        let b = list(format!("/entries?kind=blog&compact=true&author={id}"));
        (f.join().unwrap_or_default(), c.join().unwrap_or_default(), b)
    });
    let some = |v: &Value, n: usize, keys: &[&str]| -> Value {
        v.as_array()
            .into_iter()
            .flatten()
            .take(n)
            .map(|x| keys.iter().map(|k| (k.to_string(), x[*k].clone())).collect::<serde_json::Map<_, _>>())
            .collect::<Vec<_>>()
            .into()
    };
    let pick = [
        "comment_count",
        "links",
        "username",
        "display_name",
        "avatar_id",
        "status",
        "mood",
        "intro",
        "identity_label",
        "friend_count",
        "about",
        "meet",
        "interests_general",
        "interests_music",
        "interests_movies",
        "interests_television",
        "interests_books",
        "interests_heroes",
    ];
    let mut o = serde_json::Map::new();
    for k in pick {
        o.insert(k.into(), p[k].clone());
    }
    o.insert("friends".into(), some(&friends, 8, &["display_name", "avatar_id"]));
    o.insert("comments".into(), some(&comments, 5, &["display_name", "avatar_id", "body", "created_at"]));
    o.insert("blogs".into(), some(&blogs, 5, &["title"]));
    o.insert("has_code".into(), json!(p["html_css_code"].as_str().is_some_and(|s| !s.is_empty())));
    Ok(Value::Object(o))
}

/// someone's style: colors, background, borders, font. their texts, widgets and banners stay with them
pub fn like(user: &str) -> R<Value> {
    let u = handle(user, "-_.")?;
    let p = get_json(&format!("{SITE}/api/v1/people/{u}"))?;
    let code = p["html_css_code"].as_str().unwrap_or("");
    if code.trim().is_empty() {
        // a closed profile shows its code to friends only
        return Err(if p["private"] == json!(true) {
            tr!("этот профиль закрыт", "that profile is private")
        } else {
            tr!("у этого профиля нет своей темы", "that profile has no theme of its own")
        }
        .into());
    }
    let mut t = match crate::reverse::read(code, "", "") {
        Some(t) => t,
        None => crate::collect::look(code).ok_or(tr!(
            "стиль этого профиля не разобрать, слишком хитрый код",
            "can't make out that profile's style, the code is too tricky"
        ))?,
    };
    if let Some(m) = t.as_object_mut() {
        for k in [
            "widgets",
            "stickers",
            "custom_css",
            "live_base",
            "banner_image",
            "header_image",
            "logo_image",
            "intro_text",
            "intro_image",
        ] {
            m.remove(k);
        }
        m.retain(|k, _| !k.starts_with("lb_"));
    }
    Ok(t)
}

/// a javascript string, starting at the quote
fn js_string(s: &str) -> Option<String> {
    let mut it = s.chars();
    let q = it.next().filter(|c| "\"'`".contains(*c))?;
    let mut o = String::new();
    while let Some(c) = it.next() {
        if c == q {
            return Some(o);
        }
        if c != '\\' {
            o.push(c);
            continue;
        }
        match it.next()? {
            'n' => o.push('\n'),
            't' => o.push('\t'),
            k @ ('u' | 'x') => {
                let h: String = it.by_ref().take(if k == 'u' { 4 } else { 2 }).collect();
                o.push(char::from_u32(u32::from_str_radix(&h, 16).ok()?)?);
            }
            c => o.push(c),
        }
    }
    None
}

fn pull_site_css() -> Option<Value> {
    let asset = |src: &str, name: &str| -> Option<String> {
        let i = src.find(&format!("assets/{name}-"))?;
        let n: String = src[i..].chars().take_while(|c| c.is_ascii_alphanumeric() || "/-_.".contains(*c)).collect();
        n.ends_with(".js").then_some(n)
    };
    let main = text(&format!("{SITE}/{}", asset(&text(SITE).ok()?, "index")?)).ok()?;
    let js = text(&format!("{SITE}/{}", asset(&main, "profile-layout-surface")?)).ok()?;
    let part = |layer: &str| -> Option<String> {
        let names = between(&js, &format!("@layer {layer} {{\"+"), "+\"}")?;
        let mut o = String::new();
        for n in names.split('+') {
            if let Some(v) = js_const(&js, n) {
                o += &v;
            }
        }
        (!o.is_empty()).then_some(o)
    };
    // the profile chunk hands in a bit more (the bulletins box) as `foundation`
    let more = main
        .match_indices("assets/profile-")
        .map(|(i, _)| main[i..].chars().take_while(|c| c.is_ascii_alphanumeric() || "/-_.".contains(*c)).collect())
        .find(|n: &String| n.len() == "assets/profile-".len() + 11 && n.ends_with(".js"))
        .and_then(|n| text(&format!("{SITE}/{n}")).ok())
        .and_then(|p| {
            let i = p.find("foundation:")? + "foundation:".len();
            let n: String = p[i..].chars().take_while(|c| c.is_ascii_alphanumeric() || "_$".contains(*c)).collect();
            js_const(&p, &n)
        })
        .unwrap_or_default();
    let fix = |s: String| s.replace("url(/", &format!("url({SITE}/")).replace("url(\"/", &format!("url(\"{SITE}/"));
    Some(json!({"base": fix(part("spaceten-layout-base")? + &more), "mobile": fix(part("spaceten-responsive")?)}))
}

/// the string a minified `const name="…"` holds
fn js_const(js: &str, n: &str) -> Option<String> {
    let at = [format!("const {n}="), format!(",{n}=")]
        .iter()
        .filter_map(|k| {
            js.match_indices(k.as_str()).map(|(i, _)| i + k.len()).find(|i| js[*i..].starts_with(['"', '\'', '`']))
        })
        .min()?;
    js_string(&js[at..])
}

/// the site's own profile styles for the preview. the last good copy sits in the temp folder
pub fn site_css(which: &str) -> String {
    let file = std::env::temp_dir().join("spaceten-studio-site.json");
    let v = cached("site-css", 43_200, || match pull_site_css() {
        Some(v) => {
            let _ = std::fs::write(&file, v.to_string());
            Ok(v)
        }
        None => std::fs::read_to_string(&file)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .ok_or_else(|| tr!("стили сайта не загрузились", "site styles didn't load").to_string()),
    });
    v.ok().and_then(|v| v[which].as_str().map(String::from)).unwrap_or_default()
}

/// is the site even alive
pub fn ping() -> R<Value> {
    let t = Instant::now();
    get_json(&format!("{SITE}/api/v1/people?limit=1"))?;
    Ok(json!(t.elapsed().as_millis() as u64))
}

/// is there a version newer than this one
pub fn update(now: &str) -> R<Value> {
    let v = cached("update", 3600, || get_json(RELEASE))?;
    let num = |s: &str| s.trim_start_matches('v').split('.').map(|x| x.parse().unwrap_or(0)).collect::<Vec<u32>>();
    let tag = v["tag_name"].as_str().unwrap_or("");
    Ok(if num(tag) > num(now) { json!(tag.trim_start_matches('v')) } else { Value::Null })
}

/// latest file for this system. checked against the hash github gives
#[cfg(feature = "window")]
pub fn download() -> R<Vec<u8>> {
    use sha2::Digest;
    let name = if cfg!(windows) {
        "spaceten-studio.exe"
    } else if cfg!(target_os = "macos") {
        "spaceten-studio-macos"
    } else {
        "spaceten-studio-linux"
    };
    let v = get_json(RELEASE)?;
    let a = v["assets"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|a| a["name"] == name)
        .ok_or(tr!("файла для твоей системы в этой версии нет", "this version has no file for your system"))?;
    let url = a["browser_download_url"]
        .as_str()
        .filter(|u| u.starts_with(FILES))
        .ok_or(tr!("ссылка на файл какая-то левая, качать не буду", "the file link looks off, not downloading it"))?;
    let want = a["digest"]
        .as_str()
        .and_then(|d| d.strip_prefix("sha256:"))
        .ok_or(tr!("у файла нет отпечатка, ставить не буду", "the file has no fingerprint, not installing it"))?;
    let lost = |_| tr!("не докачалось, попробуй ещё раз", "the download broke off, try again").to_string();
    let r = agent().get(url).timeout(Duration::from_secs(600)).call().map_err(|e| lost(e.to_string()))?;
    let mut b = vec![];
    r.into_reader().take(200_000_000).read_to_end(&mut b).map_err(|e| lost(e.to_string()))?;
    let got: String = sha2::Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect();
    if !got.eq_ignore_ascii_case(want) {
        return Err(tr!("файл скачался битым, попробуй ещё раз", "the file came through broken, try again").into());
    }
    Ok(b)
}
