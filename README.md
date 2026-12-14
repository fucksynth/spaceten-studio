# spaceten studio

<img src="docs/icon.png" width="96" align="right" alt="spaceten studio icon">

[ english | [русский](README-RU.md) ]

spaceten studio is an app where you put together a theme for your
[spaceten](https://144.31.192.138/) profile and upload it right away. no coding
needed: click stuff on the left, see your profile on the right.

[![build](https://github.com/fucksynth/spaceten-studio/actions/workflows/build.yml/badge.svg)](https://github.com/fucksynth/spaceten-studio/actions/workflows/build.yml)
[![catalog](https://github.com/fucksynth/spaceten-studio/actions/workflows/catalog.yml/badge.svg)](https://github.com/fucksynth/spaceten-studio/actions/workflows/catalog.yml)

![spaceten studio window](docs/screen-en.png)

## download

grab the file for your system from
[releases](https://github.com/fucksynth/spaceten-studio/releases) and run it.
there's nothing to install.

- **windows** 10 and newer. the window runs on webview2, which almost everyone
  already has. if you don't, the editor opens in your browser
- **linux**: you need `webkit2gtk-4.1`
- **macos**: there's a build, but we haven't tried it on a real mac yet

## how to use it

1. **themes**: tap any of them. some are ours, some are made by people on the site
2. **widgets**: throw in a player, your socials, whatever. drop a link or a nick
   and the app pulls in the rest
3. **style**: tweak colors, background and fonts if you feel like it
4. hit **upload to profile**

changed your mind? "put it back" is in the same place.

not sure where something lives? click right on the profile on the right: the pic,
a heading, a box or the background, and the matching setting opens. the search box
up top (ctrl+k) finds a theme, a widget or any setting by name.

## what's inside

- 16 ready themes, palettes and a "surprise me" button
- a player with seven looks: vinyl, cassette, 2000s player, pocket player, glass,
  aero, terminal. it takes links from youtube, spotify, soundcloud, deezer,
  mixcloud and apple music
- cards for github (with the year graph), a telegram channel, a discord server
  and steam
- last.fm, an anime list from shikimori or anilist, and a countdown. tracks and the
  countdown update on their own
- discord status (what you're playing right now), films from letterboxd, bluesky,
  chess ratings from chess.com or lichess and your minecraft skin
- "i want theirs": type someone's nick and grab their colors, background and font
- the preview shows your real profile: friends, comments, blog
- socials, cover shelf, gallery, bars, tags, quotes, marquee, spoilers, stickers,
  blinkies and stamps
- an intro when someone opens your profile: curtain, blinds, old tv and more
- your own words instead of the site's headings, button icons, a logo and an avatar
  frame
- snow, rain, petals, matrix, vhs noise and custom cursors
- your own css and html if you know your stuff

the site has a ton of limits: it cuts some things and hides others. the app knows
them and tells you right away when something won't fit.

already have a theme on your profile? once you add the account, the app loads it and
you can keep tweaking from there. if it was made here, it comes back as regular widgets
and settings.

new version out? the app tells you and updates itself in one click.

got several accounts? add them all and switch between them in the top bar. language,
light or dark theme and the rest live in **settings**.

## about signing in

adding an account opens the regular spaceten login page in a separate window.

- you type the password and the captcha on the site itself, the app never sees or
  stores them
- cookies stay on your computer inside the window engine and go nowhere except
  spaceten itself. every account has its own folder
- removing an account from the list also signs it out on the site
- only the theme fields change: `html/css code`, `about me` and
  `who i'd like to meet`. the app shows which ones and asks before uploading
- your old profile is saved on your computer before every upload

don't feel like signing in? no worries: "more" → "grab the code", then paste it
yourself.

the last.fm card, the countdown, discord status and the minecraft skin are pictures
from other people's services ([one](https://github.com/JeffreyCA/lastfm-recently-played-readme),
[two](https://shields.io), [three](https://github.com/cnrad/lanyard-profile-readme),
[four](https://mc-heads.net)). if those go down, the pictures do too.

## catalog

once a week github actions goes through the layouts section of the site and breaks
the themes down into simple pieces: colors, pictures, texts. the app downloads
them from here, so you can remake someone's theme without touching code. the
author and a link to the original are always there.

from profiles we only take colors and corner radius. no names, texts or pictures.

your theme is here and you're not cool with that? open an issue or delete it on
the site, and it'll be gone from here after the next run.

## cards that update on their own

normally your profile gets the numbers as of today. if you want subscribers and
posts to update on their own, run the app on your own server behind https:

```
spaceten-studio --host 127.0.0.1 --port 8080 --no-open
```

then turn on "auto-update" in the card and type in the server address. no port in
it, the site blocks those links.

## building

you need [rust](https://rustup.rs):

```
cargo run --release
```

on linux install `libwebkit2gtk-4.1-dev` first. for a build without the window,
just the server and the catalog collector:
`cargo build --release --no-default-features`.

## license

the code is mit, see [LICENSE](LICENSE). everything in `catalog` belongs to the
people who made those themes.

we're not affiliated with the spaceten admins.
