<img src="docs/logo.png" width="72" alt="">

# Livora

Live wallpapers, clocks and widgets for Windows 11 and 10, written in Rust.

![Livora on the desktop](docs/desktop.jpg)

## What it does

- **Wallpapers:** plays videos, GIFs and pictures behind your desktop icons, with playlists and shuffle.
- **Online search:** finds live wallpapers (MotionBGs, MoeWalls, DesktopHut) and pictures (Wallhaven) inside the app.
- **Widgets:** Mond-style clock, calendar, PC stats, notes and more. Drag them anywhere.
- **16 themes and 17 fonts,** and you can save your own themes and add your own fonts.
- **Colours:** 24 ready ones, or mix your own for the clock, the widgets and the lock screen.
- **Lock screen:** its own wallpaper, text, font and colour.
- **Light on your PC:** pauses while a game or full-screen window covers the desktop, and can make smaller copies of videos that are too big for your screen.

| | |
|---|---|
| ![Wallpapers](docs/wallpapers.png) | ![Themes](docs/themes.png) |
| ![Colours](docs/colours.png) | ![Widgets](docs/widgets.png) |

## Build it

You need [Rust](https://rustup.rs) and mingw-w64. On Linux or WSL:

```sh
rustup target add x86_64-pc-windows-gnu
sudo apt install mingw-w64 nsis
cargo build --release --target x86_64-pc-windows-gnu
sh setup/make.sh    # makes setup/Livora-Setup.exe
```

To run it without installing, keep `Fonts` and `Wallpapers` next to `Livora.exe`.

## How it is built

- One small background program plays the wallpaper. The settings window is a separate process, so closing it gives back all of its memory.
- Drawing uses Direct3D 11, Direct2D and DirectWrite. Video uses Media Foundation. The only dependency is the `windows` crate.

| File | What is in it |
|---|---|
| `src/engine.rs` | the player, widgets and lock screen picture |
| `src/media.rs`, `src/fit.rs` | videos, GIFs, pictures, and making smaller copies |
| `src/ui.rs`, `src/motion.rs` | the settings window and its animations |
| `src/web.rs`, `src/pages.rs`, `src/online.rs` | online search and downloads |
| `src/config.rs`, `src/fonts.rs`, `src/mover.rs`, `src/pure.rs` | settings, themes, fonts, moving widgets, small helpers |

## Privacy

No accounts and no tracking. Livora only goes online on the Online page, to search and download what you pick.

## Good to know

- The live wallpaper sites have no official link for apps. Livora reads their normal pages, so a site can stop working if it changes or blocks apps.
- Wallpapers from those sites belong to their artists. Keep them for your own use.
- The Mond clock is based on the Rainmeter skin "Mond" by Connect-R. Its Anurati font is **not** included, because its licence isn't clear. Livora uses Quicksand instead. If you have Anurati, put `Anurati.otf` in the `Fonts` folder.
- The other fonts are free to share. Their licences are in `Fonts/licences`.
