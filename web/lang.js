const P = { lang: "auto", ui: "auto", zoom: "100", calm: false, upd: true };
try { Object.assign(P, JSON.parse(localStorage.prefs || "{}")); } catch {}
const night = matchMedia("(prefers-color-scheme: dark)");
const paint = () => {
  const r = document.documentElement;
  r.dataset.ui = P.ui === "auto" ? (night.matches ? "dark" : "light") : P.ui;
  r.style.setProperty("--z", P.zoom / 100);
};
night.onchange = paint;
paint();

const EN = {
  "темы": "themes", "виджеты": "widgets", "стиль": "style", "настройки": "settings",
  "комп": "desktop", "телефон": "phone", "назад": "undo", "вперёд": "redo", "ещё": "more",
  "ник": "nick", "сохранить в файл": "save to file", "открыть файл": "open file", "забрать код": "grab the code", "залить в профиль": "upload to profile",
  "вставь каждый кусок в поле с таким же названием вот тут:": "paste each piece into the field with the same name over here:", "закрыть": "close",
  "место в профиле": "profile space used", "программа не отвечает, перезапусти её": "the app isn't responding, restart it",
  "ткни в любую тему, справа сразу видно, как будет. потом всё можно поменять": "tap any theme and see it on the right. you can tweak everything later",
  "случайная": "surprise me", "с нуля": "from scratch", "от людей с сайта": "made by people on the site", "только цвета": "just colors", "палитра": "palette", "поиск": "search", "ничего не нашлось": "nothing found",
  "каталог не загрузился, остальное работает и без него": "the catalog didn't load, everything else still works",
  "уже в профиле": "on your profile", "добавить": "add", "стикер": "sticker", "стикеры": "stickers", "+ стикер": "+ sticker", "картинка сбоку страницы": "a picture on the side of the page",
  "картинки по бокам страницы. на телефоне их не видно": "pictures on the sides of the page. hidden on phones",
  "чтобы карточки обновлялись сами, программа должна крутиться на твоём сервере с https. без него цифры останутся сегодняшними": "for cards to update on their own, the app has to run on your own https server. without it the numbers stay as of today",
  "адрес сервера": "server address",
  "на тебе чужая тема, её цвета и картинки меняются прямо в ней. разделы ниже красят твои виджеты": "you're wearing someone's theme, change its colors and pictures right inside it. the sections below style your widgets",
  "ещё настройки": "more settings", "+ ещё": "+ one more", "загружаю…": "loading…", "удалить": "delete", "выше": "up", "ниже": "down", "показать": "show", "скрыть": "hide", "снять": "take off",
  "сделал": "by", "кто-то с сайта": "someone on the site", "шрифт автора": "author's font", "вернуть как у автора": "reset to the original",
  "скопировать": "copy", "скопировано": "copied", "это не файл темы": "that's not a theme file", "профиль": "profile",
  "зайди в свой аккаунт в соседнем окне. пароль вводишь на самом сайте, программа его не видит": "sign in to your account in the other window. you type the password on the site itself, the app never sees it",
  "отмена": "cancel", "ещё раз": "try again", "вернуть как было": "put it back", "другой аккаунт": "another account", "сравниваю с профилем…": "comparing with your profile…", "эта тема уже стоит": "this theme is already on",
  "старые виджеты уберутся": "old widgets go away", "заменится": "gets replaced", "заполнится": "gets filled in", "залить тему в профиль": "upload the theme to",
  "старое сохранится на компе, вернуть можно в любой момент": "the old version stays on your computer, you can bring it back anytime",
  "залить": "upload", "заливаю…": "uploading…", "готово, тема уже в профиле": "done, the theme is live", "открыть профиль": "open profile",
  "вернуть профиль как был до заливки? тема останется в редакторе": "put the profile back to how it was before the upload? the theme stays in the editor", "вернуть": "put back", "возвращаю…": "putting it back…", "всё как было": "everything's back",

  "цвета": "colors", "текст": "text", "ссылки": "links", "главный цвет": "main color", "второй цвет": "second color", "подложка": "page panel", "блоки": "blocks", "ссылка под мышкой": "link on hover", "текст заголовков": "heading text", "рамки": "borders", "плотность подложки": "panel opacity", "плотность блоков": "block opacity",
  "фон": "background", "какой": "type", "цвет": "color", "градиент": "gradient", "картинка": "picture", "цвет 2": "color 2", "цвет 3": "color 3", "переливается": "moves", "ссылка на картинку": "picture link", "затемнить": "darken", "узор": "pattern", "без узора": "no pattern", "точки": "dots", "сетка": "grid", "полосы": "stripes", "клетка": "checks", "звёзды": "stars", "сердечки": "hearts", "кресты": "crosses", "угол": "angle", "размер": "size", "на весь экран": "full screen", "плиткой": "tiled", "целиком": "fit whole", "цвет узора": "pattern color", "заметность узора": "pattern opacity", "размер узора": "pattern size",
  "шрифты": "fonts", "основной": "main", "заголовки": "headings", "размер текста": "text size", "подойдёт любой шрифт с google fonts, просто впиши название": "any google font works, just type its name",
  "имя и ава": "name and avatar", "имя": "name", "обычное": "plain", "радуга": "rainbow", "неон": "neon", "глитч": "glitch", "ретро": "retro", "форма авы": "avatar shape", "квадрат": "square", "скруглённая": "rounded", "круг": "circle", "капля": "blob", "шестиугольник": "hexagon", "звезда": "star", "сердце": "heart", "размер авы": "avatar size", "рамка авы": "avatar frame", "без рамки": "no frame", "кольцо": "ring", "полароид": "polaroid", "размер имени": "name size", "движение авы": "avatar motion", "стоит на месте": "stays still", "крутится": "spins", "парит": "floats", "дышит": "breathes", "глитчит": "glitches", "меняет цвет": "shifts colors", "друзья такой же формы": "same shape for friends",
  "вид блоков": "block style", "ровные": "flat", "стекло": "glass", "объёмные": "bevel", "пунктир": "dashed", "бумага": "paper", "без подложки": "no panel", "заливка": "solid", "глянец": "glossy", "контур": "outline", "подчёркнутые": "underlined", "окошко": "window", "консоль": "terminal", "по центру": "centered", "скругление": "corner radius", "свечение": "glow", "толщина рамки": "border width", "рамка": "border", "сплошная": "solid", "штрихи": "dashes", "двойная": "double", "объёмная": "ridge", "выпуклая": "raised", "заголовки капсом": "headings in caps", "размер заголовков": "heading size", "между букв": "letter spacing", "размытие под стеклом": "blur behind glass", "значки": "icons", "цветные": "colorful", "в цвет темы": "theme color", "серые": "grey", "чёрные": "black", "белые": "white", "блок под мышкой": "block on hover", "ничего": "nothing", "приподнимается": "lifts up", "светится": "glows", "наклоняется": "tilts",
  "страница и шапка": "page and header", "ширина": "width", "колонки": "columns", "как обычно": "as usual", "поменять местами": "swapped", "в одну": "just one", "баннер (ссылка на картинку)": "banner (picture link)", "высота баннера": "banner height", "шапка сайта": "site header", "обычная": "default", "картинка шапки": "header picture", "меню": "menu", "полоса": "bar", "кнопки": "buttons", "убрать адрес": "hide the url box", "убрать блог": "hide the blog",
  "эффекты и курсор": "effects and cursor", "что летает": "what's flying", "снег": "snow", "дождь": "rain", "пузыри": "bubbles", "лепестки": "petals", "светлячки": "fireflies", "пиксели": "pixels", "матрица": "matrix", "свой символ": "your own symbol", "символ": "symbol", "курсор": "cursor", "стрелка": "arrow", "пиксельный": "pixel", "меч": "sword", "крест": "cross", "своя картинка": "your own picture", "цвет курсора": "cursor color", "картинка курсора": "cursor picture", "сколько": "how much", "скорость": "speed", "поверх страницы": "over the page", "полосы старого экрана": "old screen lines", "тёмные края": "dark edges", "свой css": "your own css",
  "сторона": "side", "слева": "left", "справа": "right", "отступ сверху": "from the top", "движение": "motion", "качается": "sways", "отступ от края": "from the edge", "поворот": "rotation",

  "где показать": "where to show", "внизу страницы": "bottom of the page", "обновлять само": "auto-update", "заголовок": "title",
  "плеер": "player", "музыка в профиле": "music on your profile", "ссылка на трек": "track link", "вид": "look", "пластинка": "vinyl", "плеер из 2000-х": "2000s player", "кассета": "cassette", "карманный": "pocket player", "аэро": "aero", "как играет": "how it plays", "плеер на виду": "player in sight", "по кнопке": "on click", "фоном (только youtube)": "in the background (youtube only)", "название": "name", "исполнитель": "artist", "обложка": "cover", "включать сразу": "autoplay", "по кругу": "on repeat",
  "кинь ссылку с youtube, spotify, soundcloud, deezer, mixcloud или apple music. клипы с youtube на spaceten часто не играют: если справа «видео недоступно», возьми трек с канала «… - topic» или из spotify": "drop a link from youtube, spotify, soundcloud, deezer, mixcloud or apple music. youtube music videos often don't play on spaceten: if you see \"video unavailable\" on the right, take the track from a \"… - topic\" channel or from spotify",
  "соцсети": "socials", "кнопки на твои странички": "buttons to your pages", "значок": "icon", "значок — это название сервиса латиницей: telegram, github, tiktok, vk": "the icon is just the service name: telegram, github, tiktok, vk",
  "телеграм-канал": "telegram channel", "подписчики и свежий пост": "subscribers and the latest post", "канал": "channel", "последний пост": "latest post", "впиши @канал или ссылку": "type @channel or a link",
  "гитхаб": "github", "проекты и график за год": "repos and the year graph", "график за год": "year graph", "сколько проектов": "how many repos", "впиши ник с github": "type your github nick",
  "дискорд": "discord", "карточка твоего сервера": "a card for your server", "инвайт": "invite", "впиши ссылку-приглашение на сервер": "paste an invite link to the server",
  "стим": "steam", "профиль и во что играешь": "your profile and what you play", "впиши ссылку на профиль, он должен быть открытым": "paste a link to your profile, it has to be public",
  "привет! это мой профиль": "hey! this is my profile", "расскажи о себе": "say something about yourself",
  "полка обложек": "cover shelf", "любимое": "favorites", "обложки": "covers", "картинка https://…": "picture https://…", "подпись": "caption", "альбомы, фильмы, игры": "albums, movies, games",
  "галерея": "gallery", "картинки": "pictures", "твои картинки сеткой": "your pictures in a grid",
  "шкалы": "bars", "статы": "stats", "сон": "sleep", "кофе": "coffee", "статы как в игре": "stats like in a game",
  "теги": "tags", "игры, музыка, аниме": "games, music, anime", "через запятую": "comma separated", "интересы одним списком": "your interests in one list",
  "цитата": "quote", "автор": "author", "чьи-то мудрые слова": "someone's wise words",
  "бегущая строка": "marquee", "★ добро пожаловать ★": "★ welcome ★", "как на старых сайтах": "like on old websites",
  "спойлер": "spoiler", "открыть": "open", "надпись": "label", "что внутри": "what's inside", "текст под кнопкой": "text behind a button",
  "свой html": "your own html", "код": "code", "если шаришь": "if you know your stuff", "тема": "theme",

  "терминал": "terminal", "сакура": "sakura", "окна 98": "windows 98", "готика": "goth", "фарфор": "porcelain", "закат": "sunset", "осень": "autumn", "снежная ночь": "snowy night", "приставка": "console", "чистый лист": "clean slate",

  "аватарка": "avatar", "друзья": "friends", "комментарии": "comments", "блок контактов": "contact box", "о себе": "about me", "онлайн": "online", "настроение": "mood", "адрес": "url box", "таблицы": "tables", "таблица": "table", "названия": "names", "значения": "values", "шапка": "header", "подвал": "footer", "страница": "page", "оформление": "styling", "фон страницы": "page background", "заголовки слева": "left headings", "заголовки справа": "right headings", "текст заголовков справа": "right heading text", "трек": "track", "ссылка": "link",

  "программа": "app", "язык": "language", "как в системе": "same as system", "светлая": "light", "тёмная": "dark", "размер интерфейса": "interface size", "помельче": "smaller", "обычный": "default", "покрупнее": "bigger", "крупный": "huge", "искать обновления": "look for updates", "вышла версия": "new version:",
  "предпросмотр": "preview", "чей профиль": "whose profile", "мой аккаунт": "my account", "без анимаций": "no animations", "анимации выключаются только тут, в профиле всё будет двигаться": "animations are off only here, they'll still move on your profile",
  "файлы": "files", "сохранить тему в файл": "save the theme to a file", "открыть тему из файла": "open a theme from a file", "папка с копиями профиля": "folder with profile copies", "сбросить настройки": "reset settings",
  "моя из профиля": "mine from the profile", "в профиле пока нет темы": "no theme on the profile yet", "твою работу не трогаю. тема профиля ждёт в разделе «темы»": "keeping your work as is. your profile theme is waiting in \"themes\"", "тема профиля": "profile theme", "сначала аккаунт": "account first", "оставил твою работу": "kept your work", "надел": "put it on",
  "аккаунты": "accounts", "войти": "sign in", "выбран": "in use", "выбрать": "use", "выйти и убрать из списка": "sign out and remove from the list", "+ добавить аккаунт": "+ add an account", "секунду…": "one sec…",
  "аккаунтов пока нет. добавь свой, и тему можно будет залить одной кнопкой": "no accounts yet. add yours and you can upload themes with one button",
  "запускаю редактор": "starting the editor", "не собралась тема": "the theme didn't build", "готовые темы": "ready themes", "темы и виджеты с сайта": "themes and widgets from the site", "не скачалось": "didn't download", "стили профиля": "profile styles", "сайт их не отдал": "the site didn't give them", "есть": "got them", "связь со spaceten": "connecting to spaceten", "мс": "ms", "аккаунт": "account", "вход работает только в окне программы": "signing in only works in the app window", "пока не добавлен": "not added yet", "нужно войти заново": "needs to sign in again", "слишком долго": "taking too long", "всё равно войти": "go in anyway"
};
