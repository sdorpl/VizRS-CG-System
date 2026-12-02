<!-- translation-source: README.md d92a76a040c1 -->
[Polski](README.md) · **English**

# VizRS — Live CG Graphics for OBS Studio (2.0)

Lightweight clone of the **Viz Artist** (template design) + **Viz Trio** (page playout) duo, written in Rust. Vizrt concept equivalents: [DOKUMENTACJA §1](docs/DOKUMENTACJA.md#1-czym-jest-vizrs) (in Polish). Graphics render as a transparent 1920×1080 page that OBS (or vMix, Tricaster, ATEM via Fill/Key) captures through a **Browser Source**.

- Single executable, **zero dependencies** (custom HTTP/1.1, SSE, JSON, OSC) — compiles and runs offline, with built-in fonts.
- UI (Trio, output; frozen Artist) is embedded in the binary. Optional native window `vizrs-shell` (Trio, output) is a separate program.
- Scene design: install the separate **[VizRS CG Artist](https://github.com/sdorpl/VizRS-CG-Artist/releases)** application (`vizrs-cg-artist`, Tauri 2: Linux .deb/.rpm/AppImage, Windows .msi/installer, macOS .dmg; works without a server, sends scenes to the vizrs server).
- Show in `vizrs-data/show.json`, graphic files in `vizrs-data/assets/`, backups in `vizrs-data/backups/`.

## VizRS Suite

VizRS CG System is one of three applications in the VizRS suite that are meant to be **always compatible** with each other: **VizRS CG System** (this repo; graphics engine, Trio, `/output`), [VizRS CG Playout](../VizRS%20CG%20Playout) (graphics and live slots on ErsatzTV channels and channel panel over legacy ErsatzTV – formerly VizRS Live), and [VizRS CG Artist](../VizRS%20CG%20Artist) (graphics and animation editor). Interfaces and compatibility rules: [DOKUMENTACJA §1](docs/DOKUMENTACJA.md#pakiet-vizrs--zgodność-aplikacji).

## Running

```bash
./start-linux.sh                          # ready binary bin/linux-x86_64/vizrs, data in ./vizrs-data
cd source && cargo build --release        # build from source
./target/release/vizrs                    # server; Windows: target\release\vizrs.exe
./target/release/vizrs trio               # Trio app window (frameless Edge/Chrome/Chromium) + server
./target/release/vizrs trio --connect https://cg.example.pl --token …   # window for VPS server
```

Packages `.deb`, `.rpm` (since 26.11.17) and AppImage (`VizRS-Trio-…AppImage`), Windows installer (`VizRS-Trio-…-setup.exe`), macOS app (`VizRS-Trio-…-macos-arm64.dmg` – Apple Silicon, since 26.11.15, and `…-macos-x86_64.dmg` – Intel, since 26.12.1, with **VizRS Trio.app**), binaries, and Docker image are available in [GitHub Releases](https://github.com/sdorpl/VizRS-CG-System/releases).

| Address | What it is |
|---|---|
| http://localhost:8088/ | start page, OBS connection, API summary |
| http://localhost:8088/artist | **Artist** – frozen fallback in browser (main editor: [VizRS CG Artist](https://github.com/sdorpl/VizRS-CG-Artist/releases)) |
| http://localhost:8088/trio | **Trio** – playout |
| http://localhost:8088/output | **output for OBS** (transparent) |

In OBS: Sources → **+** → **Browser**, URL `http://localhost:8088/output`, 1920 × 1080.
Options (`--port`, `--bind`, `--token`, `--data`…, `VIZRS_*` variables): `vizrs --help` and [DOKUMENTACJA §12](docs/DOKUMENTACJA.md#12-uruchamianie-opcje-bezpieczeństwo).
By default, the server listens only on `127.0.0.1`; on a network, it requires a token.

## Documentation

| Document | Audience |
|---|---|
| [Beginner's Guide](docs/GUIDE-beginner.en.md) | new operator / designer – first graphics on air in 5 minutes |
| [Full Documentation](docs/DOKUMENTACJA.md) (in Polish) | everyone – model, Artist, Trio, output, text, ticker, options, data |
| [API](docs/API.md) (in Polish) · [Companion](docs/COMPANION.md) (in Polish) | integrators, directors (HTTP, TCP, OSC, webhook, Stream Deck) |
| [Runbook](docs/RUNBOOK.md) (in Polish) | technical duty – failures, VPS/Docker, Render.com, pre-broadcast checklist |
| [Graphics Packages](examples/README.md) (in Polish) | ready-made INFO24 and R7 NEWS packages (`.cgpack`) |
| [Changelog](CHANGELOG.md) (in Polish) | everyone |
| [All Documents Index](docs/README.md) (in Polish) | including work status, known gaps, plans |

Developers and agents: [CLAUDE.md](CLAUDE.md) (in Polish) (rules, structure, tests, commits).

## License

MIT – [LICENSE](LICENSE). Third-party components (fonts, libraries, images): [THIRD-PARTY.md](THIRD-PARTY.md). Overview of the entire VizRS suite: [sdorpl/VizRS](https://github.com/sdorpl/VizRS).
