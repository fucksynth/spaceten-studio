(async () => {
  // shows your profile the way the site would. same css, same cleanup rules
  const SITE = "https://144.31.192.138";
  const [base, mobile] = await Promise.all(["/site-base.css", "/site-mobile.css"].map(u => fetch(u).then(r => r.text())));
  const root = document.getElementById("host").attachShadow({ mode: "open" });
  const html = document.createElement("html");
  html.dataset.profileLayoutRoot = "";
  const body = document.createElement("body");
  html.append(body);
  const s0 = document.createElement("style");
  s0.textContent = "@layer spaceten-responsive, spaceten-layout-base; @layer spaceten-responsive {" + mobile + "} @layer spaceten-layout-base {" + base + "}";
  const s1 = document.createElement("style");
  const fonts = document.createElement("style");
  document.head.append(fonts);
  const still = document.createElement("style");
  root.append(s0, s1, still, html);

  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => "&#" + c.charCodeAt(0) + ";");

  // made up avatars for made up friends
  const face = (h, t) => "data:image/svg+xml," + encodeURIComponent(
    `<svg xmlns='http://www.w3.org/2000/svg' width='160' height='160'><rect width='160' height='160' fill='hsl(${h} 55% 62%)'/><circle cx='80' cy='64' r='30' fill='hsl(${h} 60% 85%)'/><path d='M24 160c0-38 25-56 56-56s56 18 56 56z' fill='hsl(${h} 60% 85%)'/><text x='80' y='74' text-anchor='middle' font-size='28' font-family='Arial'>${t}</text></svg>`
  );
  const media = id => /^[0-9a-f-]{36}$/i.test(id || "") ? SITE + "/api/v1/media/" + id : "";
  let en = false;
  const tr = (ru, e) => en ? e : ru;

  // who you see before adding an account
  const demo = () => ({ username: "nickname", display_name: tr("твоё имя", "your name"), intro: tr("пара слов о себе", "a few words about me"), status: tr("делаю тему", "making a theme"), mood: tr("кайф", "vibing"), friend_count: 8, interests_general: tr("игры, рисование, прогулки", "games, drawing, walks"), interests_music: tr("рок, электроника", "rock, electronic"), interests_movies: tr("фантастика", "sci-fi"), interests_television: tr("сериалы", "shows"), interests_books: tr("комиксы", "comics"), interests_heroes: "" });
  const icons = [
    ["group_add", "Add to Friends"],
    ["award_star_add", "Add to Favorites"],
    ["email", "Send Message"],
    ["arrow_right", "Forward to Friend"],
    ["email_add", "Instant Message"],
    ["exclamation", "Block User"]
  ];
  const interests = [
    ["general", "General"],
    ["music", "Music"],
    ["movies", "Movies"],
    ["television", "Television"],
    ["books", "Books"],
    ["heroes", "Heroes"]
  ];

  // the same html the site has, otherwise themes won't match
  function skeleton(p) {
    const n = esc(p.display_name), av = media(p.avatar_id) || face(215, "◕‿◕");
    const row = (a, b) => `<div class="f-row">${[a, b].map(i => `<div class="f-col"><a href="#"><img class="icon" alt="" src="${SITE}/public/icons/${i[0]}.png">${i[1]}</a></div>`).join("")}</div>`;
    // a real profile brings its own stuff, the made up one is only for when there's no account
    const pals = p.friends || tr(
      "мята комета лис пиксель туман ноль вишня шум",
      "mint comet fox pixel fog zero cherry noise"
    ).split(" ").map(x => ({ display_name: x }));
    const friends = pals.map(
      (f, i) => `<div class="person friend-node"><p><a href="#">${esc(f.display_name)}</a></p><a href="#"><img class="st-avatar pfp-fallback" width="95" height="95" alt="" src="${media(f.avatar_id) || face(i * 45, "•ᴗ•")}"></a></div>`
    ).join("");
    const blogs = (p.blogs || [{ title: tr("первая запись", "first post") }]).map(
      b => `<p>${esc(b.title)} (<a href="#">view more</a>)</p>`
    ).join("") || "<p>No blog entries found.</p>";
    const links = (p.links || []).map(
      l => `<tr>${[l.label, l.url].map(x => `<td><p><a href="#">${esc(x)}</a></p></td>`).join("")}</tr>`
    ).join("");
    const said = p.comments || [{
      display_name: tr("комета", "comet"),
      body: tr("тема огонь!", "sick theme!"),
      created_at: "2026-12-06T12:00:00"
    }];
    const comments = said.map(
      (c, i) => `<tr><td><p><a href="#">${esc(c.display_name)}</a></p><img class="pfp-fallback" width="100" alt="" src="${media(c.avatar_id) || face(i * 45 + 45, "•ᴗ•")}"></td><td><div class="st-comment-main"><p class="st-byline"><time>${esc(new Date(c.created_at).toLocaleString("ru", { dateStyle: "short", timeStyle: "short" }))}</time></p><p class="st-body">${esc(c.body)}</p></div></td></tr>`
    ).join("");
    return `<div class="container"><nav class="site-navigation"><header class="site-header top has-theme-view"><div class="logo-area left"><a class="logo" href="#"><img class="logo-img" alt="Spaceten" width="180" height="47" src="${SITE}/public/img/logo_optimized.png"></a></div><div class="search-area center"><form class="search-aero-form"><label class="search-aero-field search-wrapper"><input type="text" placeholder="Search people..."></label><button class="search-aero-submit" type="button"></button></form></div><div class="top-links right"><a href="#">Help</a> | <a href="#">LogOut</a><br><a class="support-link" href="#">❤️ Support us</a></div></header><ul class="links">${["Home", "Browse", "Messenger", "Blog", "Bulletins", "Forum", "Layouts"].map(x => `<li><a class="aero-nav-link" href="#">${x}</a></li>`).join("")}</ul></nav>
<main class="st-profile-page st-profile-theme st-theme-active st-custom-theme"><div class="row profile st-profile-columns st-compatible-profile"><div class="col w-40 left profile-left-col"><span><h1 class="st-profile-name">${n}</h1></span><div class="general-about"><div class="profile-pic"><a href="#"><img class="st-avatar pfp-fallback" width="160" height="160" alt="" src="${av}"></a></div><div class="details st-profile-details">${p.intro ? `<p>${esc(p.intro)}</p>` : ""}${p.identity_label ? `<p>${esc(p.identity_label)}</p>` : ""}${p.status ? `<p><b>Status:</b> ${esc(p.status)}</p>` : ""}</div></div><div class="mood"><p><b>Mood:</b> ${esc(p.mood)}</p><p><b>View my:</b> <a href="#">Blog</a> | <a href="#">Bulletins</a> | <a href="#">Forum Topics</a></p></div>
<div class="contact contact-box"><div class="section-header heading heading-blue-dark"><h4>Contacting ${n}</h4></div><div class="st-profile-contact inner">${row(icons[0], icons[1])}${row(icons[2], icons[3])}${row(icons[4], icons[5])}</div></div>
<div class="url-info st-profile-url"><p><b>SpaceTen URL:</b></p><p><a href="#">${SITE}/profile/${esc(p.username)}</a></p></div>
<div class="table-section interests-section"><div class="section-header heading heading-blue-dark"><h4>${n}'s Interests</h4></div><div class="inner"><table class="details-table interests-table"><tbody>${interests.map(([k, l]) => `<tr><td class="label-col"><p>${l}</p></td><td class="data-col"><p>${esc(String(p["interests_" + k] || "").replace(/<[^>]*>/g, " ").slice(0, 300))}</p></td></tr>`).join("")}</tbody></table></div></div>
<div class="table-section"><div class="section-header heading heading-blue-dark"><h4>${n}'s Links</h4></div><div class="inner">${links ? `<table class="details-table"><tbody>${links}</tbody></table>` : "<p>No links added.</p>"}</div></div></div>
<div class="col right profile-right-col"><div class="blog-preview st-profile-blogs"><h4>${n}'s Latest Blog Entries [<a href="#">View Blog</a>]</h4>${blogs}</div>
<section class="profile-bulletins"><h4 class="section-header heading-blue">${n}'s Bulletins <a href="#">[view all]</a></h4><table class="bulletins-table" aria-label="${n}'s Bulletins"><thead><tr><th scope="col">From</th><th scope="col">Subject</th></tr></thead><tbody><tr><td><a href="#">${n}</a></td><td class="bulletin-subject"><a href="#">${esc(tr("новая тема на профиле", "new profile theme"))}</a></td></tr></tbody></table></section>
<div class="blurbs st-profile-blurbs"><div class="section-header heading heading-orange"><h4>${n}'s Blurbs</h4></div><div class="inner"><div class="section"><h4 class="blurb-header">About me:</h4><div data-x="about" style="display:contents"></div></div><div class="section"><h4 class="blurb-header">Who I'd like to meet:</h4><div data-x="meet" style="display:contents"></div></div></div></div>
<div class="friends"><div class="section-header heading heading-orange"><h4>${n}'s Friend Space</h4><a class="more" href="#">[view all]</a></div><div class="inner"><p><b>${n} has <span class="count">${esc(p.friend_count)}</span> friends.</b></p><div class="friends-grid">${friends}</div></div></div>
<div id="comments" class="friends st-profile-comments"><div class="section-header heading heading-orange"><h4>${n}'s Friends Comments</h4></div><div class="inner st-comments"><p class="st-profile-comment-nav">Displaying <span class="count">${said.length}</span> of <span class="count">${esc(p.comment_count ?? 1)}</span> comments</p><table class="comments-table"><tbody>${comments}</tbody></table></div></div></div></div><div id="code"></div></main>
<footer><p>SpaceTen</p><p><i>An independent social network.</i></p><ul class="links"><li><a href="#">About</a></li><li><a href="#">Help</a></li><li><a href="#">Rules</a></li></ul></footer></div>`;
  }

  // what the site allows. other tags turn into a span
  const TAGS = new Set(
    "a abbr address article aside b bdi bdo blockquote br caption center cite code col colgroup data dd del details dfn div dl dt em fieldset figcaption figure font footer h1 h2 h3 h4 h5 h6 header hgroup hr i iframe img ins kbd label legend li main map marquee mark menu meter nav ol output p picture pre progress q s samp section small source span strike strong sub summary sup table tbody td tfoot th thead time tr u ul var wbr blink".split(" ")
  );

  // and these get thrown out with everything inside
  const GONE = new Set(
    "base embed form input link math meta object script select style svg template textarea video audio".split(" ")
  );
  const HOSTS = new Set([
    "www.youtube.com",
    "open.spotify.com",
    "soundcloud.com",
    "www.mixcloud.com",
    "www.deezer.com",
    "music.apple.com"
  ]);

  // the site swaps players for its own embeds, so we do too
  function frame(el) {
    let u;
    try { u = new URL(el.getAttribute("src")); } catch { return null; }
    if (!HOSTS.has(u.hostname)) return null;
    const f = document.createElement("iframe"), seg = u.pathname;
    if (u.hostname === "www.youtube.com") {
      u.hostname = "www.youtube-nocookie.com";
      u.searchParams.delete("autoplay");
      f.src = u.href;
    }
    else if (u.hostname === "soundcloud.com") f.src = "https://w.soundcloud.com/player/?" + new URLSearchParams({
      url: u.href,
      auto_play: "false"
    });
    else if (u.hostname === "www.mixcloud.com") f.src = "https://www.mixcloud.com/widget/iframe/?" + new URLSearchParams(
      { feed: seg, hide_cover: "1" }
    );
    else if (u.hostname === "www.deezer.com") f.src = "https://widget.deezer.com/widget/dark" + seg;
    else if (u.hostname === "music.apple.com") f.src = "https://embed.music.apple.com" + seg + u.search;
    else f.src = u.href;
    const bg = el.getAttribute("width") === "0" && el.getAttribute("height") === "0";
    f.className = "profile-player " + (bg ? "profile-player-background " : "") + el.className;
    f.style.cssText = el.style.cssText;
    if (!bg) {
      const h = +el.getAttribute("height"), w = el.getAttribute("width");
      f.height = h > 0 && h <= 1080 ? h : 200;
      if (w) f.width = w;
    }
    f.setAttribute("sandbox", "allow-scripts allow-same-origin");
    f.referrerPolicy = "strict-origin-when-cross-origin";
    f.allow = "encrypted-media; fullscreen";
    return f;
  }

  // goes through the html and drops what the site would drop
  function clean(node) {
    if (node.nodeType === 3) return document.createTextNode(node.textContent);
    if (node.nodeType !== 1) return null;
    const tag = node.localName;
    if (GONE.has(tag)) return null;
    if (tag === "iframe") return frame(node);
    const el = document.createElement(TAGS.has(tag) ? tag : "span");
    for (const a of node.attributes) {
      if (/^on/i.test(a.name) || a.name === "srcset") continue;
      if (a.name === "src") {
        if (/^https:\/\//.test(a.value)) el.setAttribute("src", a.value);
        else if (a.value.startsWith("/api/v1/media/")) el.setAttribute("src", SITE + a.value);
        continue;
      }
      if (a.name === "href") {
        if (/^https?:\/\//.test(a.value)) {
          el.setAttribute("href", a.value);
          el.target = "_blank";
          el.rel = "noopener noreferrer";
        }
        continue;
      }
      if (a.name === "style") { el.style.cssText = a.value; continue; }
      el.setAttribute(a.name, a.value);
    }
    if (tag === "img") el.referrerPolicy = "no-referrer";
    for (const c of node.childNodes) { const k = clean(c); if (k) el.append(k); }
    return el;
  }

  const parse = s => {
    const t = document.createElement("template");
    t.innerHTML = s || "";
    return t.content;
  };
  function fillIn(target, src) {
    const c = parse(src), out = [];
    for (const n of c.childNodes) { const k = clean(n); if (k) out.push(k); }
    target.replaceChildren(...out);
  }

  // only touch what changed, or players would restart on every edit
  const last = {};
  function render(d) {
    en = !!d.en;
    still.textContent = d.calm ? "*,*::before,*::after{animation:none!important;transition:none!important}" : "";
    const p = d.person || demo(), key = JSON.stringify(p) + en;
    if (last.person !== key) {
      body.innerHTML = skeleton(p);
      last.person = key;
      last.about = last.meet = last.code = null;
    }
    if (last.code !== d.code || last.about !== d.about || last.meet !== d.meet) {
      let css = "", ff = "";
      for (const part of [d.code, d.about, d.meet]) for (const st of parse(part).querySelectorAll("style")) {
        const sh = new CSSStyleSheet();
        try { sh.replaceSync(st.textContent); } catch { continue; }
        for (const r of sh.cssRules) r instanceof CSSFontFaceRule ? ff += r.cssText : css += r.cssText.replace(
          /:root/g,
          "[data-profile-layout-root]"
        ).replaceAll(
          '"/api/v1/media/',
          '"' + SITE + "/api/v1/media/"
        ) + "\n";
      }
      if (fonts.textContent !== ff) fonts.textContent = ff;
      if (s1.textContent !== css) s1.textContent = css;
    }
    const html2 = { about: d.about, meet: d.meet };
    for (const k of ["about", "meet"]) if (last[k] !== html2[k]) {
      fillIn(body.querySelector(`[data-x=${k}]`), html2[k]);
      last[k] = html2[k];
    }
    if (last.code !== d.code || d.again) {
      const box = body.querySelector("#code"), ntr = s => [...s.matchAll(
        /(?:\.ntr|s-ntr)[^{]*\{[^}]*\}|<div class="ntr">.*?<\/div>/g
      )].join();
      const now = ntr(d.code || "");
      fillIn(box, d.code);
      // the intro plays when you change the intro, not on every color tweak
      if (now === last.ntr && !d.again) box.querySelector(".ntr")?.remove();
      last.ntr = now;
      last.code = d.code;
    }
  }
  root.addEventListener("click", e => {
    const a = e.target.closest && e.target.closest("a");
    if (a && !a.target) e.preventDefault();
  });
  root.addEventListener("submit", e => e.preventDefault());

  // the preview is a canvas, like the profile inside the app: hover shows what a click opens, the click tells the editor.
  // the site's own classes, see spaceten-docs/frontend.md
  const LABELS = [["lb_contact", ".contact .heading"], ["lb_interests", ".interests-section .heading"], ["lb_links", ".table-section:not(.interests-section) .heading"],
    ["lb_blurbs", ".blurbs .heading"], ["lb_friends", ".friends:not(.st-profile-comments) .heading"], ["lb_comments", ".st-profile-comments .heading"],
    ["lb_about", ".blurbs .section:nth-child(1) .blurb-header"], ["lb_meet", ".blurbs .section:nth-child(2) .blurb-header"],
    ...["general", "music", "movies", "tv", "books", "heroes"].map((k, i) => ["lb_" + k, `.interests-table tr:nth-child(${i + 1}) .label-col`])];
  const BOX = ".blurbs,.friends,.contact,.table-section,.st-profile-box,.user-details-box,.blog-preview,.profile-bulletins,.st-profile-comments,.profile-info,.mood,.url-info";
  const BG = ".st-profile-page,main,.container,body,html";
  function target(e) {
    const path = e.composedPath().filter(n => n instanceof Element);
    // spoilers and drawers still open by hand
    if (path.some(n => n.matches("summary,iframe,audio,video"))) return null;
    for (const n of path) {
      const m = [...n.classList].join(" ").match(/\bstw-(\d+)\b/);
      if (m) return { el: n.firstElementChild ?? n, name: tr("виджет", "widget"), pick: { widget: +m[1] } };
      const lb = LABELS.find(([, sel]) => n.matches(sel));
      if (lb) return { el: n, name: tr("надпись", "label"), pick: { label: lb[0], now: n.textContent.trim().replace(/:$/, "") } };
      if (n.matches("[data-x]")) {
        const slot = n.dataset.x, empty = !n.textContent.trim() && !n.querySelector("img,iframe,video");
        return { el: n.closest(".section") || n, name: empty ? tr("написать сюда", "write here") : tr("+ добавить сюда", "+ add here"), pick: empty ? { write: slot } : { add: slot } };
      }
      if (n.matches(".profile-pic,.st-profile-name")) return { el: n, name: tr("имя и ава", "name and pic"), pick: { area: "avatar" } };
      if (n.matches(BOX)) return { el: n, name: tr("блоки", "boxes"), pick: { area: "blocks" } };
      if (n.matches(BG)) return { el: null, name: tr("фон", "background"), pick: { area: "bg" } };
    }
    return null;
  }
  const aim = document.createElement("div");
  aim.id = "aim";
  aim.hidden = true;
  aim.append(document.createElement("span"));
  document.body.append(aim);
  const look = document.createElement("style");
  look.textContent = "#aim{position:fixed;z-index:9;pointer-events:none;border:2px solid #3b78e7;border-radius:6px;background:rgba(59,120,231,.06)}#aim[hidden]{display:none}#aim span{position:absolute;left:-2px;top:-24px;padding:0 8px;border-radius:6px 6px 6px 0;background:#3b78e7;color:#fff;font:700 11px/22px Verdana,sans-serif;white-space:nowrap}#aim.under span{top:2px;left:2px;border-radius:4px}";
  document.head.append(look);
  const point = t => {
    aim.hidden = !t;
    if (!t) return;
    const r = t.el ? t.el.getBoundingClientRect() : { left: 6, top: 6, width: innerWidth - 12, height: innerHeight - 12 };
    Object.assign(aim.style, { left: r.left + "px", top: r.top + "px", width: r.width + "px", height: r.height + "px" });
    aim.firstChild.textContent = t.name;
    aim.classList.toggle("under", r.top < 26);
  };
  root.addEventListener("pointermove", e => point(target(e)));
  document.documentElement.addEventListener("pointerleave", () => point(null));
  addEventListener("scroll", () => { aim.hidden = true; }, true);
  root.addEventListener("click", e => {
    const t = target(e);
    if (!t) return;
    e.preventDefault();
    parent.postMessage({ type: "pick", ...t.pick }, location.origin);
  });
  window.addEventListener("message", e => {
    if (e.origin === location.origin && e.data && e.data.type === "render") render(e.data);
  });
  render({ code: "", about: "", meet: "" });
  parent.postMessage({ type: "ready" }, location.origin);
})();
