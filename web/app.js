(() => {
  const $ = id => document.getElementById(id);
  const el = (tag, props = {}, ...kids) => {
    const e = document.createElement(tag);
    for (const [k, v] of Object.entries(props)) k in e && k !== "list" ? e[k] = v : e.setAttribute(k, v);
    e.append(...kids.filter(k => k != null));
    return e;
  };
  const DEF = { bg_mode: "color", bg1: "#dfe9f7", bg2: "#ffffff", bg3: "#c9dcf5", bg_angle: 160, bg_move: false, bg_image: "", bg_fit: "cover", bg_dim: 0, pattern: "none", pattern_color: "#ffffff", pattern_a: 30, pattern_size: 40, text: "#1b2430", link: "#1d4ed8", hover: "#0b8f5a", accent: "#4f8ff0", accent2: "#1d4ed8", head_text: "#ffffff", border: "#4f8ff0", panel: "#ffffff", panel_a: 92, card: "#ffffff", card_a: 80, width: 810, radius: 10, border_w: 1, border_style: "solid", glow: 0, blur: 0, columns: "classic", hide_url: false, hide_blog: false, header_mode: "theme", header_image: "", nav_style: "bar", banner_image: "", banner_h: 150, card_style: "flat", head_style: "solid", head_upper: false, head_size: 110, head_space: 0, font_body: "Verdana", font_head: "Verdana", font_size: 100, name_fx: "none", name_size: 26, avatar_shape: "square", avatar_size: 160, avatar_frame: "none", avatar_anim: "none", friends_same: false, fx: "none", fx_color: "#ffffff", fx_density: 4, fx_speed: 5, fx_glyph: "★", fx_front: false, scanlines: false, vignette: false, cursor: "none", cursor_color: "#4f8ff0", cursor_url: "", icons: "none", hover_fx: "none", stickers: [], widgets: [], custom_css: "", live_base: "" };
  const FONTS = ["Verdana", "Tahoma", "Arial", "Comic Sans MS", "Georgia", "Courier New", "Impact", "Nunito", "Rubik", "Comfortaa", "Exo 2", "Russo One", "Press Start 2P", "Pixelify Sans", "JetBrains Mono", "Caveat", "Pacifico", "Lobster", "Marck Script", "Old Standard TT", "Cormorant Garamond", "PT Serif", "Ruslan Display", "Rubik Glitch", "Rubik Wet Paint", "Rubik Bubbles", "Rubik Vinyl", "Unbounded", "Oswald", "Neucha", "Tektur", "Golos Text"];
  const O = s => s.split("|").map(x => x.split("="));
  const TABS = [
    ["ready", "Готовые"], ["cat", "Каталог"], ["wid", "Виджеты"],
    ["color", "Цвета", [["text", "Текст", "c"], ["link", "Ссылки", "c"], ["hover", "Ссылка под мышью", "c"], ["accent", "Главный цвет", "c"], ["accent2", "Второй цвет", "c"], ["head_text", "Текст заголовков", "c"], ["border", "Рамки", "c"], ["panel", "Подложка", "c"], ["panel_a", "Плотность подложки", "r", 0, 100], ["card", "Блоки", "c"], ["card_a", "Плотность блоков", "r", 0, 100]]],
    ["bg", "Фон", [["bg_mode", "Вид", "s", O("color=Цвет|gradient=Переход цветов|image=Картинка")], ["bg1", "Цвет", "c"], ["bg2", "Цвет 2", "c", t => t.bg_mode === "gradient"], ["bg3", "Цвет 3", "c", t => t.bg_mode === "gradient"], ["bg_angle", "Угол", "r", 0, 360, t => t.bg_mode === "gradient"], ["bg_move", "Переливается", "b", t => t.bg_mode === "gradient"], ["bg_image", "Ссылка на картинку", "u", t => t.bg_mode === "image"], ["bg_fit", "Размер", "s", O("cover=На весь экран|tile=Плиткой|contain=Целиком"), t => t.bg_mode === "image"], ["bg_dim", "Затемнить", "r", 0, 95, t => t.bg_mode === "image"], ["pattern", "Узор", "s", O("none=Нет|dots=Точки|grid=Сетка|stripes=Полосы|checks=Клетка|stars=Звёзды|hearts=Сердца|crosses=Кресты")], ["pattern_color", "Цвет узора", "c", t => t.pattern !== "none"], ["pattern_a", "Заметность", "r", 0, 100, t => t.pattern !== "none"], ["pattern_size", "Размер узора", "r", 8, 160, t => t.pattern !== "none"]]],
    ["page", "Страница", [["width", "Ширина", "r", 640, 1200], ["columns", "Колонки", "s", O("classic=Как обычно|swap=Поменять местами|single=В одну")], ["radius", "Скругление", "r", 0, 40], ["border_w", "Толщина рамки", "r", 0, 8], ["border_style", "Рамка", "s", O("solid=Сплошная|dashed=Штрихи|dotted=Точки|double=Двойная|ridge=Объёмная|outset=Выпуклая")], ["glow", "Свечение", "r", 0, 60], ["blur", "Размытие за стеклом", "r", 0, 30], ["header_mode", "Шапка сайта", "s", O("theme=В цвет темы|site=Обычная")], ["header_image", "Картинка шапки", "u", t => t.header_mode === "theme"], ["nav_style", "Меню", "s", O("bar=Полоса|pills=Кнопки|center=По центру"), t => t.header_mode === "theme"], ["banner_image", "Баннер (ссылка)", "u"], ["banner_h", "Высота баннера", "r", 60, 400, t => t.banner_image], ["hide_url", "Убрать адрес", "b"], ["hide_blog", "Убрать записи блога", "b"]]],
    ["blocks", "Блоки", [["card_style", "Вид блоков", "s", O("flat=Ровные|glass=Стекло|neon=Неон|bevel=Объёмные|dashed=Пунктир|paper=Бумага|none=Без подложки")], ["head_style", "Заголовки", "s", O("solid=Заливка|gradient=Переход|glass=Глянец|outline=Контур|underline=Подчёркнутые|win=Окно|terminal=Консоль|center=По центру")], ["head_upper", "Заглавными", "b"], ["head_size", "Размер заголовков", "r", 80, 180], ["head_space", "Между букв", "r", 0, 8], ["icons", "Значки", "s", O("none=Цветные|tint=В цвет темы|mono=Серые|dark=Чёрные|light=Белые")], ["hover_fx", "Под мышью", "s", O("none=Ничего|lift=Приподнять|glow=Подсветить|tilt=Наклонить")]]],
    ["font", "Шрифты", [["font_body", "Основной", "f"], ["font_head", "Заголовки", "f"], ["font_size", "Размер текста", "r", 75, 140]], "Подойдёт любое название с Google Fonts, просто впишите его."],
    ["ava", "Имя и фото", [["name_fx", "Имя", "s", O("none=Обычное|accent=Главный цвет|gradient=Переход|rainbow=Радуга|neon=Неон|glitch=Помехи|retro=Объём")], ["name_size", "Размер имени", "r", 14, 64], ["avatar_shape", "Форма фото", "s", O("square=Квадрат|round=Скруглённая|circle=Круг|blob=Капля|hex=Шестиугольник|star=Звезда|heart=Сердце")], ["avatar_size", "Размер фото", "r", 90, 240], ["avatar_frame", "Рамка фото", "s", O("none=Нет|solid=Кольцо|gradient=Переход|neon=Неон|polaroid=Полароид")], ["avatar_anim", "Движение", "s", O("none=Нет|spin=Крутится|float=Парит|pulse=Дышит|glitch=Помехи|hue=Меняет цвет")], ["friends_same", "Друзья такой же формы", "b"]]],
    ["fx", "Эффекты", [["fx", "Частицы", "s", O("none=Нет|snow=Снег|rain=Дождь|stars=Звёзды|bubbles=Пузыри|petals=Лепестки|hearts=Сердечки|fireflies=Светлячки|pixels=Пиксели|matrix=Матрица|glyph=Свой символ")], ["fx_glyph", "Символ", "t", t => t.fx === "glyph"], ["fx_color", "Цвет", "c", t => t.fx !== "none"], ["fx_density", "Сколько", "r", 1, 10, t => t.fx !== "none"], ["fx_speed", "Скорость", "r", 1, 10, t => t.fx !== "none"], ["fx_front", "Поверх страницы", "b", t => t.fx !== "none"], ["scanlines", "Полосы экрана", "b"], ["vignette", "Тёмные края", "b"], ["cursor", "Курсор", "s", O("none=Обычный|arrow=Стрелка|pixel=Пиксельный|heart=Сердце|star=Звезда|sword=Меч|cross=Крест|url=Своя картинка")], ["cursor_color", "Цвет курсора", "c", t => !["none", "url"].includes(t.cursor)], ["cursor_url", "Картинка курсора", "u", t => t.cursor === "url"]]],
    ["stick", "Наклейки"], ["css", "Свой CSS"]
  ];
  const SLOT = ["slot", "Где показать", "s", O("about=About me|meet=Who I'd like to meet")];
  const SLOT3 = ["slot", "Где показать", "s", O("about=About me|meet=Who I'd like to meet|code=Внизу страницы")];
  const LIVE = ["live", "Обновлять само", "b"];
  const KINDS = {
    music: ["Плеер", { url: "", title: "", artist: "", cover: "", skin: "vinyl", mode: "open", autoplay: false, repeat: true }, [["url", "Ссылка на трек", "u"], ["@music", "Найти трек", "go"], ["skin", "Вид", "s", O("vinyl=Пластинка|amp=Плеер 2000-х|tape=Кассета|pod=Карманный плеер|glas=Стекло|aero=Аэро|term=Консоль")], ["mode", "Как играет", "s", O("open=Плеер на виду|drawer=По кнопке|hidden=Фоном (только YouTube)")], ["title", "Название", "t"], ["artist", "Исполнитель", "t"], ["cover", "Обложка", "u"], ["autoplay", "Включать сразу", "b"], ["repeat", "По кругу", "b"]], "YouTube, Spotify, SoundCloud, Deezer, Mixcloud, Apple Music. Официальные клипы YouTube на spaceten часто не играют: если справа «Видео недоступно», возьмите трек с канала «… - Topic» или из Spotify."],
    github: ["GitHub", { q: "", title: "", heat: true, count: 3, live: false }, [["q", "Ник", "t"], ["@github", "Загрузить", "go"], ["title", "Заголовок", "t"], ["heat", "График за год", "b"], ["count", "Репозиториев", "r", 0, 6], LIVE]],
    telegram: ["Telegram", { q: "", title: "", post: true, live: false }, [["q", "Канал", "t"], ["@telegram", "Загрузить", "go"], ["title", "Заголовок", "t"], ["post", "Последний пост", "b"], LIVE]],
    discord: ["Discord", { q: "", title: "", live: false }, [["q", "Приглашение", "t"], ["@discord", "Загрузить", "go"], ["title", "Заголовок", "t"], LIVE]],
    steam: ["Steam", { q: "", title: "", live: false }, [["q", "Профиль", "t"], ["@steam", "Загрузить", "go"], ["title", "Заголовок", "t"], LIVE]],
    links: ["Соцсети", { title: "", items: [{ label: "Telegram", url: "", icon: "telegram" }] }, [["title", "Заголовок", "t"], ["items", "Ссылки", "i", [["label", "название"], ["url", "https://…"], ["icon", "значок"]]]], "Значок — название сервиса латиницей: telegram, github, tiktok, vk."],
    text: ["Текст", { title: "", text: "Привет! Это мой профиль.", plain: false }, [["title", "Заголовок", "t"], ["text", "Текст", "a"], ["plain", "Без рамки", "b"]]],
    shelf: ["Полка обложек", { title: "Любимое", items: [{ url: "", label: "" }] }, [["title", "Заголовок", "t"], ["items", "Обложки", "i", [["url", "картинка https://…"], ["label", "подпись"]]]]],
    gallery: ["Галерея", { title: "", items: [{ url: "" }] }, [["title", "Заголовок", "t"], ["items", "Картинки", "i", [["url", "картинка https://…"]]]]],
    bars: ["Шкалы", { title: "Статы", items: [{ label: "Сон", value: 20 }, { label: "Кофе", value: 95 }] }, [["title", "Заголовок", "t"], ["items", "Шкалы", "i", [["label", "название"], ["value", "%", "number"]]]]],
    tags: ["Метки", { title: "", text: "игры, музыка, аниме" }, [["title", "Заголовок", "t"], ["text", "Через запятую", "a"]]],
    quote: ["Цитата", { text: "", title: "" }, [["text", "Цитата", "a"], ["title", "Автор", "t"]]],
    marquee: ["Бегущая строка", { text: "★ добро пожаловать ★", speed: 5 }, [["text", "Текст", "t"], ["speed", "Скорость", "r", 1, 20]]],
    spoiler: ["Спойлер", { title: "Открыть", text: "" }, [["title", "Надпись", "t"], ["text", "Что внутри", "a"]]],
    html: ["Свой HTML", { text: "" }, [["text", "Код", "a"]]]
  };

  const clone = o => JSON.parse(JSON.stringify(o));
  const norm = t => {
    const o = clone(DEF);
    for (const k in DEF) if (t && typeof t[k] === typeof DEF[k] && Array.isArray(t[k]) === Array.isArray(DEF[k])) o[k] = clone(t[k]);
    o.widgets = o.widgets.filter(w => w && (KINDS[w.kind] || (w.kind === "tpl" && w.data && Array.isArray(w.data.fields))));
    return o;
  };
  let T, tab = "ready", built = null, person = null, ready = false, view = "pc", presets = [], catalog = null, openW = -1;
  try { T = norm(JSON.parse(localStorage.theme || "null")); } catch { T = norm(null); }
  const back = [], fwd = [];
  let snap = JSON.stringify(T);

  const toast = s => { $("toast").textContent = s; $("toast").className = "on"; clearTimeout(toast.t); toast.t = setTimeout(() => $("toast").className = "", 3200); };
  const api = async (u, o) => { let r; try { r = await (await fetch(u, o)).json(); } catch { throw new Error("программа не отвечает: проверьте, что её окно открыто"); } if (!r.ok) throw new Error(r.error); return r.data; };

  let timer, histTimer, seq = 0;
  function changed(redraw) {
    if (redraw) draw();
    clearTimeout(timer);
    timer = setTimeout(build, 130);
    clearTimeout(histTimer);
    histTimer = setTimeout(keep, 500);
  }
  function keep() {
    const s = JSON.stringify(T);
    if (s === snap) return;
    back.push(snap); if (back.length > 80) back.shift();
    fwd.length = 0; snap = s;
    try { localStorage.theme = s; } catch {}
    hist();
  }
  const hist = () => { $("undo").disabled = !back.length; $("redo").disabled = !fwd.length; };
  function step(from, to) {
    keep();
    if (!from.length) return;
    to.push(snap); snap = from.pop(); T = norm(JSON.parse(snap));
    try { localStorage.theme = snap; } catch {}
    hist(); draw(); build();
  }
  async function build() {
    const n = ++seq;
    try {
      const b = await api("/api/build", { method: "POST", body: JSON.stringify(T) });
      if (n !== seq) return;
      built = b;
    } catch (e) { $("notes").textContent = e.message; $("notes").className = "bad"; return; }
    show();
    const worst = built.notes.find(x => x.level === "bad") || built.notes[0];
    $("notes").textContent = worst ? worst.text : "";
    $("notes").title = built.notes.map(x => x.text).join("\n");
    $("notes").className = worst ? worst.level : "";
    $("meter").textContent = built.stats.map(s => `${{ code: "Код", about: "About", meet: "Meet" }[s.id]} ${Math.round(s.len / s.max * 100)}%`).join(" · ");
  }
  const show = () => { if (ready && built) $("frame").contentWindow.postMessage({ type: "render", code: built.code, about: built.about, meet: built.meet, person }, location.origin); };
  addEventListener("message", e => { if (e.origin === location.origin && e.data.type === "ready") { ready = true; show(); } });

  function fit() {
    const s = $("stage"), f = $("frame"), w = view === "pc" ? 1280 : 390;
    const k = Math.min(1, s.clientWidth / w);
    f.style.width = w + "px"; f.style.height = s.clientHeight / k + "px";
    f.style.transform = `scale(${k}) translateX(-50%)`;
  }
  new ResizeObserver(fit).observe($("stage"));

  function field(o, f, after) {
    const [key, label, type] = f, rest = f.slice(3);
    const cond = rest.find(x => typeof x === "function");
    if (cond && !cond(o)) return null;
    const refresh = TABS.some(t => Array.isArray(t[2]) && t[2].includes(f) && t[2].some(x => x.some(y => typeof y === "function")));
    const set = (v, r) => { o[key] = v; changed(r); };
    const wrap = (input, wide) => el("label", { className: "f" + (wide ? " wide" : "") }, el("span", {}, label), input);
    if (type === "c") {
      const hex = el("input", { value: o[key] || "#000000", maxLength: 7, spellcheck: false }), sw = el("input", { type: "color", value: o[key] || "#000000" });
      sw.oninput = () => { hex.value = sw.value; set(sw.value); };
      hex.oninput = () => { const v = (hex.value[0] === "#" ? "" : "#") + hex.value.trim(); if (/^#[0-9a-f]{6}$/i.test(v)) { sw.value = v; set(v.toLowerCase()); } };
      return wrap(el("div", { className: "r" }, sw, hex));
    }
    if (type === "b") return wrap(el("input", { type: "checkbox", checked: !!o[key], onchange: e => set(e.target.checked) }));
    if (type === "r") { const out = el("output", {}, String(o[key])); return wrap(el("div", { className: "r" }, el("input", { type: "range", min: rest[0], max: rest[1], value: o[key], oninput: e => { out.textContent = e.target.value; set(+e.target.value); } }), out)); }
    if (type === "s") { const s = el("select", { onchange: e => set(e.target.value, refresh) }, ...rest[0].map(([v, t]) => el("option", { value: v }, t))); s.value = o[key] || rest[0][0][0]; return wrap(s); }
    if (type === "f") { const i = el("input", { value: o[key], onchange: e => set(e.target.value.trim() || "Verdana") }); i.setAttribute("list", "fonts"); i.onfocus = () => i.select(); return wrap(i); }
    if (type === "a") return wrap(el("textarea", { value: o[key] || "", rows: 4, oninput: e => set(e.target.value) }), true);
    if (type === "go") return el("div", { className: "f" }, el("span"), el("button", { onclick: e => pull(o, key.slice(1), e.target, after) }, label));
    if (type === "i") return items(o, key, label, rest[0]);
    return wrap(el("input", { value: o[key] || "", placeholder: type === "u" ? "https://…" : "", oninput: e => set(e.target.value), onchange: () => refresh && draw() }), type === "u");
  }
  function items(o, key, label, cols) {
    const box = el("div");
    o[key].forEach((it, i) => box.append(el("div", { className: "it" }, ...cols.map(([k, ph, ty]) => el("input", { type: ty || "text", placeholder: ph, value: it[k] ?? "", oninput: e => { it[k] = ty ? +e.target.value : e.target.value; changed(); } })), el("button", { title: "Удалить", onclick: () => { o[key].splice(i, 1); changed(true); } }, "×"))));
    box.append(el("div", { className: "it" }, el("button", { onclick: () => { o[key].push({}); changed(true); } }, "+ строка")));
    return box;
  }
  async function pull(w, kind, btn) {
    const q = kind === "music" ? w.url : w.q;
    if (!q) return toast("Сначала впишите ссылку или ник");
    btn.disabled = true; const was = btn.textContent; btn.textContent = "Загружаю…";
    try {
      const d = await api(`/api/${kind}?q=` + encodeURIComponent(q));
      if (kind === "music") { w.title = d.title || w.title; w.artist = d.artist || ""; w.cover = d.cover || ""; } else w.data = d;
      changed(true);
    } catch (e) { toast(e.message); btn.disabled = false; btn.textContent = was; }
  }

  const FT = { color: "c", image: "u", link: "u", music: "u", text: "t" };
  function widgetBox(w, i) {
    const k = KINDS[w.kind], name = w.kind === "tpl" ? w.data.title : k[0] + (w.title ? ": " + w.title : "");
    const move = d => { const j = i + d; if (j < 0 || j >= T.widgets.length) return; [T.widgets[i], T.widgets[j]] = [T.widgets[j], T.widgets[i]]; openW = openW === i ? j : openW; changed(true); };
    const box = el("div", { className: "w" + (w.off ? " off" : "") }, el("div", { className: "h" },
      el("b", { onclick: () => { openW = openW === i ? -1 : i; draw(); } }, name),
      el("button", { title: "Выше", onclick: () => move(-1) }, "↑"), el("button", { title: "Ниже", onclick: () => move(1) }, "↓"),
      el("button", { onclick: () => { w.off = !w.off; changed(true); } }, w.off ? "вкл" : "выкл"),
      el("button", { title: "Удалить", onclick: () => { T.widgets.splice(i, 1); openW = -1; changed(true);  } }, "×")));
    if (openW !== i) return box;
    const b = el("div", { className: "b" });
    if (w.kind === "tpl") {
      w.values ||= {};
      b.append(el("p", { className: "hint" }, "Автор: ", el("a", { href: w.data.source || "#", target: "_blank", rel: "noopener" }, w.data.author || "неизвестен")));
      const vals = new Proxy(w.values, { get: (t, p) => p in t ? t[p] : w.data.fields.find(f => f.key === p)?.value });
      for (const f of w.data.fields) b.append(field(vals, [f.key, f.label, FT[f.type] || "t"]));
      if ((w.data.fonts || []).length) b.append(field(w, ["fonts", "Шрифт автора", "b"]));
      if (w.data.html) b.append(field(w, SLOT3));
      b.append(el("button", { onclick: () => { w.values = {}; changed(true); } }, "Вернуть как у автора"));
    } else {
      if (k[3]) b.append(el("p", { className: "hint" }, k[3]));
      for (const f of [...k[2], SLOT]) { const n = field(w, f); if (n) b.append(n); }
    }
    box.append(b);
    return box;
  }

  const row = (name, small, lead, go) => el("button", { className: "row", onclick: go }, ...(lead || []), el("span", {}, name), small ? el("small", {}, small) : null);
  const strip = (s, name, go) => {
    const b = row(name, "", null, go);
    for (const k of ["bg1", "panel", "text", "accent", "accent2"]) { const i = el("i"); i.style.background = s[k]; b.append(i); }
    return b;
  };
  function style(set) {
    const keepW = { widgets: T.widgets.filter(w => !(w.kind === "tpl" && w.data.type === "theme")), stickers: T.stickers, live_base: T.live_base, custom_css: T.custom_css };
    T = norm({ ...DEF, ...set, ...keepW }); changed(true);
  }
  function random() {
    const R = n => Math.floor(Math.random() * n), pick = a => a[R(a.length)], h = R(360), dark = Math.random() < .55, h2 = (h + pick([30, 150, 180, 210, 330])) % 360;
    const hsl = (h, s, l) => { const a = s / 100 * Math.min(l, 100 - l) / 100, f = n => { const k = (n + h / 30) % 12; return Math.round(255 * (l / 100 - a * Math.max(-1, Math.min(k - 3, 9 - k, 1)))).toString(16).padStart(2, "0"); }; return "#" + f(0) + f(8) + f(4); };
    const opt = (t, k) => pick(TABS.find(x => x[0] === t)[2].find(x => x[0] === k)[3])[0];
    style({ bg_mode: pick(["color", "gradient", "gradient"]), bg1: hsl(h, 45, dark ? 9 : 86), bg2: hsl(h2, 45, dark ? 20 : 94), bg3: hsl(h, 50, dark ? 14 : 80), bg_angle: R(360), pattern: pick(["none", "none", opt("bg", "pattern")]), pattern_color: hsl(h2, 60, 60), pattern_a: 18, pattern_size: 30 + R(60), panel: hsl(h, 35, dark ? 12 : 98), panel_a: 70 + R(30), card: hsl(h, 30, dark ? 17 : 99), card_a: 75, text: hsl(h, 25, dark ? 93 : 14), link: hsl(h2, 75, dark ? 76 : 34), hover: hsl(h, 80, dark ? 82 : 28), accent: hsl(h2, 62, 42), accent2: hsl(h, 60, 30), border: hsl(h2, 50, dark ? 50 : 62), head_text: "#ffffff", radius: pick([0, 4, 10, 16, 24]), card_style: opt("blocks", "card_style"), head_style: pick(["solid", "gradient", "glass", "win", "center"]), font_head: pick(FONTS), font_body: pick(["Verdana", "Nunito", "Rubik", "Comfortaa", "PT Serif", "Golos Text"]), avatar_shape: opt("ava", "avatar_shape"), avatar_frame: opt("ava", "avatar_frame"), name_fx: opt("ava", "name_fx"), fx: pick(["none", opt("fx", "fx")]), fx_color: hsl(h2, 80, dark ? 80 : 60), fx_density: 2 + R(4), glow: pick([0, 0, 12, 24]) });
  }

  const PAGES = {
    ready(p) {
      p.append(el("div", { className: "go" }, el("button", { onclick: random }, "Случайная"), el("button", { onclick: () => style({}) }, "С нуля")));
      p.append(...presets.map(x => strip(x.set, x.name, () => style(x.set))));
      const pal = catalog && catalog.palettes || [];
      if (pal.length) p.append(el("h3", {}, "Палитры с сайта"), ...pal.map((s, i) => strip(s, String(i + 1), () => style(s))));
    },
    cat(p) {
      if (!catalog) return void p.append(el("p", { className: "hint" }, "Каталог не загрузился. Остальное работает и без него."));
      const box = el("div"), q = el("input", { placeholder: "Поиск", value: PAGES.q || "" });
      const kind = el("select", {}, ...[["", "Всё"], ["theme", "Темы"], ["widget", "Виджеты"]].map(([v, t]) => el("option", { value: v }, t)));
      kind.value = PAGES.k || "";
      const list = () => {
        PAGES.q = q.value; PAGES.k = kind.value;
        const s = q.value.toLowerCase(), a = catalog.items.filter(i => (!kind.value || i.type === kind.value) && (!s || (i.title + " " + i.author + " " + (i.tags || []).join(" ")).toLowerCase().includes(s)));
        box.replaceChildren(...a.map(i => row(i.title, i.author, [i.preview ? el("img", { src: i.preview, alt: "", loading: "lazy" }) : el("div", { className: "no" })], e => add(i, e.currentTarget))));
        if (!a.length) box.replaceChildren(el("p", { className: "hint" }, "Ничего не нашлось."));
      };
      q.oninput = list; kind.onchange = list; list();
      p.append(el("div", { className: "it" }, q, kind), box, el("p", { className: "hint" }, `Обновлено ${catalog.updated.split("-").reverse().join(".")}`));
    },
    wid(p) {
      const add = el("select", { onchange: e => { const k = e.target.value; T.widgets.push({ kind: k, slot: "about", ...clone(KINDS[k][1]) }); openW = T.widgets.length - 1; changed(true); } }, el("option", { value: "", disabled: true, selected: true }, "Добавить…"), ...Object.entries(KINDS).map(([k, v]) => el("option", { value: k }, v[0])));
      p.append(add);
      p.append(...T.widgets.map(widgetBox));
      if (T.widgets.some(w => w.live)) p.append(el("h3", {}, "Чтобы карточки обновлялись сами, запустите программу на своём сервере с https. Без него вставляется снимок данных."), field(T, ["live_base", "Адрес сервера", "u"]));
    },
    stick(p) {
      p.append(el("p", { className: "hint" }, "Картинки по бокам страницы. На телефоне скрыты."), el("div", { className: "go" }, el("button", { onclick: () => { T.stickers.push({ url: "", side: T.stickers.length % 2 ? "right" : "left", offset: 2, top: 20, size: 160, rot: 0, anim: "float" }); changed(true); } }, "+ Наклейка")));
      T.stickers.forEach((s, i) => p.append(el("div", { className: "w" }, el("div", { className: "h" }, el("b", {}, "Наклейка " + (i + 1)), el("button", { title: "Удалить", onclick: () => { T.stickers.splice(i, 1); changed(true); } }, "×")), el("div", { className: "b" }, ...[["url", "Ссылка на картинку", "u"], ["side", "Сторона", "s", O("left=Слева|right=Справа")], ["offset", "От края", "r", 0, 60], ["top", "Сверху", "r", 0, 95], ["size", "Размер", "r", 20, 600], ["rot", "Поворот", "r", -180, 180], ["anim", "Движение", "s", O("none=Нет|float=Парит|sway=Качается|spin=Крутится")]].map(f => field(s, f))))));
    },
    css(p) {
      p.append( el("label", { className: "f wide" }, el("textarea", { rows: 22, spellcheck: false, value: T.custom_css, oninput: e => { T.custom_css = e.target.value; changed(); } })));
    }
  };
  async function add(i, btn) {
    btn.disabled = true;
    try {
      const d = await api("/api/catalog/item?id=" + i.id);
      if (d.type === "theme") T.widgets = T.widgets.filter(w => !(w.kind === "tpl" && w.data.type === "theme"));
      T.widgets.push({ kind: "tpl", slot: d.type === "theme" ? "code" : "about", data: d, values: {} });
      openW = T.widgets.length - 1; tab = "wid"; changed(true);
      
    } catch (e) { toast(e.message); btn.disabled = false; }
  }

  function draw() {
    $("tabs").replaceChildren(...TABS.map(([id, name]) => el("button", { className: id === tab ? "on" : "", onclick: () => { tab = id; draw(); $("panel").scrollTop = 0; } }, name)));
    const p = $("panel"), y = p.scrollTop, t = TABS.find(x => x[0] === tab);
    p.replaceChildren();
    if (PAGES[tab]) PAGES[tab](p);
    else {
      if (t[3]) p.append(el("p", { className: "hint" }, t[3]));
      if (T.widgets.some(w => w.kind === "tpl" && !w.off && w.data.type === "theme") && tab !== "fx") p.append(el("p", { className: "hint" }, "Надета тема из каталога: она настраивается во вкладке «Виджеты»."));
      for (const f of t[2]) { const n = field(T, f); if (n) p.append(n); }
    }
    p.scrollTop = y;
  }

  const copy = async (s, btn) => {
    try { await navigator.clipboard.writeText(s); } catch { const a = btn.closest(".out").querySelector("textarea"); a.select(); document.execCommand("copy"); }
    btn.textContent = "Скопировано"; setTimeout(() => btn.textContent = "Скопировать", 1800);
  };
  $("code").onclick = async () => {
    await build();
    if (!built) return;
    $("issues").replaceChildren(...built.notes.map(n => el("div", { className: "iss " + n.level }, n.text)));
    $("fields").replaceChildren(...built.stats.filter(s => s.len).map(s => el("div", { className: "out" }, el("div", { className: "t" }, el("b", {}, s.label), el("small", {}, `${s.len} / ${s.max}`), el("button", { onclick: e => copy(built[s.id], e.target) }, "Скопировать")), el("textarea", { readOnly: true, value: built[s.id] }))));
    $("out").showModal();
  };
  $("close").onclick = () => $("out").close();
  $("undo").onclick = () => step(back, fwd);
  $("redo").onclick = () => step(fwd, back);
  $("save").onclick = () => { const a = el("a", { href: URL.createObjectURL(new Blob([JSON.stringify(T, null, 1)], { type: "application/json" })), download: "spaceten-theme.json" }); a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 5000); };
  $("open").onclick = () => $("file").click();
  $("file").onchange = async e => { const f = e.target.files[0]; e.target.value = ""; if (!f) return; try { T = norm(JSON.parse(await f.text())); openW = -1; changed(true); } catch { toast("Это не файл темы"); } };
  async function load() {
    const q = $("nick").value.trim();
    if (!q) { person = null; localStorage.removeItem("nick"); return show(); }
    try { person = await api("/api/profile?q=" + encodeURIComponent(q)); localStorage.nick = q; show(); } catch (e) { toast("Профиль: " + e.message); }
  }
  $("nick").onchange = load;
  $("nick").value = localStorage.nick || "";
  document.querySelectorAll("[data-v]").forEach(b => b.onclick = () => { view = b.dataset.v; document.querySelectorAll("[data-v]").forEach(x => x.classList.toggle("on", x === b)); fit(); });
  document.body.append(el("datalist", { id: "fonts" }, ...FONTS.map(f => el("option", { value: f }))));
  draw(); hist(); build(); fit();
  if ($("nick").value) load();
  Promise.allSettled([fetch("/api/presets").then(r => r.json()).then(x => presets = x), api("/api/catalog").then(x => catalog = x)]).then(draw);
})();
