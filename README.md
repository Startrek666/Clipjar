<div align="center">

<img src="images/logo.png" alt="Clipjar" width="170">

# Clipjar

**A fast, lightweight, privacy-first clipboard manager for Windows — written in Rust.**

[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows&logoColor=white)](https://www.microsoft.com/windows)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-CE412B?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![GUI: egui](https://img.shields.io/badge/GUI-egui%2Feframe-1f6feb)](https://github.com/emilk/egui)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Version](https://img.shields.io/badge/version-1.2.0-blue.svg)](Cargo.toml)

English · [简体中文](README.zh-CN.md)

</div>

---

Clipjar keeps a searchable history of everything you copy — **text and images** — and lets you paste any past entry in a couple of keystrokes. Written in **Rust**, it runs quietly in the system tray, stores everything **locally** in a single SQLite database, and never touches the network.

> ⚡ **Lightweight by design:** a single self-contained ~5 MB native executable — no runtime, no installer, no external dependencies. Its background threads are fully event-driven, so it sits idle in the tray using virtually no CPU or memory.

## 📸 Screenshots

<div align="center">
<table>
<tr>
<td align="center"><img src="images/1.png" alt="Main window" width="340"><br><sub><b>Main window</b> — search, filters, and per-item actions</sub></td>
<td align="center"><img src="images/2.png" alt="Settings" width="340"><br><sub><b>Settings</b> — retention, hotkey, theme, and more</sub></td>
</tr>
</table>
</div>

## ✨ Features

- **Captures text & images** — automatically records what you copy as you work.
- **Instant recall** — summon the window with a global hotkey (default `Alt+V`), search, and paste.
- **Smart auto-paste** — pick an entry and Clipjar restores focus to your previous window and pastes it for you (`Ctrl+V`).
- **Deduplication that stays fresh** — identical content isn't duplicated; re-copying an existing item bumps it back to the top.
- **Organize & curate** — filter by **All / Text / Image / Favorites**, star items you want to keep, and edit text entries inline.
- **Images done right** — inline thumbnails with a click-to-open full-size preview; copy images straight back to the clipboard.
- **Copy a selection** — highlight part of an entry and copy just that fragment.
- **Tiny & efficient** — built in Rust as a native binary; no garbage-collected runtime, near-zero idle CPU thanks to event-driven threads.
- **Light & dark themes** — a warm, distraction-free interface in either mode.
- **Bilingual UI** — English and 简体中文 out of the box, with a simple structure for adding more languages.
- **Lives in the tray** — single-instance, minimizes to the system tray on close, optional launch-on-startup.
- **Private by design** — 100% local storage, zero telemetry, no network access.

> ℹ️ Copying **files** from Explorer is not supported yet — Clipjar currently focuses on text and images.

## 🚀 Getting Started

### Download

Grab the latest release executable from the [Releases](../../releases) page and run it — no installer required.

### Build from source

**Prerequisites:** [Rust](https://rustup.rs/) (stable toolchain) on Windows 10/11. SQLite is bundled — no extra system dependencies.

```bash
git clone https://github.com/Startrek666/Clipjar.git
cd Clipjar
cargo build --release
```

The compiled binary is produced in `target/release/`. Release builds are size-optimized (LTO, `opt-level = "z"`, stripped) to keep the executable small.

## 🎮 Usage

| Action | How |
| --- | --- |
| Open Clipjar | Press the global hotkey (default `Alt+V`), or click the tray icon |
| Paste an entry | Double-click it (auto-paste restores focus and sends `Ctrl+V`) |
| Copy part of an entry | Select the text, then click **Copy selected** |
| Preview an image | Click the thumbnail |
| Favorite / edit / delete | Use the star, or the **⋯** menu on each card |
| Search | Type in the search box |
| Hide to tray | Close the window (it keeps running in the background) |
| Quit | Right-click the tray icon → **Quit** |

## ⚙️ Configuration

Open **Settings** (the ⚙ gear in the top-right) to configure:

| Setting | Default | Description |
| --- | --- | --- |
| Storage path | local app-data folder | Where the database and images live *(takes effect after restart)* |
| Retention days | `30` | Entries older than this are cleaned up (favorites are kept) |
| Max items | `5000` | Hard cap on stored entries |
| Max images | `50` | Hard cap on stored images |
| Image size limit | `1024` KB | Larger images are compressed |
| Global shortcut | `Alt+V` | Hotkey to summon the window |
| Auto-paste | On | Restore focus and paste after selecting |
| Launch on startup | On | Start with Windows |
| Theme | Light | Light or Dark |
| Language | English | English / 简体中文 |

**File locations** (under `%LOCALAPPDATA%` / `%APPDATA%`)

- Settings: `settings.json` in your roaming config folder
- Database & images: your local app-data folder (or a custom storage path)
- Log: `clipjar.log` next to the database

## 🧱 Tech Stack

- **Language:** Rust (2021 edition) — a single native binary, no runtime
- **GUI:** [eframe / egui](https://github.com/emilk/egui) 0.29
- **Storage:** SQLite via [rusqlite](https://github.com/rusqlite/rusqlite) (bundled)
- **Platform integration:** Win32 API via the [`windows`](https://github.com/microsoft/windows-rs) crate — global hotkeys, tray icon, auto-paste, autostart
- **Clipboard:** [arboard](https://github.com/1Password/arboard)

### Project layout

```
src/
├── main.rs            # Entry point, threads, font & window setup
├── app.rs             # Main egui app state & update loop
├── clipboard/         # Clipboard monitoring & event processing
├── storage/           # SQLite database, models, migrations
├── system/            # Tray, global hotkey, auto-paste, autostart, single-instance
├── ui/                # Cards, search bar, category tabs, settings, theme
├── i18n/              # Translations (en, zh)
├── config/            # App settings (load/save)
└── utils/             # Text & image helpers
```

## 🤝 Contributing

Issues and pull requests are welcome! A few notes:

- **Adding a language:** create `src/i18n/<code>.rs`, register it in `src/i18n/mod.rs` (the `mod` list, `get()`, and `AVAILABLE_LANGUAGES`). The compiler will tell you if any string is missing.
- Run `cargo build` and make sure it's warning-free before opening a PR.
- This is a Windows-only application due to its deep Win32 integration.

## 📄 License

Released under the [MIT License](LICENSE).
