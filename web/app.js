(() => {
  const $ = id => document.getElementById(id);
  // inside spaceten web desktop the editor sits right next to your real profile: that page is the preview,
  // and saving goes through the app
  const DESK = !!window.ipc && location.hostname === "studio.localhost";
  // the friendly look is on everywhere now, the app only adds its own layout on top
  document.documentElement.classList.add("fx");
  const tell = m => window.ipc.postMessage(JSON.stringify({ t: "studio", ...m }));
  if (DESK) {
    document.documentElement.classList.add("desk");
    // one editor, a few accounts: someone else's unsaved work shouldn't show up in yours
    const q = new URLSearchParams(location.search), who = q.get("a") || "";
    if (localStorage.desk !== who) {
      localStorage.clear();
      localStorage.desk = who;
    }
    // language, size and updates belong to the app here
    if (q.get("l")) P.lang = q.get("l");
    Object.assign(P, { zoom: "100", upd: false });
    night.onchange = null;
  }
  // small line icons for the app's version. drawn in the text color
  const ICONS = {
    themes: '<path d="M8 2a6 6 0 1 0 0 12c1.1 0 1.5-.8 1-1.6-.5-.9 0-1.9 1.1-1.9H12a2 2 0 0 0 2-2C14 4.6 11.3 2 8 2z"/><circle cx="5" cy="7.5" r=".9"/><circle cx="8" cy="5" r=".9"/><circle cx="11" cy="7" r=".9"/>',
    wid: '<rect x="2.5" y="2.5" width="4.5" height="4.5" rx="1"/><rect x="9" y="2.5" width="4.5" height="4.5" rx="1"/><rect x="2.5" y="9" width="4.5" height="4.5" rx="1"/><rect x="9" y="9" width="4.5" height="4.5" rx="1"/>',
    look: '<path d="M2.5 4.5h11M2.5 11.5h11"/><circle cx="6" cy="4.5" r="1.7"/><circle cx="10" cy="11.5" r="1.7"/>',
    undo: '<path d="M6 3 2.5 6.5 6 10M3 6.5h6.5a3.5 3.5 0 0 1 0 7H7"/>',
    redo: '<path d="M10 3l3.5 3.5L10 10M13 6.5H6.5a3.5 3.5 0 0 0 0 7H9"/>',
    more: '<circle cx="3.5" cy="8" r=".6"/><circle cx="8" cy="8" r=".6"/><circle cx="12.5" cy="8" r=".6"/>',
    shut: '<path d="M4 4l8 8M12 4l-8 8"/>',
    set: '<circle cx="8" cy="8" r="2.2"/><path d="M8 1.8v1.8M8 12.4v1.8M1.8 8h1.8M12.4 8h1.8M3.6 3.6l1.3 1.3M11.1 11.1l1.3 1.3M3.6 12.4l1.3-1.3M11.1 4.9l1.3-1.3"/>',
    pc: '<rect x="2" y="3" width="12" height="8" rx="1"/><path d="M6 14h4M8 11v3"/>',
    find: '<circle cx="7" cy="7" r="4.5"/><path d="M10.4 10.4 14 14"/>',
    phone: '<rect x="4.5" y="1.8" width="7" height="12.4" rx="1.5"/><path d="M7.3 12h1.4"/>'
  };
  const ico = d => {
    const s = document.createElement("span");
    s.className = "ico";
    s.innerHTML = `<svg viewBox="0 0 16 16" aria-hidden="true">${d}</svg>`;
    return s;
  };

  // the app's colors: its card is our background, its background is our fields
  const skin = c => {
    if (!c || !c.text) return;
    const r = document.documentElement;
    const map = { bg: c.card, tx: c.text, mu: c.muted, ln: c.line, fl: c.bg, rs: c.raised, lk: c.link };
    for (const [k, v] of Object.entries(map)) r.style.setProperty("--" + k, v);
    r.dataset.ui = c.dark ? "dark" : "light";
  };

  // makes an element. kids that are null just get skipped
  const el = (tag, props = {}, ...kids) => {
    const e = document.createElement(tag);
    for (const [k, v] of Object.entries(props)) k in e && k !== "list" ? e[k] = v : e.setAttribute(k, v);
    e.append(...kids.filter(k => k != null));
    return e;
  };

  // a blank theme. rust falls back to the same stuff if something's missing
  const DEF = {
    bg_mode: "color",
    bg1: "#dfe9f7",
    bg2: "#ffffff",
    bg3: "#c9dcf5",
    bg_angle: 160,
    bg_move: false,
    bg_image: "",
    bg_fit: "cover",
    bg_dim: 0,
    pattern: "none",
    pattern_color: "#ffffff",
    pattern_a: 30,
    pattern_size: 40,
    text: "#1b2430",
    link: "#1d4ed8",
    hover: "#0b8f5a",
    accent: "#4f8ff0",
    accent2: "#1d4ed8",
    head_text: "#ffffff",
    border: "#4f8ff0",
    panel: "#ffffff",
    panel_a: 92,
    card: "#ffffff",
    card_a: 80,
    width: 810,
    radius: 10,
    border_w: 1,
    border_style: "solid",
    glow: 0,
    blur: 0,
    columns: "classic",
    hide_url: false,
    hide_blog: false,
    hide_bulletins: false,
    header_mode: "theme",
    header_image: "",
    nav_style: "bar",
    banner_image: "",
    banner_h: 150,
    card_style: "flat",
    head_style: "solid",
    head_upper: false,
    head_size: 110,
    head_space: 0,
    font_body: "Verdana",
    font_head: "Verdana",
    font_size: 100,
    name_fx: "none",
    name_size: 26,
    avatar_shape: "square",
    avatar_size: 160,
    avatar_frame: "none",
    avatar_anim: "none",
    friends_same: false,
    fx: "none",
    fx_color: "#ffffff",
    fx_density: 4,
    fx_speed: 5,
    fx_glyph: "★",
    fx_front: false,
    scanlines: false,
    vignette: false,
    cursor: "none",
    cursor_color: "#4f8ff0",
    cursor_url: "",
    icons: "none",
    hover_fx: "none",
    icon_set: "none",
    icon_color: "#4f8ff0",
    icon_urls: [{ url: "" }],
    img_fx: "none",
    img_hover: true,
    ava_over: "none",
    ava_over_url: "",
    ava_over_size: 125,
    friend_style: "none",
    card_image: "",
    long_box: "none",
    long_h: 400,
    taskbar: false,
    logo_image: "",
    nav_sep: "none",
    noise: "none",
    noise_a: 25,
    sel_fx: false,
    scroll_fx: false,
    intro: "none",
    intro_text: "",
    intro_image: "",
    intro_color: "#101010",
    intro_secs: 2,
    lb_contact: "",
    lb_interests: "",
    lb_links: "",
    lb_blurbs: "",
    lb_friends: "",
    lb_comments: "",
    lb_about: "",
    lb_meet: "",
    lb_general: "",
    lb_music: "",
    lb_movies: "",
    lb_tv: "",
    lb_books: "",
    lb_heroes: "",
    stickers: [],
    widgets: [],
    custom_css: "",
    live_base: ""
  };
  const FONTS = [
    "Verdana", "Tahoma", "Arial", "Comic Sans MS", "Georgia", "Courier New", "Impact", "Nunito", "Rubik", "Comfortaa",
    "Exo 2", "Russo One", "Press Start 2P", "Pixelify Sans", "JetBrains Mono", "Caveat", "Pacifico", "Lobster",
    "Marck Script", "Old Standard TT", "Cormorant Garamond", "PT Serif", "Ruslan Display", "Rubik Glitch",
    "Rubik Wet Paint", "Rubik Bubbles", "Rubik Vinyl", "Unbounded", "Oswald", "Neucha", "Tektur", "Golos Text"
  ];

  // "a=name|b=other name" → options for a select
  const O = s => s.split("|").map(x => x.split("="));

  // the interface is written in russian, english comes from the table in lang.js
  const lang = P.lang === "auto" ? (navigator.language.startsWith("ru") ? "ru" : "en") : P.lang;
  const t = s => lang === "en" ? EN[s] ?? s : s;

  // for names glued together like "theme: picture 2"
  const part = s => s.split(": ").map(x => {
    const m = x.match(/^(.*?)( \d+)?$/);
    return EN[x] ? t(x) : t(m[1]) + (m[2] || "");
  }).join(": ");

  // everything in the style tab. field: [key, label, type, ...extras], a function at the end means "only show when"
  const TABS = [
    [
      "color",
      "цвета",
      [
        ["text", "текст", "c"],
        ["link", "ссылки", "c"],
        ["accent", "главный цвет", "c"],
        ["accent2", "второй цвет", "c"],
        ["panel", "подложка", "c"],
        ["card", "блоки", "c"],
        ["hover", "ссылка под мышкой", "c"],
        ["head_text", "текст заголовков", "c"],
        ["border", "рамки", "c"],
        ["panel_a", "плотность подложки", "r", 0, 100],
        ["card_a", "плотность блоков", "r", 0, 100]
      ]
    ],
    [
      "bg",
      "фон",
      [
        ["bg_mode", "какой", "s", O("color=цвет|gradient=градиент|image=картинка")],
        ["bg1", "цвет", "c"],
        ["bg2", "цвет 2", "c", t => t.bg_mode === "gradient"],
        ["bg3", "цвет 3", "c", t => t.bg_mode === "gradient"],
        ["bg_move", "переливается", "b", t => t.bg_mode === "gradient"],
        ["bg_image", "ссылка на картинку", "u", t => t.bg_mode === "image"],
        ["bg_dim", "затемнить", "r", 0, 95, t => t.bg_mode === "image"],
        [
          "pattern",
          "узор",
          "s",
          O(
            "none=без узора|dots=точки|grid=сетка|stripes=полосы|checks=клетка|stars=звёзды|hearts=сердечки|crosses=кресты|web=паутина"
          )
        ],
        ["bg_angle", "угол", "r", 0, 360, t => t.bg_mode === "gradient"],
        ["bg_fit", "размер", "s", O("cover=на весь экран|tile=плиткой|contain=целиком"), t => t.bg_mode === "image"],
        ["pattern_color", "цвет узора", "c", t => t.pattern !== "none"],
        ["pattern_a", "заметность узора", "r", 0, 100, t => t.pattern !== "none"],
        ["pattern_size", "размер узора", "r", 8, 160, t => t.pattern !== "none"]
      ]
    ],
    [
      "font",
      "шрифты",
      [["font_body", "основной", "f"], ["font_head", "заголовки", "f"], ["font_size", "размер текста", "r", 75, 140]],
      "подойдёт любой шрифт с google fonts, просто впиши название"
    ],
    [
      "ava",
      "имя и ава",
      [
        [
          "name_fx",
          "имя",
          "s",
          O("none=обычное|accent=главный цвет|gradient=градиент|rainbow=радуга|neon=неон|glitch=глитч|retro=ретро")
        ],
        [
          "avatar_shape",
          "форма авы",
          "s",
          O("square=квадрат|round=скруглённая|circle=круг|blob=капля|hex=шестиугольник|star=звезда|heart=сердце")
        ],
        ["avatar_size", "размер авы", "r", 90, 240],
        [
          "avatar_frame",
          "рамка авы",
          "s",
          O("none=без рамки|solid=кольцо|gradient=градиент|neon=неон|polaroid=полароид")
        ],
        ["name_size", "размер имени", "r", 14, 64],
        [
          "avatar_anim",
          "движение авы",
          "s",
          O("none=стоит на месте|spin=крутится|float=парит|pulse=дышит|glitch=глитчит|hue=меняет цвет")
        ],
        [
          "ava_over",
          "украшение авы",
          "s",
          O(
            "none=без него|lace=кружево|hearts=сердечки|stars=звёзды|flowers=цветы|thorns=шипы|ears=ушки|url=своя картинка"
          )
        ],
        ["ava_over_url", "картинка с прозрачной серединой", "u", t => t.ava_over === "url"],
        ["ava_over_size", "размер украшения", "r", 100, 170, t => t.ava_over !== "none"],
        ["friends_same", "друзья такой же формы", "b"],
        [
          "friend_style",
          "карточки друзей",
          "s",
          O("none=обычные|polaroid=полароиды|wanted=плакаты wanted|pins=на кнопках")
        ],
        [
          "img_fx",
          "фильтр на фотках",
          "s",
          O("none=без фильтра|gray=чёрно-белые|tint=в цвет темы|sepia=старое фото|ink=чернила|dim=приглушённые")
        ],
        ["img_hover", "под мышкой обычные", "b", t => t.img_fx !== "none"]
      ]
    ],
    [
      "blocks",
      "блоки",
      [
        [
          "card_style",
          "вид блоков",
          "s",
          O(
            "flat=ровные|glass=стекло|neon=неон|bevel=объёмные|dashed=пунктир|paper=бумага|window=пиксельное окно|none=без подложки"
          )
        ],
        [
          "head_style",
          "заголовки",
          "s",
          O(
            "solid=заливка|gradient=градиент|glass=глянец|outline=контур|underline=подчёркнутые|win=окошко|terminal=консоль|center=по центру|xp=окно xp|pixel=пиксельные|file=папка с делом"
          )
        ],
        ["card_image", "картинка внутри блоков", "u"],
        [
          "icon_set",
          "значки у кнопок",
          "s",
          O(
            "none=обычные|hearts=сердечки|stars=звёзды|bows=бантики|flowers=цветы|paws=лапки|skulls=черепа|crosses=кресты|bats=летучие мыши|pixel=пиксельные|url=свои картинки"
          )
        ],
        ["icon_color", "цвет значков", "c", t => !["none", "url"].includes(t.icon_set)],
        ["icon_urls", "картинки по порядку", "i", [["url", "картинка https://…"]], t => t.icon_set === "url"],
        ["radius", "скругление", "r", 0, 40],
        ["glow", "свечение", "r", 0, 60],
        ["border_w", "толщина рамки", "r", 0, 8],
        [
          "border_style",
          "рамка",
          "s",
          O("solid=сплошная|dashed=штрихи|dotted=точки|double=двойная|ridge=объёмная|outset=выпуклая")
        ],
        ["head_upper", "заголовки капсом", "b"],
        ["head_size", "размер заголовков", "r", 80, 180],
        ["head_space", "между букв", "r", 0, 8],
        ["blur", "размытие под стеклом", "r", 0, 30],
        [
          "long_box",
          "прокрутка внутри",
          "s",
          O("none=нигде|comments=у комментов|blurbs=у блока обо мне|all=у всех длинных")
        ],
        ["long_h", "высота с прокруткой", "r", 120, 900, t => t.long_box !== "none"],
        ["taskbar", "кнопки внизу, как панель задач", "b"],
        ["icons", "цвет обычных значков", "s", O("none=цветные|tint=в цвет темы|mono=серые|dark=чёрные|light=белые")],
        ["hover_fx", "блок под мышкой", "s", O("none=ничего|lift=приподнимается|glow=светится|tilt=наклоняется")]
      ]
    ],
    [
      "page",
      "страница и шапка",
      [
        ["width", "ширина", "r", 640, 1200],
        ["columns", "колонки", "s", O("classic=как обычно|swap=поменять местами|single=в одну")],
        ["banner_image", "баннер (ссылка на картинку)", "u"],
        ["banner_h", "высота баннера", "r", 60, 400, t => t.banner_image],
        ["header_mode", "шапка сайта", "s", O("theme=в цвет темы|site=обычная")],
        ["header_image", "картинка шапки", "u", t => t.header_mode === "theme"],
        ["nav_style", "меню", "s", O("bar=полоса|pills=кнопки|center=по центру"), t => t.header_mode === "theme"],
        ["logo_image", "свой логотип", "u"],
        ["nav_sep", "между пунктами меню", "s", O("none=палочка|✦=✦|✧=✧|★=★|♥=♥|♡=♡|✝=✝|☾=☾|❖=❖|•=•|✿=✿|⚡=⚡")],
        ["hide_url", "убрать адрес", "b"],
        ["hide_blog", "убрать блог", "b"],
        ["hide_bulletins", "убрать бюллетени", "b"]
      ]
    ],
    [
      "fx",
      "эффекты и курсор",
      [
        [
          "fx",
          "что летает",
          "s",
          O(
            "none=ничего|snow=снег|rain=дождь|stars=звёзды|bubbles=пузыри|petals=лепестки|hearts=сердечки|fireflies=светлячки|pixels=пиксели|matrix=матрица|glyph=свой символ"
          )
        ],
        ["fx_glyph", "символ", "t", t => t.fx === "glyph"],
        ["fx_color", "цвет", "c", t => t.fx !== "none"],
        [
          "cursor",
          "курсор",
          "s",
          O(
            "none=обычный|arrow=стрелка|pixel=пиксельный|heart=сердце|star=звезда|sword=меч|cross=крест|url=своя картинка"
          )
        ],
        ["cursor_color", "цвет курсора", "c", t => !["none", "url"].includes(t.cursor)],
        ["cursor_url", "картинка курсора", "u", t => t.cursor === "url"],
        ["noise", "помехи", "s", O("none=без помех|grain=зерно|vhs=кассета|static=рябь")],
        ["noise_a", "сила помех", "r", 5, 80, t => t.noise !== "none"],
        ["sel_fx", "выделение в цвет темы", "b"],
        ["scroll_fx", "полоса прокрутки в цвет темы", "b"],
        ["fx_density", "сколько", "r", 1, 10, t => t.fx !== "none"],
        ["fx_speed", "скорость", "r", 1, 10, t => t.fx !== "none"],
        ["fx_front", "поверх страницы", "b", t => t.fx !== "none"],
        ["scanlines", "полосы старого экрана", "b"],
        ["vignette", "тёмные края", "b"]
      ]
    ],
    [
      "intro",
      "заставка на входе",
      [
        [
          "intro",
          "какая",
          "s",
          O("none=без заставки|curtain=занавес|blinds=шторки|circle=круг|fade=растворяется|tv=старый телек")
        ],
        ["intro_text", "надпись", "t", t => t.intro !== "none"],
        ["intro_color", "цвет", "c", t => t.intro !== "none"],
        ["intro_image", "картинка на весь экран", "u", t => t.intro !== "none"],
        ["intro_secs", "сколько секунд ждать", "r", 1, 8, t => t.intro !== "none"]
      ],
      "показывается один раз, когда человек зашёл в профиль, и сама открывается"
    ],
    [
      "labels",
      "свои надписи",
      [
        ["lb_contact", "contacting", "t"],
        ["lb_interests", "interests", "t"],
        ["lb_links", "links", "t"],
        ["lb_blurbs", "blurbs", "t"],
        ["lb_friends", "friend space", "t"],
        ["lb_comments", "friends comments", "t"],
        ["lb_about", "about me", "t"],
        ["lb_meet", "who i'd like to meet", "t"],
        ["lb_general", "general", "t"],
        ["lb_music", "music", "t"],
        ["lb_movies", "movies", "t"],
        ["lb_tv", "television", "t"],
        ["lb_books", "books", "t"],
        ["lb_heroes", "heroes", "t"]
      ],
      "впиши, что показывать вместо надписей сайта. пустое останется как было"
    ],
    ["css", "свой css"]
  ];

  // the "all in russian" button puts these in
  const WORDS = {
    "lb_contact": "связаться", "lb_interests": "интересы", "lb_links": "ссылки", "lb_blurbs": "обо мне",
    "lb_friends": "друзья", "lb_comments": "комментарии", "lb_about": "о себе", "lb_meet": "с кем хочу познакомиться",
    "lb_general": "увлечения", "lb_music": "музыка", "lb_movies": "кино", "lb_tv": "сериалы", "lb_books": "книги",
    "lb_heroes": "герои"
  };

  // these hide under "more settings" so the list doesn't look scary
  const RARE = new Set(
    "hover head_text border panel_a card_a bg_angle bg_fit pattern_color pattern_a pattern_size name_size avatar_anim friends_same border_w border_style head_upper head_size head_space blur icons hover_fx header_mode header_image nav_style hide_url hide_blog hide_bulletins fx_density fx_speed fx_front scanlines vignette ava_over_size friend_style img_hover long_box long_h taskbar nav_sep noise_a sel_fx scroll_fx logo_image icon_color slot live plain artist cover autoplay repeat fonts offset rot".split(" ")
  );
  const SLOT = ["slot", "где показать", "s", O("about=about me|meet=who i'd like to meet")];
  const SLOT3 = ["slot", "где показать", "s", O("about=about me|meet=who i'd like to meet|code=внизу страницы")];
  const LIVE = ["live", "обновлять само", "b"];
  const TITLE = ["title", "заголовок", "t"], TITLE2 = ["title", "заголовок", "t", "rare"];

  // widgets: kind → [name, defaults, fields, what it does, hint]
  const KINDS = {
    music: [
      "плеер",
      { url: "", title: "", artist: "", cover: "", skin: "vinyl", mode: "open", autoplay: false, repeat: true },
      [
        ["url", "ссылка на трек", "u", "go"],
        [
          "skin",
          "вид",
          "s",
          O("vinyl=пластинка|amp=плеер из 2000-х|tape=кассета|pod=карманный|glas=стекло|aero=аэро|term=консоль")
        ],
        ["mode", "как играет", "s", O("open=плеер на виду|drawer=по кнопке|hidden=фоном (только youtube)")],
        ["title", "название", "t", "rare"],
        ["artist", "исполнитель", "t"],
        ["cover", "обложка", "u"],
        ["autoplay", "включать сразу", "b"],
        ["repeat", "по кругу", "b"]
      ],
      "музыка в профиле",
      "кинь ссылку с youtube, spotify, soundcloud, deezer, mixcloud или apple music. клипы с youtube на spaceten часто не играют: если справа «видео недоступно», возьми трек с канала «… - topic» или из spotify"
    ],
    links: [
      "соцсети",
      { title: "", items: [{ label: "telegram", url: "", icon: "telegram" }] },
      [TITLE, ["items", "ссылки", "i", [["label", "название"], ["url", "https://…"], ["icon", "значок"]]]],
      "кнопки на твои странички",
      "значок — это название сервиса латиницей: telegram, github, tiktok, vk"
    ],
    telegram: [
      "телеграм-канал",
      { q: "", title: "", post: true, live: false },
      [["q", "канал", "t", "go"], ["post", "последний пост", "b"], TITLE2, LIVE],
      "подписчики и свежий пост",
      "впиши @канал или ссылку"
    ],
    github: [
      "гитхаб",
      { q: "", title: "", heat: true, count: 3, live: false },
      [
        ["q", "ник", "t", "go"],
        ["heat", "график за год", "b"],
        ["count", "сколько проектов", "r", 0, 6],
        TITLE2,
        LIVE
      ],
      "проекты и график за год",
      "впиши ник с github"
    ],
    discord: [
      "дискорд",
      { q: "", title: "", live: false },
      [["q", "инвайт", "t", "go"], TITLE2, LIVE],
      "карточка твоего сервера",
      "впиши ссылку-приглашение на сервер"
    ],
    steam: [
      "стим",
      { q: "", title: "", live: false },
      [["q", "профиль", "t", "go"], TITLE2, LIVE],
      "профиль и во что играешь",
      "впиши ссылку на профиль, он должен быть открытым"
    ],
    lastfm: [
      "last.fm",
      { q: "", title: "", count: 3 },
      [["q", "ник", "t", "go"], ["count", "сколько треков", "r", 1, 10], TITLE2],
      "что ты сейчас слушаешь",
      "впиши ник с last.fm. треки обновляются сами, карточку рисует сторонний сервис"
    ],
    anime: [
      "аниме",
      { q: "", title: "", show: "fav", count: 6 },
      [
        ["q", "профиль", "t", "go"],
        ["show", "что показать", "s", O("fav=любимое|now=смотрю сейчас")],
        ["count", "сколько тайтлов", "r", 0, 12],
        TITLE2
      ],
      "список с shikimori или anilist",
      "впиши ссылку на профиль shikimori или anilist"
    ],
    presence: [
      "дискорд-статус",
      { q: "", title: "" },
      [["q", "твой id в дискорде", "t", "go"], TITLE2],
      "во что играешь и что слушаешь прямо сейчас",
      "сначала зайди на сервер discord.gg/lanyard, он и рисует карточку. id: настройки → расширенные → режим разработчика, потом пкм по себе → копировать id"
    ],
    films: [
      "letterboxd",
      { q: "", title: "", count: 4 },
      [["q", "ник", "t", "go"], ["count", "сколько фильмов", "r", 1, 12], TITLE2],
      "последние фильмы с оценками",
      "впиши ник или ссылку на профиль letterboxd"
    ],
    bluesky: [
      "bluesky",
      { q: "", title: "", post: true },
      [["q", "ник", "t", "go"], ["post", "последний пост", "b"], TITLE2],
      "подписчики и свежий пост",
      "впиши ник вроде name.bsky.social или ссылку на профиль"
    ],
    chess: [
      "шахматы",
      { q: "", title: "" },
      [["q", "ник", "t", "go"], TITLE2],
      "рейтинг в пуле, блице и рапиде",
      "впиши ник или ссылку с chess.com или lichess"
    ],
    minecraft: [
      "minecraft",
      { q: "", title: "" },
      [["q", "ник", "t", "go"], TITLE2],
      "твой скин во весь рост",
      "впиши ник из лицензии. сменишь скин в игре — он сам сменится и в профиле"
    ],
    date: [
      "отсчёт",
      { title: "новый год", date: new Date().getFullYear() + 1 + "-01-01" },
      [["title", "до чего", "t"], ["date", "дата", "d"]],
      "сколько осталось до даты",
      "считает само, даже если программа закрыта. надпись всегда на английском, её рисует сторонний сервис"
    ],
    text: [
      "текст",
      { title: "", text: "привет! это мой профиль", plain: false },
      [TITLE, ["text", "текст", "a"], ["plain", "без рамки", "b"]],
      "расскажи о себе"
    ],
    shelf: [
      "полка обложек",
      { title: "любимое", items: [{ url: "", label: "" }] },
      [TITLE, ["items", "обложки", "i", [["url", "картинка https://…"], ["label", "подпись"]]]],
      "альбомы, фильмы, игры"
    ],
    gallery: [
      "галерея",
      { title: "", items: [{ url: "" }] },
      [TITLE, ["items", "картинки", "i", [["url", "картинка https://…"]]]],
      "твои картинки сеткой"
    ],
    blink: [
      "блинки",
      {
        title: "",
        look: "blink",
        items: [{ label: "★ люблю музыку ★", url: "" }, { label: "не кормить после полуночи", url: "" }]
      },
      [
        TITLE,
        ["look", "вид", "s", O("blink=мигают|mark=марки")],
        ["items", "плашки", "i", [["label", "надпись"], ["url", "или картинка https://…"]]]
      ],
      "мелкие плашки, как на старых сайтах",
      "впиши текст или кинь ссылку на готовую картинку, например 88×31"
    ],
    bars: [
      "шкалы",
      { title: "статы", items: [{ label: "сон", value: 20 }, { label: "кофе", value: 95 }] },
      [TITLE, ["items", "шкалы", "i", [["label", "название"], ["value", "%", "number"]]]],
      "статы как в игре"
    ],
    tags: [
      "теги",
      { title: "", text: "игры, музыка, аниме" },
      [TITLE, ["text", "через запятую", "a"]],
      "интересы одним списком"
    ],
    quote: [
      "цитата",
      { text: "", title: "" },
      [["text", "цитата", "a"], ["title", "автор", "t"]],
      "чьи-то мудрые слова"
    ],
    marquee: [
      "бегущая строка",
      { text: "★ добро пожаловать ★", speed: 5 },
      [["text", "текст", "t"], ["speed", "скорость", "r", 1, 20]],
      "как на старых сайтах"
    ],
    spoiler: [
      "спойлер",
      { title: "открыть", text: "" },
      [["title", "надпись", "t"], ["text", "что внутри", "a"]],
      "текст под кнопкой"
    ],
    html: ["свой html", { text: "" }, [["text", "код", "a"]], "если шаришь"]
  };

  const clone = o => JSON.parse(JSON.stringify(o));

  // whatever comes from a file or storage gets cleaned up here, junk never gets into the theme
  const norm = t => {
    const o = clone(DEF);
    for (const k in DEF) if (t && typeof t[k] === typeof DEF[k] && Array.isArray(t[k]) === Array.isArray(DEF[k])) o[k] = clone(t[k]);
    o.widgets = o.widgets.filter(w => w && (KINDS[w.kind] || (w.kind === "tpl" && w.data && Array.isArray(w.data.fields))));
    return o;
  };

  // T is the theme you're working on
  let addSlot = "", T, tab = "themes", built = null, person = null, ready = false, view = "pc", presets = [], catalog = null, openW = -1, openS = "color";
  try { T = norm(JSON.parse(localStorage.theme || "null")); } catch { T = norm(null); }
  const back = [], fwd = [];
  let snap = JSON.stringify(T);

  // small message at the bottom
  const toast = s => {
    $("toast").textContent = s;
    $("toast").className = "on";
    clearTimeout(toast.t);
    toast.t = setTimeout(() => $("toast").className = "", 3200);
  };
  const api = async (u, o = {}) => {
    let r;
    try {
      r = await (await fetch(u, { ...o, headers: { ...o.headers, "X-Lang": lang } })).json();
    } catch { throw new Error(t("программа не отвечает, перезапусти её")); }
    if (!r.ok) throw new Error(r.error);
    return r.data;
  };

  // call changed() after every edit: rebuilds the code and remembers the step for undo
  let timer, histTimer, seq = 0;
  function changed(redraw) {
    if (redraw) draw();
    clearTimeout(timer);
    timer = setTimeout(build, 130);
    clearTimeout(histTimer);
    histTimer = setTimeout(keep, 500);
  }

  // saves the theme and pushes the old one to undo
  function keep() {
    const s = JSON.stringify(T);
    if (s === snap) return;
    back.push(snap); if (back.length > 80) back.shift();
    fwd.length = 0; snap = s;
    try { localStorage.theme = s; } catch {}
    stash();
    hist();
  }
  const hist = () => { $("undo").disabled = !back.length; $("redo").disabled = !fwd.length; };

  // undo and redo are the same thing in different directions
  function step(from, to) {
    keep();
    if (!from.length) return;
    to.push(snap); snap = from.pop(); T = norm(JSON.parse(snap));
    try { localStorage.theme = snap; } catch {}
    stash();
    hist(); draw(); build();
  }

  // rust builds the code, we show it and the warnings. if you type fast, old answers get ignored
  async function build() {
    const n = ++seq;
    try {
      // in the app the page gets marks, so a click on it knows which widget it hit
      // the preview gets marks too: a click on it knows which widget it hit
      const b = await api("/api/build", { method: "POST", body: JSON.stringify({ ...T, __mark: true }) });
      if (n !== seq) return;
      built = b;
    } catch (e) {
      $("notes").textContent = e.message;
      $("notes").className = "bad";
      return;
    }
    show();
    const worst = built.notes.find(x => x.level === "bad") || built.notes[0];
    $("notes").textContent = worst ? worst.text : "";
    $("notes").title = built.notes.map(x => x.text).join("\n");
    $("notes").className = worst ? worst.level : "";
    const used = Math.round(Math.max(...built.stats.map(s => s.len / s.max)) * 100);
    $("meter").textContent = `${t("место в профиле")}: ${used}%`;
    $("meter").style.setProperty("--used", Math.min(used, 100) + "%");
    $("meter").classList.toggle("full", used > 90);
    $("meter").title = built.stats.map(s => `${s.label}: ${s.len} / ${s.max}`).join("\n");
  }

  // sends the result to the preview
  const show = again => {
    if (DESK) {
      // nothing picked yet: the page shows your profile as it is
      const now = JSON.stringify(T);
      if (now === JSON.stringify(norm(null))) return tell({ do: "draft", same: true, dirty: false });
      return built && tell({ do: "draft", code: built.code, about: built.about, meet: built.meet, dirty: now !== localStorage.clean });
    }
    if (ready && built) $("frame").contentWindow.postMessage(
      {
        type: "render",
        code: built.code,
        about: built.about,
        meet: built.meet,
        person,
        en: lang === "en",
        calm: P.calm,
        again: again === true
      },
      location.origin
    );
  };
  addEventListener("message", e => {
    if (e.origin !== location.origin) return;
    if (e.data.type === "ready") { ready = true; show(); }
    // a click on the profile in the preview: open what it was
    if (e.data.type === "pick") pick(e.data);
  });

  // the preview is always real size, we just scale it to fit
  function fit() {
    if (DESK) return;
    const s = $("stage"), f = $("frame"), w = view === "pc" ? 1280 : 390;
    const k = Math.min(1, s.clientWidth / w);
    f.style.width = w + "px"; f.style.height = s.clientHeight / k + "px";
    f.style.transform = `scale(${k}) translateX(-50%)`;
  }
  new ResizeObserver(fit).observe($("stage"));

  // one setting. c color, b checkbox, r slider, s select, f font, a big text, d date, i list, u link, t text
  function field(o, f) {
    const [key, label, type] = f, rest = f.slice(3);
    const cond = rest.find(x => typeof x === "function");
    if (cond && !cond(o)) return null;
    const refresh = TABS.some(s => s[2] && s[2].includes(f) && s[2].some(x => x.some(y => typeof y === "function")));
    const set = (v, r) => { o[key] = v; changed(r); };
    const wrap = (input, wide) => el(
      "label",
      { className: "f" + (wide ? " wide" : "") },
      el("span", {}, part(label)),
      input
    );
    if (type === "c") {
      const hex = el(
        "input",
        { value: o[key] || "#000000", maxLength: 7, spellcheck: false }
      ), sw = el("input", { type: "color", value: o[key] || "#000000" });
      sw.oninput = () => { hex.value = sw.value; set(sw.value); };
      hex.oninput = () => {
        const v = (hex.value[0] === "#" ? "" : "#") + hex.value.trim();
        if (/^#[0-9a-f]{6}$/i.test(v)) { sw.value = v; set(v.toLowerCase()); }
      };
      return wrap(el("div", { className: "r" }, sw, hex));
    }
    if (type === "b") return wrap(el(
      "input",
      { type: "checkbox", checked: !!o[key], onchange: e => set(e.target.checked, key === "live") }
    ));
    if (type === "r") {
      const out = el("output", {}, String(o[key]));
      return wrap(el(
        "div",
        { className: "r" },
        el(
          "input",
          {
            type: "range",
            min: rest[0],
            max: rest[1],
            value: o[key],
            oninput: e => { out.textContent = e.target.value; set(+e.target.value); }
          }
        ),
        out
      ));
    }
    if (type === "s") {
      const s = el(
        "select",
        { onchange: e => set(e.target.value, refresh) },
        ...rest[0].map(([v, n]) => el("option", { value: v }, t(n)))
      );
      s.value = o[key] || rest[0][0][0];
      return wrap(s);
    }
    if (type === "f") {
      const i = el("input", { value: o[key], onchange: e => set(e.target.value.trim() || "Verdana") });
      i.setAttribute("list", "fonts");
      i.onfocus = () => i.select();
      return wrap(i);
    }
    if (type === "a") return wrap(
      el("textarea", { value: o[key] || "", rows: 4, oninput: e => set(e.target.value) }),
      true
    );
    if (type === "d") return wrap(el(
      "input",
      {
        type: "date",
        value: o[key] || "",
        min: "1970-01-01",
        max: "2200-12-31",
        onchange: e => e.target.value && set(e.target.value)
      }
    ));
    if (type === "i") return items(o, key, rest[0]);
    const go = rest[0] === "go";
    return wrap(
      el(
        "input",
        {
          value: o[key] || "",
          placeholder: type === "u" ? "https://…" : "",
          oninput: e => set(e.target.value),
          onchange: e => go ? pull(o, e.target) : refresh && draw()
        }
      ),
      type === "u" || go
    );
  }

  // list of things like links or tags
  function items(o, key, cols) {
    const box = el("div");
    o[key].forEach((it, i) => box.append(el(
      "div",
      { className: "it" },
      ...cols.map(([k, ph, ty]) => el(
        "input",
        {
          type: ty || "text",
          placeholder: t(ph),
          value: it[k] ?? "",
          oninput: e => { it[k] = ty ? +e.target.value : e.target.value; changed(); }
        }
      )),
      el("button", { title: t("удалить"), onclick: () => { o[key].splice(i, 1); changed(true); } }, "×")
    )));
    box.append(el(
      "div",
      { className: "it" },
      el("button", { onclick: () => { o[key].push({}); changed(true); } }, t("+ ещё"))
    ));
    return box;
  }

  // remembers which "more settings" are open, redraws would close them
  const opened = new Set();
  function fill(box, o, list, id) {
    const rare = f => RARE.has(f[0]) || f[3] === "rare";
    for (const f of list.filter(f => !rare(f))) { const n = field(o, f); if (n) box.append(n); }
    const b = list.filter(rare).map(f => field(o, f)).filter(Boolean);
    if (b.length) box.append(el(
      "details",
      { className: "more", open: opened.has(id), ontoggle: e => opened[e.target.open ? "add" : "delete"](id) },
      el("summary", {}, t("ещё настройки")),
      ...b
    ));
  }

  // dropped a link or a nick? go get the data for the card
  async function pull(w, input) {
    const music = w.kind === "music", now = () => (music ? w.url : w.q).trim(), q = now();
    if (!q) return;
    const tag = input.closest(".f").firstChild, was = tag.textContent;
    tag.textContent = t("загружаю…");
    try {
      const d = await api(`/api/${w.kind}?q=` + encodeURIComponent(q));
      if (now() !== q) return;
      if (music) {
        w.title = d.title || "";
        w.artist = d.artist || "";
        w.cover = d.cover || "";
      } else w.data = d;
      changed(true);
    } catch (e) { tag.textContent = was; toast(e.message); }
  }

  // field types from the catalog → ours
  const FT = { color: "c", image: "u", link: "u", music: "u", text: "t" };
  const isTheme = w => w.kind === "tpl" && w.data.type === "theme";

  // a widget in the list. click the name to open it
  function widgetBox(w, i) {
    const k = KINDS[w.kind], theme = isTheme(w), name = w.kind === "tpl" ? (theme ? t("тема") + ": " : "") + w.data.title : t(k[0]) + (w.title ? ": " + w.title : "");
    const move = d => {
      let j = i + d;
      while (T.widgets[j] && isTheme(T.widgets[j])) j += d;
      if (!T.widgets[j]) return;
      [T.widgets[i], T.widgets[j]] = [T.widgets[j], T.widgets[i]];
      openW = openW === i ? j : openW;
      changed(true);
    };
    const btn = (s, tip, go) => el("button", { title: t(tip), onclick: go }, s);
    const box = el("div", { className: "w" + (w.off ? " off" : "") }, el("div", { className: "h" },
      el("b", { onclick: () => { openW = openW === i ? -1 : i; draw(); } }, (openW === i ? "− " : "+ ") + name),
      ...(theme ? [] : [
        btn("↑", "выше", () => move(-1)),
        btn("↓", "ниже", () => move(1)),
        btn(t(w.off ? "показать" : "скрыть"), "", () => { w.off = !w.off; changed(true); })
      ]),
      btn(theme ? t("снять") : "×", theme ? "" : "удалить", () => {
        T.widgets.splice(i, 1);
        openW = -1;
        changed(true);
      })));
    if (openW !== i) return box;
    const b = el("div", { className: "b" });
    if (w.kind === "tpl") {
      w.values ||= {};
      b.append(el(
        "p",
        { className: "hint" },
        t("сделал") + " ",
        el(
          "a",
          { href: w.data.source || "#", target: "_blank", rel: "noopener" },
          w.data.author || t("кто-то с сайта")
        )
      ));
      const vals = new Proxy(
        w.values,
        { get: (o, p) => p in o ? o[p] : w.data.fields.find(f => f.key === p)?.value }
      );
      for (const f of w.data.fields) b.append(field(vals, [f.key, f.label, FT[f.type] || "t"]));
      const extra = [];
      if ((w.data.fonts || []).length) extra.push(["fonts", "шрифт автора", "b"]);
      if (w.data.html) extra.push(SLOT3);
      fill(b, w, extra, "w" + i);
      b.append(el("button", { onclick: () => { w.values = {}; changed(true); } }, t("вернуть как у автора")));
    } else {
      if (k[4]) b.append(el("p", { className: "hint" }, t(k[4])));
      fill(b, w, [...k[2], SLOT], "w" + i);
    }
    box.append(b);
    return box;
  }

  // one line you can click
  const row = (name, small, lead, go) => el(
    "button",
    { className: "row", onclick: go },
    ...(lead || []),
    el("span", {}, name),
    small ? el("small", {}, small) : null
  );

  // same line but with the theme's colors on the right
  const strip = (s, name, go) => {
    const b = row(name, "", null, go);
    for (const k of ["bg1", "panel", "text", "accent", "accent2"]) {
      const i = el("i");
      i.style.background = s[k];
      b.append(i);
    }
    return b;
  };

  // puts on another look. your widgets, stickers and css stay
  function style(set) {
    const keepW = {
      widgets: T.widgets.filter(w => !(w.kind === "tpl" && w.data.type === "theme")),
      stickers: T.stickers,
      live_base: T.live_base,
      custom_css: T.custom_css
    };
    const own = Object.fromEntries(Object.entries(set).map(([k, v]) => [
      k,
      k.startsWith("lb_") || k === "intro_text" ? t(v) : v
    ]));
    T = norm({ ...DEF, ...own, ...keepW }); changed(true);
  }

  // the "surprise me" button. colors are random but text stays readable
  function random() {
    const R = n => Math.floor(Math.random() * n), pick = a => a[R(a.length)], h = R(360), dark = Math.random() < .55, h2 = (h + pick([30, 150, 180, 210, 330])) % 360;
    const hsl = (h, s, l) => {
      const a = s / 100 * Math.min(l, 100 - l) / 100, f = n => {
        const k = (n + h / 30) % 12;
        return Math.round(255 * (l / 100 - a * Math.max(
          -1,
          Math.min(k - 3, 9 - k, 1)
        ))).toString(16).padStart(2, "0");
      };
      return "#" + f(0) + f(8) + f(4);
    };
    const opt = (t, k) => pick(TABS.find(x => x[0] === t)[2].find(x => x[0] === k)[3])[0];
    style({
      bg_mode: pick(["color", "gradient", "gradient"]),
      bg1: hsl(h, 45, dark ? 9 : 86),
      bg2: hsl(h2, 45, dark ? 20 : 94),
      bg3: hsl(h, 50, dark ? 14 : 80),
      bg_angle: R(360),
      pattern: pick(["none", "none", opt("bg", "pattern")]),
      pattern_color: hsl(h2, 60, 60),
      pattern_a: 18,
      pattern_size: 30 + R(60),
      panel: hsl(h, 35, dark ? 12 : 98),
      panel_a: 70 + R(30),
      card: hsl(h, 30, dark ? 17 : 99),
      card_a: 75,
      text: hsl(h, 25, dark ? 93 : 14),
      link: hsl(h2, 75, dark ? 76 : 34),
      hover: hsl(h, 80, dark ? 82 : 28),
      accent: hsl(h2, 62, 42),
      accent2: hsl(h, 60, 30),
      border: hsl(h2, 50, dark ? 50 : 62),
      head_text: "#ffffff",
      radius: pick([0, 4, 10, 16, 24]),
      card_style: opt("blocks", "card_style"),
      head_style: pick(["solid", "gradient", "glass", "win", "center"]),
      font_head: pick(FONTS),
      font_body: pick(["Verdana", "Nunito", "Rubik", "Comfortaa", "PT Serif", "Golos Text"]),
      avatar_shape: opt("ava", "avatar_shape"),
      avatar_frame: opt("ava", "avatar_frame"),
      name_fx: opt("ava", "name_fx"),
      fx: pick(["none", opt("fx", "fx")]),
      fx_color: hsl(h2, 80, dark ? 80 : 60),
      fx_density: 2 + R(4),
      glow: pick([0, 0, 12, 24])
    });
  }

  // a section that folds
  const group = (id, name, make) => {
    const b = el(
      "div",
      { className: "w" },
      el(
        "button",
        { className: openS === id ? "s on" : "s", onclick: () => { openS = openS === id ? "" : id; draw(); } },
        el("i", { className: "sign" }, openS === id ? "− " : "+ "),
        t(name)
      )
    );
    if (openS === id) {
      const d = el("div", { className: "b" });
      make(d);
      b.append(d);
    }
    return b;
  };

  // what you typed in search, so it survives a redraw
  const found = {};
  const shelf = (p, type) => {
    if (!catalog) return void p.append(el(
      "p",
      { className: "hint" },
      t("каталог не загрузился, остальное работает и без него")
    ));
    const box = el("div", { className: "tiles shots" }), q = el("input", { placeholder: t("поиск"), value: found[type] || "" });
    const list = () => {
      found[type] = q.value;
      const s = q.value.toLowerCase(), a = catalog.items.filter(i => i.type === type && (
        !s || (i.title + " " + i.author + " " + (i.tags || []).join(" ")).toLowerCase().includes(s)
      ));
      box.replaceChildren(...a.map(i => row(
        i.title,
        i.author,
        [i.preview ? el("img", { src: i.preview, alt: "", loading: "lazy" }) : el("div", { className: "no" })],
        e => add(i, e.currentTarget)
      )));
      if (!a.length) box.replaceChildren(el("p", { className: "hint" }, t("ничего не нашлось")));
    };
    q.oninput = list; list();
    p.append(q, box);
  };
  const sticker = () => {
    T.stickers.push({
      url: "",
      side: T.stickers.length % 2 ? "right" : "left",
      offset: 2,
      top: 20,
      size: 160,
      rot: 0,
      anim: "float"
    });
    tab = "look";
    openS = "stick";
    changed(true);
    $("panel").scrollTop = 1e6;
  };

  // puts a fresh widget on the profile and opens it
  function addKind(k) {
    const d = clone(KINDS[k][1]);
    for (const x of ["title", "text"]) if (d[x]) d[x] = t(d[x]);
    for (const i of d.items || []) if (i.label) i.label = t(i.label);
    T.widgets.push({ kind: k, slot: addSlot || "about", ...d });
    addSlot = "";
    openW = T.widgets.length - 1;
    tab = "wid";
    clearFind();
    changed(true);
    $("panel").querySelector(".w .b")?.scrollIntoView({ block: "center" });
    $("panel").querySelector(".w .b input, .w .b textarea")?.focus();
  }

  // one box that finds everything: themes, widgets and every setting by its name
  let query = "";
  const clearFind = () => { query = ""; $("find").value = ""; };
  const hit = (...s) => s.some(x => x && x.toLowerCase().includes(query));
  function findPage(p) {
    const out = [];
    const add = (where, what, go) => out.push(row(what, where, null, go));
    for (const x of presets) if (hit(t(x.name), x.name)) add(t("тема"), t(x.name), () => { clearFind(); style(x.set); });
    for (const [k, v] of Object.entries(KINDS)) if (hit(t(v[0]), t(v[3]), v[0], k)) add(t("виджет"), t(v[0]), () => addKind(k));
    for (const s of TABS) for (const f of s[2] || []) {
      if (!hit(part(f[1]), f[1], t(s[1]))) continue;
      add(t("стиль") + " · " + t(s[1]), part(f[1]), () => {
        clearFind();
        tab = "look";
        openS = s[0];
        if (RARE.has(f[0])) opened.add(s[0]);
        draw();
        const lb = [...$("panel").querySelectorAll(".f > span")].find(x => x.textContent === part(f[1]));
        lb?.scrollIntoView({ block: "center" });
        lb?.parentElement.querySelector("input,select,textarea")?.focus();
      });
    }
    for (const i of catalog?.items || []) if (hit(i.title, i.author, ...(i.tags || []))) add(
      t("от людей с сайта") + (i.author ? " · " + i.author : ""), i.title, e => { clearFind(); add_(i, e.currentTarget); }
    );
    p.append(el("h3", {}, out.length ? t("нашлось") + ": " + out.length : t("ничего не нашлось")), ...out.slice(0, 60));
  }

  // the tabs on the left
  const PAGES = {
    themes(p) {
      // the first time: three steps and that's it. gone for good once closed
      if (!P.tipped && !DESK) p.append(el(
        "div",
        { className: "tip" },
        el("b", {}, t("как это работает")),
        el(
          "ol",
          {},
          el("li", {}, t("ткни в тему: справа сразу видно, как будет")),
          el("li", {}, t("во «виджетах» накидай плеер, соцсети и что угодно")),
          el("li", {}, t("жми «залить в профиль» сверху справа"))
        ),
        el("button", {
          title: t("понятно"),
          onclick: () => { P.tipped = true; localStorage.prefs = JSON.stringify(P); stash(); draw(); }
        }, ico(ICONS.shut))
      ));
      p.append(el(
        "p",
        { className: "hint" },
        t("ткни в любую тему, справа сразу видно, как будет. потом всё можно поменять")
      ));
      p.append(el(
        "div",
        { className: "go" },
        ...(
          mine() ? [el(
            "button",
            {
              onclick: async e => {
                e.target.disabled = true;
                try { if (!await wear()) toast(t("в профиле пока нет темы")); } catch (x) { toast(x.message); }
                draw();
              }
            },
            t("моя из профиля")
          )] : []
        ),
        el("button", { onclick: random }, t("случайная")),
        el("button", { onclick: () => style({}) }, t("с нуля"))
      ));
      const who = el(
        "input",
        {
          placeholder: t("ник или ссылка на профиль"),
          value: found.like || "",
          oninput: e => found.like = e.target.value,
          // a handler that returns false cancels the key, so no bare && here
          onkeydown: e => { if (e.key === "Enter") like(e); }
        }
      );
      const like = async () => {
        const q = who.value.trim();
        if (!q) return who.focus();
        go.disabled = true;
        try {
          style(await api("/api/like?q=" + encodeURIComponent(q)));
          toast(t("готово. не зашло? жми «назад»"));
        } catch (e) { toast(e.message); }
        go.disabled = false;
      };
      const go = el("button", { onclick: like }, t("взять стиль"));
      p.append(
        el("h3", {}, t("хочу как у него")),
        el("div", { className: "it" }, who, go),
        el("p", { className: "hint" }, t("берёт цвета, фон, рамки и шрифт. тексты и виджеты останутся твои")),
        el("h3", {}, t("наши"))
      );
      p.append(el("div", { className: "tiles" }, ...presets.map(x => strip(x.set, t(x.name), () => style(x.set)))));
      p.append(el("h3", {}, t("от людей с сайта")));
      shelf(p, "theme");
      const pal = catalog && catalog.palettes || [];
      if (pal.length) p.append(
        el("h3", {}, t("только цвета")),
        el("div", { className: "tiles" }, ...pal.map((s, i) => strip(s, t("палитра") + " " + (i + 1), () => style(s))))
      );
    },
    wid(p) {
      const mine = T.widgets.map((w, i) => isTheme(w) ? null : widgetBox(w, i)).filter(Boolean);
      if (mine.length) p.append(el("h3", {}, t("уже в профиле")), ...mine);
      if (T.widgets.some(w => w.live)) p.append(
        el(
          "p",
          { className: "hint" },
          t(
            "чтобы карточки обновлялись сами, программа должна крутиться на твоём сервере с https. без него цифры останутся сегодняшними"
          )
        ),
        field(T, ["live_base", "адрес сервера", "u"])
      );
      const kinds = el("div", { className: "tiles kinds" });
      p.append(el("h3", {}, t("добавить")), kinds);
      for (const [k, v] of Object.entries(KINDS)) kinds.append(row(t(v[0]), t(v[3]), null, () => addKind(k)));
      kinds.append(row(t("стикер"), t("картинка сбоку страницы"), null, sticker));
      p.append(el("h3", {}, t("от людей с сайта")));
      shelf(p, "widget");
    },
    set(p) {
      const pref = (f, after) => field(
        new Proxy(
          {},
          {
            get: (_, k) => P[k],
            set: (_, k, v) => {
              P[k] = v;
              localStorage.prefs = JSON.stringify(P);
              const s = stash();
              after && after(v, s);
              return true;
            }
          }
        ),
        f
      );
      p.append(el("h3", {}, t("программа")),
        pref(
          ["lang", "язык", "s", O("auto=как в системе|ru=русский|en=english")],
          (_, s) => s.then(() => { keep(); location.reload(); })
        ),
        pref(["ui", "тема", "s", O("auto=как в системе|light=светлая|dark=тёмная")], look),
        pref(["zoom", "размер интерфейса", "s", O("90=помельче|100=обычный|115=покрупнее|130=крупный")], look),
        pref(["upd", "искать обновления", "b"], v => v && news()));
      const nick = el(
        "input",
        {
          value: localStorage.nick || "",
          placeholder: acc.list.length ? t("мой аккаунт") : t("ник"),
          onchange: e => {
            const v = e.target.value.trim().replace(/^@/, "");
            v ? localStorage.nick = v : localStorage.removeItem("nick");
            stash();
            load();
          }
        }
      );
      p.append(el("h3", {}, t("предпросмотр")),
        el("label", { className: "f" }, el("span", {}, t("чей профиль")), nick),
        pref(["calm", "без анимаций", "b"], show),
        el("p", { className: "hint" }, t("анимации выключаются только тут, в профиле всё будет двигаться")));
      if (app) p.append(el("h3", {}, t("аккаунты")), ...people(draw));
      p.append(el("h3", {}, t("файлы")),
        row(t("сохранить тему в файл"), "", null, save),
        row(t("открыть тему из файла"), "", null, () => $("file").click()),
        row(t("забрать код"), "", null, code));
      if (app) p.append(row(
        t("папка с копиями профиля"),
        "",
        null,
        () => site("folder").catch(e => toast(e.message))
      ));
      p.append(row(t("сбросить настройки"), "", null, async () => {
        keep();
        localStorage.removeItem("prefs");
        localStorage.removeItem("nick");
        await stash();
        location.reload();
      }));
      p.append(el(
        "p",
        { className: "hint" },
        "spaceten studio " + version + " · ",
        el("a", { href: REPO, target: "_blank", rel: "noopener" }, "github")
      ));
    },
    look(p) {
      const i = T.widgets.findIndex(isTheme);
      if (i >= 0) p.append(
        widgetBox(T.widgets[i], i),
        el(
          "p",
          { className: "hint" },
          t("на тебе чужая тема, её цвета и картинки меняются прямо в ней. разделы ниже красят твои виджеты")
        )
      );
      const all = TABS.map(s => group(s[0], s[1], d => {
        if (s[0] === "css") return d.append(el(
          "label",
          { className: "f wide" },
          el(
            "textarea",
            {
              rows: 16,
              spellcheck: false,
              value: T.custom_css,
              oninput: e => { T.custom_css = e.target.value; changed(); }
            }
          )
        ));
        if (s[3]) d.append(el("p", { className: "hint" }, t(s[3])));
        fill(d, T, s[2], s[0]);
        if (s[0] === "intro" && T.intro !== "none") d.append(el(
          "button",
          { onclick: () => show(true) },
          t("показать ещё раз")
        ));
        if (s[0] === "labels") d.append(el(
          "div",
          { className: "go" },
          ...(
            lang === "ru" ? [el(
              "button",
              { onclick: () => { Object.assign(T, WORDS); changed(true); } },
              t("всё по-русски")
            )] : []
          ),
          el(
            "button",
            { onclick: () => { for (const k in WORDS) T[k] = ""; changed(true); } },
            t("вернуть как на сайте")
          )
        ));
      }));
      p.append(...all.slice(0, -1), group("stick", "стикеры", d => {
        d.append(el("p", { className: "hint" }, t("картинки по бокам страницы. на телефоне их не видно")));
        T.stickers.forEach((s, i) => {
          d.append(el(
            "div",
            { className: "h" },
            el("b", {}, t("стикер") + " " + (i + 1)),
            el("button", { title: t("удалить"), onclick: () => { T.stickers.splice(i, 1); changed(true); } }, "×")
          ));
          fill(
            d,
            s,
            [
              ["url", "ссылка на картинку", "u"],
              ["side", "сторона", "s", O("left=слева|right=справа")],
              ["top", "отступ сверху", "r", 0, 95],
              ["size", "размер", "r", 20, 600],
              ["anim", "движение", "s", O("none=стоит на месте|float=парит|sway=качается|spin=крутится")],
              ["offset", "отступ от края", "r", 0, 60],
              ["rot", "поворот", "r", -180, 180]
            ],
            "st" + i
          );
        });
        d.append(el("button", { onclick: sticker }, t("+ стикер")));
      }), all.at(-1));
    }
  };

  // puts something from the catalog on your profile
  const add_ = (i, btn) => add(i, btn);
  async function add(i, btn) {
    btn.disabled = true;
    try {
      const d = await api("/api/catalog/item?id=" + i.id), theme = d.type === "theme";
      if (theme) T.widgets = T.widgets.filter(w => !isTheme(w));
      T.widgets.push({ kind: "tpl", slot: theme ? "code" : "about", data: d, values: {} });
      openW = T.widgets.length - 1;
      changed(true);
      if (!theme) $("panel").querySelector(".b")?.scrollIntoView({ block: "start" });
    } catch (e) { toast(e.message); btn.disabled = false; }
  }

  // redraws the left side and keeps the scroll where it was
  const NAMES = { themes: "темы", wid: "виджеты", look: "стиль", set: "настройки" };
  function draw() {
    const open = id => {
      tab = id;
      clearFind();
      draw();
      $("panel").scrollTop = 0;
    };
    // how many widgets are on: a little pill on the rail, like unread chats in the app
    const many = T.widgets.filter(w => !isTheme(w) && !w.off).length;
    $("tabs").replaceChildren(
      ...["themes", "wid", "look", ...(DESK ? [] : [])].map(id => el(
        "button",
        { className: id === tab ? "on" : "", title: t(NAMES[id]), onclick: () => open(id) },
        ico(ICONS[id]),
        el("span", {}, t(NAMES[id])),
        id === "wid" && many && !DESK ? el("b", { className: "pill" }, String(many)) : null
      ))
    );
    if (!DESK) {
      $("gear").classList.toggle("on", tab === "set");
      $("gear").onclick = () => open(tab === "set" ? "themes" : "set");
      $("where").textContent = query ? t("поиск") : t(NAMES[tab]);
    }
    const p = $("panel"), y = p.scrollTop;
    p.replaceChildren();
    if (query) findPage(p);
    else PAGES[tab](p);
    p.scrollTop = y;
  }

  // the clipboard can say no, then we do it the old way
  const copy = async (s, btn) => {
    try { await navigator.clipboard.writeText(s); } catch {
      const a = btn.closest(".out").querySelector("textarea");
      a.select();
      document.execCommand("copy");
    }
    btn.textContent = t("скопировано"); setTimeout(() => btn.textContent = t("скопировать"), 1800);
  };
  const code = async () => {
    $("menu").open = false;
    // what goes into the profile, without the marks the preview uses
    let built;
    try { built = await api("/api/build", { method: "POST", body: JSON.stringify(T) }); } catch (e) { return toast(e.message); }
    $("issues").replaceChildren(...built.notes.map(n => el("div", { className: "iss " + n.level }, n.text)));
    $("fields").replaceChildren(...built.stats.filter(s => s.len).map(s => el(
      "div",
      { className: "out" },
      el(
        "div",
        { className: "t" },
        el("b", {}, s.label),
        el("small", {}, `${s.len} / ${s.max}`),
        el("button", { onclick: e => copy(built[s.id], e.target) }, t("скопировать"))
      ),
      el("textarea", { readOnly: true, value: built[s.id] })
    )));
    $("out").showModal();
  };
  $("code").onclick = code;
  $("close").onclick = () => $("out").close();

  // talks to the account side of the app. works only in the app window
  const site = (a, b) => api(
    "/api/site/" + a,
    { method: "POST", headers: { "X-Studio": "1" }, body: JSON.stringify(b || {}) }
  );

  // goes up when a dialog closes, so old answers know nobody's waiting
  let turn = 0;
  const say = (text, ...acts) => {
    $("say").textContent = text;
    $("list").replaceChildren();
    $("acts").replaceChildren(...acts.map(([n, f, key]) => el(
      "button",
      { className: key ? "key" : "", onclick: f },
      t(n)
    )));
    if (!$("site").open) $("site").showModal();
  };
  const shut = () => { turn++; $("site").close(); };
  const fail = (e, again = put) => say(e.message, ["ещё раз", again], ["закрыть", shut]);

  // these also get saved to a file, see save in window.rs
  const KEYS = ["theme", "prefs", "nick", "clean"];
  const stash = async () => {
    localStorage.saved = Date.now();
    if (app) await site(
      "save",
      Object.fromEntries([...KEYS, "saved"].map(k => [k, localStorage[k] ?? null]))
    ).catch(() => {});
  };

  // the file is newer than browser storage? take the file
  const restore = async () => {
    const s = await site("load").catch(() => null);
    if (!s || !(+s.saved > (+localStorage.saved || 0))) return false;
    for (const k of KEYS) s[k] == null ? localStorage.removeItem(k) : localStorage[k] = s[k];
    localStorage.saved = s.saved;
    location.reload();
    return true;
  };
  let acc = { active: "", list: [] }, app = false, version = "";
  const REPO = "https://github.com/fucksynth/spaceten-studio";
  const mine = () => acc.list.find(a => a.slot === acc.active);
  const setAcc = a => {
    acc = a;
    app = true;
    $("who").hidden = false;
    // a round picture and the nick, like the app's corner
    const me = mine();
    $("who").replaceChildren(
      me && me.avatar ? el("img", { src: me.avatar, alt: "" }) : el("i"),
      el("span", {}, me ? me.nick : t("войти"))
    );
    if (tab === "set" || tab === "themes") draw();
  };

  // true if there's nothing to lose: you haven't touched the theme
  const fresh = () => { keep(); return snap === localStorage.clean || snap === JSON.stringify(norm(null)); };

  // loads the theme that's on your profile right now
  const wear = async () => {
    const c = await site("current"), raw = ["about", "meet"].filter(k => c[k]).map(k => ({
      kind: "html",
      slot: k,
      text: c[k]
    }));
    if (!c.theme && !c.tpl) return false;
    T = norm(c.theme || { widgets: [{ kind: "tpl", slot: "code", data: c.tpl, values: {} }, ...raw] });
    openW = -1;
    keep();
    localStorage.clean = snap;
    stash();
    changed(true);
    return true;
  };

  // same, but won't touch your unsaved work
  const tryOn = async () => {
    if (!mine()) return;
    if (!fresh()) return toast(t("твою работу не трогаю. тема профиля ждёт в разделе «темы»"));
    try { await wear(); } catch (e) { toast(e.message); }
  };

  // the account list, used in the dialog and in settings
  const people = then => {
    const act = (a, b) => async e => {
      e.stopPropagation();
      e.currentTarget.disabled = true;
      try {
        setAcc(await site(a, b));
        load();
        if (a === "use") tryOn();
      } catch (x) { toast(x.message); }
      then();
    };
    return [...acc.list.map(a => el("div", { className: "h acc" + (a.slot === acc.active ? " on" : "") },
      a.avatar ? el("img", { src: a.avatar, alt: "" }) : el("div", { className: "no" }),
      el("b", { onclick: act("use", { slot: a.slot }) }, a.nick),
      a.slot === acc.active ? el("small", {}, t("выбран")) : el(
        "button",
        { onclick: act("use", { slot: a.slot }) },
        t("выбрать")
      ),
      el("button", { title: t("выйти и убрать из списка"), onclick: act("remove", { slot: a.slot }) }, "×"))),
      el(
        "button",
        {
          className: "plus",
          onclick: async () => {
            try {
              if (await sign("add")) {
                shut();
                then();
                tryOn();
              }
            } catch (e) { fail(e, accs); }
          }
        },
        t("+ добавить аккаунт")
      )];
  };
  const accs = () => {
    turn++;
    say(
      acc.list.length ? t("аккаунты") : t("аккаунтов пока нет. добавь свой, и тему можно будет залить одной кнопкой"),
      ["закрыть", shut]
    );
    $("list").replaceChildren(...people(() => $("list").childElementCount && accs()));
  };
  $("who").onclick = accs;

  // waits till you log in in the other window. null if you changed your mind
  async function sign(how) {
    const my = ++turn, off = () => my !== turn;
    say(t("секунду…"), ["отмена", shut]);
    let me = await site(how);
    if (off()) return null;
    if (!me.nick) {
      say(
        t("зайди в свой аккаунт в соседнем окне. пароль вводишь на самом сайте, программа его не видит"),
        ["отмена", () => { shut(); site("cancel").catch(() => {}); }]
      );
      while (!me.nick) {
        await new Promise(r => setTimeout(r, 1500));
        if (off()) return null;
        me = await site("wait");
        if (off()) return null;
        if (me.closed) return shut(), null;
      }
    }
    setAcc(await site("accounts"));
    load();
    return off() ? null : me;
  }

  // the upload button: log in, show what changes, ask, upload
  async function put() {
    try {
      const me = await sign("login");
      if (!me) return;
      const my = turn, nick = me.nick, theme = clone(T), more = [];
      if (me.backup) more.push(["вернуть как было", () => revert(nick)]);
      more.push(["другой аккаунт", accs]);
      say(t("сравниваю с профилем…"), ["отмена", shut]);
      const { fields } = await site("plan", { theme });
      if (my !== turn) return;
      if (!fields.length) return say(`${nick}: ${t("эта тема уже стоит")}`, ...more, ["закрыть", shut]);
      const list = fields.map(
        f => `${f.label}: ${t(f.clear ? "старые виджеты уберутся" : f.old ? "заменится" : "заполнится")}`
      ).join("\n");
      say(`${t("залить тему в профиль")} ${nick}?\n\n${list}\n\n${t("старое сохранится на компе, вернуть можно в любой момент")}`, ["залить", async () => {
        say(t("заливаю…"));
        try {
          const r = await site("upload", { theme, nick });
          localStorage.clean = JSON.stringify(theme);
          stash();
          done(r, t("готово, тема уже в профиле"));
        } catch (e) { fail(e); }
      }, true], ...more, ["отмена", shut]);
    } catch (e) { fail(e); }
  }
  const done = (me, text) => {
    load();
    say(text, ["открыть профиль", () => window.open(me.url, "_blank", "noopener")], ["закрыть", shut]);
  };
  const revert = nick => say(`${nick}: ${t("вернуть профиль как был до заливки? тема останется в редакторе")}`, ["вернуть", async () => {
    say(t("возвращаю…"));
    try { done(await site("restore", { nick }), t("всё как было")); } catch (e) { fail(e); }
  }, true], ["отмена", shut]);
  $("put").onclick = put;
  $("site").oncancel = e => {
    e.preventDefault();
    const b = [...$("acts").children].at(-1);
    if (b) b.click();
  };

  addEventListener("click", e => { if (!$("menu").contains(e.target)) $("menu").open = false; });
  addEventListener("blur", () => $("menu").open = false);
  const save = () => {
    $("menu").open = false;
    const a = el(
      "a",
      {
        href: URL.createObjectURL(new Blob([JSON.stringify(T, null, 1)], { type: "application/json" })),
        download: "spaceten-theme.json"
      }
    );
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 5000);
  };
  $("save").onclick = save;
  $("open").onclick = () => { $("menu").open = false; $("file").click(); };
  $("file").onchange = async e => {
    const f = e.target.files[0];
    e.target.value = "";
    if (!f) return;
    try {
      T = norm(JSON.parse(await f.text()));
      openW = -1;
      changed(true);
    } catch { toast(t("это не файл темы")); }
  };
  document.documentElement.lang = lang;
  document.querySelectorAll("[data-t]").forEach(e => e.textContent = t(e.textContent));
  // the window gets the app's rail: sections on top, settings and you at the bottom
  if (!DESK) {
    $("nav").append($("tabs"));
    $("foot").append(
      el("button", { id: "gear", title: t("настройки") }, ico(ICONS.set)),
      $("who")
    );
    $("find").placeholder = t($("find").dataset.p);
    $("find").oninput = () => {
      query = $("find").value.trim().toLowerCase();
      draw();
      $("panel").scrollTop = 0;
    };
    $("find").onkeydown = e => {
      if (e.key === "Enter") $("panel").querySelector(".row")?.click();
      if (e.key === "Escape") { clearFind(); draw(); }
    };
    addEventListener("keydown", e => {
      if (e.ctrlKey && e.key.toLowerCase() === "f" || e.ctrlKey && e.key.toLowerCase() === "k") {
        e.preventDefault();
        $("find").focus();
        $("find").select();
      }
    });
  }
  // icons up top, the words go to the tooltips where it gets tight
  for (const b of document.querySelectorAll("[data-v]")) {
    b.title = b.textContent;
    b.replaceChildren(ico(ICONS[b.dataset.v]), el("span", {}, b.textContent));
  }
  for (const [id, name, key] of [["undo", "назад", "ctrl+z"], ["redo", "вперёд", "ctrl+y"]]) {
    $(id).replaceChildren(ico(ICONS[id]));
    $(id).title = t(name) + " (" + key + ")";
  }
  $("menu").querySelector("summary").replaceChildren(ico(ICONS.more));
  $("menu").querySelector("summary").title = t("ещё");
  addEventListener("keydown", e => {
    if (DESK || !e.ctrlKey || !/^[zy]$/i.test(e.key) || e.target.closest?.("input,textarea,select,[contenteditable]")) return;
    // fields keep their own undo
    e.preventDefault();
    const b = $(e.key.toLowerCase() === "y" || e.shiftKey ? "redo" : "undo");
    if (!b.disabled) b.click();
  });
  $("undo").onclick = () => step(back, fwd);
  $("redo").onclick = () => step(fwd, back);

  // your real profile for the preview
  async function load() {
    const q = localStorage.nick || mine()?.nick;
    if (!q) { person = null; return show(); }
    try {
      person = await api("/api/profile?q=" + encodeURIComponent(q));
    } catch (e) { person = null; toast(t("профиль") + ": " + e.message); }
    show();
  }
  const look = () => {
    paint();
    fit();
    if (app) site("theme", { ui: P.ui }).catch(() => {});
  };

  // is there an update
  const news = () => api("/api/update").then(
    v => {
      $("news").hidden = !v;
      if (v) { $("news").textContent = `${t("вышла версия")} ${v}`; $("news").onclick = () => upgrade(v); }
    },
    () => {}
  );
  const page = () => window.open(REPO + "/releases/latest", "_blank", "noopener");
  const upgrade = v => app ? say(`${t("вышла версия")} ${v}\n\n${t("программа сама скачает её и перезапустится. тема и аккаунты останутся")}`, ["обновить", async () => {
    keep();
    await stash();
    say(t("качаю, это недолго…"));
    try { await site("update"); say(t("перезапускаюсь…")); } catch (e) {
      say(e.message, ["ещё раз", () => upgrade(v)], ["скачать руками", page], ["закрыть", shut]);
    }
  }, true], ["что нового", page], ["потом", shut]) : page();
  document.querySelectorAll("[data-v]").forEach(b => b.onclick = () => {
    view = b.dataset.v;
    document.querySelectorAll("[data-v]").forEach(x => x.classList.toggle("on", x === b));
    fit();
  });
  document.body.append(el("datalist", { id: "fonts" }, ...FONTS.map(f => el("option", { value: f }))));
  draw(); hist(); fit();

  let job, signed = false;

  // the loading screen. each step says what it got, if one fails you can still get in
  const STEPS = [
    ["запускаю редактор", async () => {
      version = await api("/api/version");
      $("ver").textContent = version;
      await build();
      if (!built) throw new Error(t("не собралась тема"));
      return version;
    }],
    ["готовые темы", async () => { presets = await (await fetch("/api/presets")).json(); return presets.length; }],
    ["темы и виджеты с сайта", async note => {
      catalog = await api("/api/catalog");
      const all = [...catalog.items];
      let n = 0, bad = 0;
      const total = all.length;
      await Promise.all(Array.from(
        { length: 5 },
        async () => {
          for (let i; i = all.shift();) {
            await api("/api/catalog/item?id=" + i.id).catch(() => bad++);
            note(`${++n} / ${total}`);
          }
        }
      ));
      if (bad) throw new Error(`${t("не скачалось")}: ${bad}`);
      return total;
    }],
    ["стили профиля", async () => {
      if (!(await (await fetch("/site-base.css")).text())) throw new Error(t("сайт их не отдал"));
      return t("есть");
    }],
    ["связь со spaceten", async () => { const ms = await api("/api/ping"); return ms + " " + t("мс"); }],
    ["аккаунт", () => job = (async () => {
      let a;
      try { a = await site("accounts"); } catch {
        $("put").textContent = t("забрать код");
        $("put").onclick = code;
        $("code").hidden = true;
        return t("вход работает только в окне программы");
      }
      setAcc(a);
      site("theme", { ui: P.ui }).catch(() => {});
      if (!a.list.length) return t("пока не добавлен");
      const me = await site("check");
      if (me.nick) setAcc(await site("accounts"));
      signed = !!me.nick;
      return me.nick || `${mine().nick}: ${t("нужно войти заново")}`;
    })()],
    ["тема профиля", async () => {
      await job.catch(() => {});
      if (!signed) return t("сначала аккаунт");
      if (!fresh()) return t("оставил твою работу");
      return await wear() ? t("надел") : t("в профиле пока нет темы");
    }]
  ];

  // all steps run at once, nobody likes waiting
  async function boot() {
    if (await restore()) return;
    let ok = 0, bad = 0;
    $("steps").replaceChildren();
    $("skip").replaceChildren();
    $("line").style.width = 0;
    await Promise.all(STEPS.map(async ([name, run]) => {
      const st = el("small", {}, "…"), r = el("div", {}, el("span", {}, t(name)), st);
      $("steps").append(r);
      try {
        st.textContent = await Promise.race([
          run(x => st.textContent = x),
          new Promise((_, no) => setTimeout(() => no(new Error(t("слишком долго"))), 40000))
        ]);
      } catch (e) {
        bad++;
        r.className = "bad";
        st.textContent = e.message;
      }
      $("line").style.width = ++ok / STEPS.length * 100 + "%";
    }));
    $("put").hidden = false;
    draw(); load();
    if (P.upd && !DESK) news();
    if (!bad) return $("boot").remove();
    $("skip").append(
      el("button", { onclick: boot }, t("ещё раз")),
      el("button", { className: "key", onclick: () => $("boot").remove() }, t("всё равно войти"))
    );
  }
  // the app side. it calls these when you click something on the page
  const INLINE = ["text", "quote", "marquee", "spoiler"];
  // a click on the profile opens what you clicked. in the app texts are written right on the page,
  // in the window the field gets the cursor
  function pick(m) {
    const go = (to, s) => {
      tab = to;
      clearFind();
      if (s !== undefined) openS = s;
      draw();
    };
    const focus = sel => setTimeout(() => $("panel").querySelector(sel)?.focus(), 30);
    if (m.widget != null) {
      const w = T.widgets[m.widget];
      if (!w) return;
      openW = m.widget;
      go(isTheme(w) ? "look" : "wid");
      $("panel").querySelector(".w .b")?.scrollIntoView({ block: "center" });
      if (DESK && INLINE.includes(w.kind)) tell({ do: "inline", key: "w" + m.widget, text: w.text || "", one: w.kind === "marquee" });
      else focus(".w .b textarea, .w .b input:not([type=checkbox]):not([type=range]):not([type=color])");
    } else if (m.label) {
      go("look", "labels");
      if (DESK) tell({ do: "inline", key: m.label, text: T[m.label] || m.now || "", one: true });
      else {
        const f = TABS.find(s => s[0] === "labels")[2].find(x => x[0] === m.label);
        const lb = f && [...$("panel").querySelectorAll(".f > span")].find(x => x.textContent === part(f[1]));
        lb?.scrollIntoView({ block: "center" });
        setTimeout(() => lb?.parentElement.querySelector("input")?.focus(), 30);
      }
    } else if (m.add) {
      addSlot = m.add;
      go("wid");
      [...$("panel").querySelectorAll("h3")].find(h => h.textContent === t("добавить"))?.scrollIntoView({ block: "start" });
      toast(t(m.add === "meet" ? "выбери, что добавить в «знакомства»" : "выбери, что добавить в «обо мне»"));
    } else if (m.write) {
      // an empty blurb: start a text right there
      T.widgets.push({ kind: "text", slot: m.write, title: "", text: "", plain: true });
      openW = T.widgets.length - 1;
      go("wid");
      changed();
      if (DESK) tell({ do: "inline", key: "w" + openW, text: "", one: false });
      else focus(".w .b textarea");
    } else {
      const s = { bg: "bg", avatar: "ava", font: "font", blocks: "blocks", page: "page" }[m.area];
      if (s) go("look", s);
    }
  }
  const deskSave = async () => {
    $("put").disabled = true;
    try {
      // the real thing, without the marks
      const b = await api("/api/build", { method: "POST", body: JSON.stringify(T) });
      const over = b.stats.find(s => s.len > s.max);
      if (over) throw new Error(`${over.label}: ${t("не влезает")}, ${over.len} / ${over.max}`);
      tell({ do: "save", code: b.code, about: b.about, meet: b.meet, theme: T });
    } catch (e) {
      toast(e.message);
      $("put").disabled = false;
    }
  };
  if (DESK) {
    window.__desk = {
      pick,
      type(m) {
        if (m.key.startsWith("w")) {
          const w = T.widgets[+m.key.slice(1)];
          if (w) w.text = m.text;
        } else if (m.key.startsWith("lb_")) T[m.key] = m.text;
        changed(true);
      },
      saved(ok, text) {
        $("put").disabled = false;
        toast(text);
        if (!ok) return;
        keep();
        localStorage.clean = snap;
        stash();
      },
      save: deskSave,
      // the profile went back to how it was, so the theme follows it
      again: () => wear().then(x => x || (T = norm(null), keep(), changed(true))).catch(e => toast(e.message))
    };
    $("put").textContent = t("сохранить");
    $("put").title = t("сохранить в профиль") + " (ctrl+s)";
    $("put").onclick = deskSave;
    $("menu").querySelector("div").append(el("button", { onclick: () => tell({ do: "back" }) }, t("вернуть как было")));
    $("put").after(el("button", { id: "shut", title: t("закрыть") + " (esc)", onclick: () => tell({ do: "close" }) }, ico(ICONS.shut)));
    $("undo").before(el("b", { id: "ttl" }, t("оформление")));
    window.__desk.look = skin;
    site("look").then(skin).catch(() => {});
    addEventListener("keydown", e => {
      if (e.key === "Escape" && !document.querySelector("dialog[open]")) tell({ do: "close" });
      else if (e.key === "s" && e.ctrlKey) {
        e.preventDefault();
        deskSave();
      } else if (e.ctrlKey && /^[zy]$/i.test(e.key) && !e.target.closest?.("input,textarea,select,[contenteditable]")) {
        // fields keep their own undo
        e.preventDefault();
        const b = $(e.key.toLowerCase() === "y" || e.shiftKey ? "redo" : "undo");
        if (!b.disabled) b.click();
      } else return;
    });
  }
  boot();
})();
