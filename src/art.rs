//! colors, safe strings and everything we draw with code:
//! particles, patterns, cursors, the activity graph.

pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            '\n' => o.push_str("<br>"),
            c if (c as u32) < 32 => {}
            c => o.push(c),
        }
    }
    o
}

/// same thing but for xml, so no <br>
pub fn xml(s: &str) -> String {
    esc(&s.replace(['\n', '\r', '\t'], " "))
}

pub fn cut(s: &str, max: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= max {
        return s.to_string();
    }
    let t: String = s.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", t.trim_end())
}

pub fn rgb(s: &str) -> Option<(u8, u8, u8)> {
    let h = s.strip_prefix('#')?;
    if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let p = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some((p(0)?, p(2)?, p(4)?))
}

pub fn rgba(hex: &str, alpha: i64) -> String {
    let (r, g, b) = rgb(hex).unwrap_or((0, 0, 0));
    if alpha >= 100 {
        return format!("#{r:02x}{g:02x}{b:02x}");
    }
    format!("rgba({r},{g},{b},{:.2})", alpha.max(0) as f32 / 100.0)
}

/// lays a see-through color over a backdrop
pub fn over(top: &str, alpha: i64, under: &str) -> (u8, u8, u8) {
    let t = rgb(top).unwrap_or((0, 0, 0));
    let u = rgb(under).unwrap_or((255, 255, 255));
    let a = alpha.clamp(0, 100) as f32 / 100.0;
    let m = |x: u8, y: u8| (x as f32 * a + y as f32 * (1.0 - a)).round() as u8;
    (m(t.0, u.0), m(t.1, u.1), m(t.2, u.2))
}

pub fn hex(c: (u8, u8, u8)) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

pub fn contrast(a: (u8, u8, u8), b: (u8, u8, u8)) -> f32 {
    fn lum(c: (u8, u8, u8)) -> f32 {
        let f = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.0) + 0.7152 * f(c.1) + 0.0722 * f(c.2)
    }
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// svg as url("data:…"), written the way the site's filter is fine with
pub fn uri(svg: &str) -> String {
    let mut o = String::from("url(\"data:image/svg+xml,");
    for c in svg.chars() {
        match c {
            '%' => o.push_str("%25"),
            '<' => o.push_str("%3C"),
            '>' => o.push_str("%3E"),
            '#' => o.push_str("%23"),
            '"' => o.push_str("%22"),
            '{' => o.push_str("%7B"),
            '}' => o.push_str("%7D"),
            '\\' => o.push_str("%5C"),
            '\n' | '\r' => {}
            c => o.push(c),
        }
    }
    o.push_str("\")");
    o
}

pub fn svg(w: i32, h: i32, body: &str) -> String {
    format!("<svg xmlns='http://www.w3.org/2000/svg' width='{w}' height='{h}' viewBox='0 0 {w} {h}'>{body}</svg>")
}

pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng(seed.wrapping_mul(2654435761).max(1))
    }
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 % 10_000) as f32 / 10_000.0
    }
    fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
}

const HEART: &str = "M0 3C0-1-6-1-6 3S0 10 0 11 6 7 6 3 0-1 0 3z";

pub struct Layer {
    pub image: String,
    /// how many tiles we move per loop
    pub dx: i32,
    pub dy: i32,
    pub secs: f32,
    pub twinkle: bool,
}

pub const TILE_W: i32 = 300;
pub const TILE_H: i32 = 600;

/// two layers of particles, near and far
pub fn particles(kind: &str, color: &str, density: i64, speed: i64, glyph: &str) -> Vec<Layer> {
    let speed = speed.clamp(1, 10) as f32;
    let mut out = vec![];
    for layer in 0..2u32 {
        let far = layer == 1;
        let k = if far { 0.6 } else { 1.0 };
        let n = density.clamp(1, 10) as usize * if far { 3 } else { 2 };
        let mut g = Rng::new(7 + layer * 31 + kind.len() as u32 * 5);
        let mut b = String::new();
        let (w, h) = (TILE_W as f32, TILE_H as f32);
        for i in 0..n {
            let x = g.r(16.0, w - 16.0);
            // spread them out by height or they clump together
            let y = 16.0 + (h - 32.0) * ((i as f32 + g.r(0.1, 0.9)) / n as f32);
            let o = g.r(0.45, 1.0) * k;
            match kind {
                "snow" => b += &format!("<circle cx='{x:.0}' cy='{y:.0}' r='{:.1}' opacity='{o:.1}'/>", g.r(1.2, 3.8) * k),
                "rain" => b += &format!("<path d='M{x:.0} {y:.0}v{:.0}' stroke='{color}' stroke-width='{:.1}' opacity='{:.1}'/>", g.r(10.0, 15.0), 1.4 * k, o * 0.7),
                "stars" => {
                    let r = g.r(3.0, 9.0) * k;
                    b += &format!("<path d='M{x:.0} {:.0}q0 {r:.0} {r:.0} {r:.0}q-{r:.0} 0-{r:.0} {r:.0}q0-{r:.0}-{r:.0}-{r:.0}q{r:.0} 0 {r:.0}-{r:.0}' opacity='{o:.1}'/>", y - r)
                }
                "bubbles" => {
                    let r = g.r(4.0, 14.0) * k;
                    b += &format!("<circle cx='{x:.0}' cy='{y:.0}' r='{r:.0}' fill-opacity='.12' stroke='{color}' opacity='{o:.1}'/><circle cx='{:.0}' cy='{:.0}' r='{:.1}' opacity='{o:.1}'/>", x - r * 0.35, y - r * 0.35, r * 0.18)
                }
                "petals" => b += &format!("<ellipse cx='{x:.0}' cy='{y:.0}' rx='{:.0}' ry='{:.0}' transform='rotate({:.0} {x:.0} {y:.0})' opacity='{o:.1}'/>", g.r(5.0, 8.0) * k + 1.0, g.r(2.5, 4.0) * k + 1.0, g.r(0.0, 180.0)),
                "hearts" => b += &format!("<path transform='translate({x:.0} {y:.0})scale({:.1})' d='{HEART}' opacity='{o:.1}'/>", g.r(0.7, 1.6) * k),
                "fireflies" => b += &format!("<circle cx='{x:.0}' cy='{y:.0}' r='{:.0}' opacity='.18'/><circle cx='{x:.0}' cy='{y:.0}' r='{:.1}' opacity='{o:.1}'/>", 7.0 * k + 1.0, 2.0 * k),
                "pixels" => {
                    let s = (g.r(3.0, 8.0) * k).round();
                    b += &format!("<path d='M{x:.0} {y:.0}h{s}v{s}h-{s}z' opacity='{o:.1}'/>")
                }
                "matrix" => {
                    const G: &[char] = &['ア', 'カ', 'サ', 'タ', 'ナ', '0', '1', '7', 'Z', 'ミ', 'ネ', 'Ж'];
                    let c = G[(g.next() * G.len() as f32) as usize % G.len()];
                    b += &format!("<text x='{:.0}' y='{y:.0}' opacity='{o:.1}'>{c}</text>", (x / 20.0).round() * 20.0)
                }
                _ => b += &format!("<text x='{x:.0}' y='{y:.0}' font-size='{:.0}' opacity='{o:.1}'>{}</text>", g.r(13.0, 24.0) * k, xml(glyph)),
            }
        }
        let attr = if kind == "matrix" { " font-family='monospace' font-size='16'" } else { "" };
        let image = uri(&svg(TILE_W, TILE_H, &format!("<g fill='{color}'{attr}>{b}</g>")));
        let (dx, dy, base, twinkle) = match kind {
            "rain" => (0, 1, 1.6, false),
            "snow" => (if far { -1 } else { 1 }, 1, 26.0, false),
            "petals" => (1, 1, 22.0, false),
            "bubbles" | "hearts" | "pixels" => (0, -1, 24.0, false),
            "fireflies" => (if far { -1 } else { 1 }, -1, 60.0, false),
            "matrix" => (0, 1, 12.0, false),
            "stars" => (0, 0, 5.0, true),
            _ => (if far { -1 } else { 1 }, 1, 26.0, false),
        };
        let secs = base * 5.0 / speed * if far { 1.7 } else { 1.0 };
        out.push(Layer { image, dx, dy, secs, twinkle });
    }
    out
}

/// pattern over the background: (picture, tile size)
pub fn pattern(kind: &str, color: &str, size: i64) -> Option<(String, String)> {
    let s = size.clamp(8, 160);
    let px = format!("{s}px {s}px");
    Some(match kind {
        "dots" => (format!("radial-gradient({color} 18%,transparent 20%)"), px),
        "grid" => (format!("linear-gradient({color} 1px,transparent 1px),linear-gradient(90deg,{color} 1px,transparent 1px)"), format!("{px},{px}")),
        "stripes" => (format!("repeating-linear-gradient(45deg,{color} 0 {}px,transparent {}px {s}px)", s / 2, s / 2), "auto".into()),
        "checks" => (format!("conic-gradient({color} 25%,transparent 0 50%,{color} 0 75%,transparent 0)"), px),
        "stars" => (uri(&svg(40, 40, &format!("<path fill='{color}' d='M10 2q0 8 8 8-8 0-8 8 0-8-8-8 8 0 8-8M30 22q0 8 8 8-8 0-8 8 0-8-8-8 8 0 8-8'/>"))), px),
        "hearts" => (uri(&svg(40, 40, &format!("<g fill='{color}'><path transform='translate(10 5)' d='{HEART}'/><path transform='translate(30 25)' d='{HEART}'/></g>"))), px),
        "crosses" => (uri(&svg(40, 40, &format!("<path fill='{color}' d='M9 3h3v5h5v3h-5v9H9v-9H4V8h5zM29 23h3v5h5v3h-5v9h-3v-9h-5v-3h5z'/>"))), px),
        "web" => {
            let ring = |r: i32| {
                let p = |k: i32| r * k / 100;
                format!("M{r} 0Q{} {} {} {} {} {} {} {} {} {} {} {} {} {} 0 {r}", p(90), p(20), p(92), p(38), p(74), p(50), p(70), p(70), p(50), p(74), p(38), p(92), p(20), p(90))
            };
            (uri(&svg(120, 120, &format!("<path fill='none' stroke='{color}' d='M0 0h120M0 0l111 46M0 0l85 85M0 0l46 111M0 0v120{}{}{}{}'/>", ring(28), ring(54), ring(82), ring(112)))), px)
        }
        _ => return None,
    })
}

/// value for `cursor`, the fallback goes separately
pub fn cursor(kind: &str, color: &str) -> Option<String> {
    let (body, x, y) = match kind {
        "arrow" => (format!("<path d='M3 2l21 12-9 2-4 9z' fill='{color}' stroke='white' stroke-width='2' stroke-linejoin='round'/>"), 3, 2),
        "pixel" => (format!("<path d='M4 2h2v2h2v2h2v2h2v2h2v2h2v2h2v2h-6v2h2v4h2v4h-4v-4h-2v-2H8v2H6v2H4z' fill='{color}' stroke='black'/>"), 4, 2),
        "heart" => (format!("<path transform='translate(14 5)scale(1.9)' d='{HEART}' fill='{color}' stroke='white'/>"), 14, 8),
        "star" => (format!("<path d='M14 1q1 12 13 13-12 1-13 13Q13 15 1 14 13 13 14 1z' fill='{color}' stroke='white'/>"), 14, 14),
        "sword" => (format!("<path d='M2 2l5 1 13 13-3 3L4 7zM14 22l8-8 2 2-3 3 6 6-2 2-6-6-3 3z' fill='{color}' stroke='black' stroke-linejoin='round'/>"), 2, 2),
        "cross" => (format!("<path d='M12 1h4v8h8v4h-8v15h-4V13H4V9h8z' fill='{color}' stroke='white'/>"), 14, 1),
        _ => return None,
    };
    Some(format!("{} {x} {y}", uri(&svg(30, 30, &body))))
}

pub fn heart_mask() -> String {
    uri("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 92'><path d='M50 92C20 66 0 50 0 27 0 10 13 0 27 0c10 0 19 6 23 15C54 6 63 0 73 0c14 0 27 10 27 27 0 23-20 39-50 65z'/></svg>")
}

/// a year of github activity: (weekday, week, level 0..4)
pub fn heat(days: &[(u8, u8, u8)], color: &str, base: &str) -> String {
    let weeks = days.iter().map(|d| d.1).max().unwrap_or(0) as i32 + 1;
    let mut b = format!("<defs><pattern id='p' width='7' height='7' patternUnits='userSpaceOnUse'><path fill='{base}' opacity='.16' d='M0 0h6v6H0z'/></pattern></defs><path fill='url(#p)' d='M0 0h{}v49H0z'/>", weeks * 7);
    for lvl in 1..=4u8 {
        let mut d = String::new();
        for (r, c, _) in days.iter().filter(|x| x.2 == lvl) {
            d += &format!("M{} {}h6", *c as i32 * 7, *r as i32 * 7 + 3);
        }
        if !d.is_empty() {
            b += &format!(
                "<path stroke='{color}' stroke-width='6' opacity='.{}' d='{d}'/>",
                [0, 3, 5, 75, 99][lvl as usize]
            );
        }
    }
    svg(weeks * 7, 49, &b)
}

pub struct Card<'a> {
    pub tag: &'a str,
    pub title: String,
    pub sub: String,
    pub text: String,
    pub stats: Vec<(String, String)>,
    pub avatar: Option<String>,
    pub days: Vec<(u8, u8, u8)>,
}

/// live card. our server draws it, the site thinks it's just a picture
pub fn card(c: &Card, bg: &str, fg: &str, ac: &str) -> String {
    let mut b = String::new();
    let mut y = 96;
    b += &match &c.avatar {
        Some(a) => format!("<clipPath id='c'><circle cx='48' cy='50' r='30'/></clipPath><image href='{a}' x='18' y='20' width='60' height='60' clip-path='url(#c)' preserveAspectRatio='xMidYMid slice'/>"),
        None => format!("<circle cx='48' cy='50' r='30' fill='{ac}'/>"),
    };
    b += &format!("<text x='92' y='44' font-size='18' font-weight='700'>{}</text><text x='92' y='66' font-size='13' opacity='.75'>{}</text><text x='442' y='26' font-size='11' text-anchor='end' fill='{ac}' font-weight='700'>{}</text>", xml(&cut(&c.title, 32)), xml(&cut(&c.sub, 48)), xml(c.tag));
    let mut line = String::new();
    let mut lines = vec![];
    for w in c.text.split_whitespace() {
        if line.chars().count() + w.chars().count() > 58 {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(&cut(w, 56));
    }
    lines.push(line);
    for l in lines.iter().filter(|l| !l.is_empty()).take(3) {
        y += 8;
        b += &format!("<text x='18' y='{y}' font-size='13'>{}</text>", xml(l));
        y += 12;
    }
    if !c.days.is_empty() {
        let h = heat(&c.days, ac, fg)
            .replacen("<svg ", &format!("<svg x='18' y='{y}' "), 1)
            .replace("width='371' height='49'", "width='424' height='56'");
        b += &h;
        y += 70;
    }
    if !c.stats.is_empty() {
        y += 14;
        let step = 424 / c.stats.len().max(1) as i32;
        for (i, (v, k)) in c.stats.iter().enumerate() {
            b += &format!("<text x='{}' y='{y}' font-size='14'><tspan font-weight='700' fill='{ac}'>{}</tspan> <tspan opacity='.75' font-size='12'>{}</tspan></text>", 18 + step * i as i32, xml(v), xml(k));
        }
        y += 4;
    }
    let h = y + 14;
    format!("<svg xmlns='http://www.w3.org/2000/svg' width='460' height='{h}' viewBox='0 0 460 {h}' font-family='Verdana,Segoe UI,Arial,sans-serif' fill='{fg}'><rect x='1' y='1' width='458' height='{}' rx='12' fill='{bg}' stroke='{ac}' stroke-width='2'/>{b}</svg>", h - 2)
}
