# VizRS CG System – mapa plików

Co gdzie leży w repozytorium (wyjęte z `CLAUDE.md` 2026-11-28 – czytaj na żądanie; najpierw graf `/graphify`). Nowy albo przeniesiony plik = wiersz tutaj w tym samym commicie. Opis działania: [DOKUMENTACJA.md](DOKUMENTACJA.md).

## Struktura

| Ścieżka | Rola |
|---|---|
| `source/src/main.rs` | serwer HTTP (połączenia, limity, SSE), tryb okna (`app_window`) |
| `source/src/routes.rs` | routing `/health` i `/api/*` |
| `source/src/commands.rs` | komendy tekstowe (`exec_command`, `@kanał`): port TCP 6100, OSC, makra, komendy zbiorcze |
| `source/src/static_files.rs` | pliki statyczne: UI wbudowane w binarkę (`STATIC`, `include_str!`), fonty, `/assets/*`, `mime`, `safe_name` |
| `source/src/config.rs` | opcje CLI i zmienne `VIZRS_*` (czysty parser), komendy `serve`/`artist`/`trio`/`output`, `--healthcheck` |
| `source/src/app.rs` | okna aplikacji: wyszukiwanie Chromium/Edge, argumenty `--app`, profil, `--connect` |
| `source/src/datalock.rs`, `client.rs`, `shutdown.rs` | blokada katalogu danych (`.vizrs.lock`), klient HTTP GET, SIGTERM/Ctrl+C bez zależności |
| `source/src/bin/vizrs-app.rs` | uruchamianie okien bez konsoli (Windows) |
| `source/render/` | `vizrs-render` – renderer natywny dla playoutu kanału (tiny-skia, rustybuzz): `stream` (klatki przez stdin/stdout), `frame`, `check`, `bench`, `bounds` (granice stron dla stref VizRS CG Playout), `thumb` (miniatury stron dla panelu VizRS CG Playout); osobny workspace z zależnościami (DOKUMENTACJA §10.1) |
| `source/shell/` | `vizrs-shell` – okno natywne Trio i wyjścia na Tauri 2 (WebKitGTK / WebView2 / WKWebView): menu, „Zapisz jako”, pytanie przy zamknięciu, okno połączenia (`ui/connect.html`), jedna instancja, pisownia pl; `tauri.conf.json` + `tauri.bundle.json` (paczki z serwerem `vizrs` obok okna); bez Artist (`artist` odsyła do VizRS CG Artist); osobny workspace z zależnościami |
| `source/shell/src/lang.rs` | język okna, źródło kopii w Artist i CG Playout |
| `source/src/engine/` | silnik: typy i `Engine::new` (`mod.rs`); `onair.rs` (TAKE/CONTINUE/OUT/UPDATE/ARM, deploy, warstwy), `channels.rs` (anteny kanałów), `dock.rs`, `rundown.rs` (rundowny, makra, karuzela), `show.rs` (edycja show, presety, Word Replace), `persist.rs` (zapis atomowy, biblioteka show, kopie), `sse.rs` (subskrypcje, snapshoty), `locks.rs`, `diag.rs` (błędy scen, `/health`); testy w `tests.rs` |
| `source/model/` | crate `vizrs-model` (bez zależności, plan Artist A1): `json.rs` (własny JSON), `validate.rs` (schemat i limity show: sceny, strony, playlisty, rundowny, makra, `fieldMeta`, presety, Word Replace), `ticker.rs` (zapis wiadomości tickera `KAT|treść`, komendy `TICKER`), `native.rs` (sprawdzenie „pójdzie natywnie?” – lista braków renderera `vizrs-render`, wspólna z VizRS CG Artist); serwer importuje je jako `crate::json` itd. (`use vizrs_model::…` w `main.rs`) |
| `source/src/guard.rs` | tokeny (operator, wyjście tylko do odczytu), ochrona przed obcymi witrynami (CSRF), spowalnianie złych prób |
| `source/src/panel_login.rs` | logowanie kontami panelu VizRS CG Playout (`--panel-login`, przełącznik w panelu): sesje `vizrs_session`, sprawdzanie w panelu co minutę |
| `source/src/backup.rs`, `audit.rs` | kopie zapasowe show, log audytowy |
| `source/src/osc.rs`, `hook.rs` | OSC (UDP), webhook |
| `source/src/http.rs` | własny parser HTTP/1.1 (JSON – `source/model/src/json.rs`) |
| `source/src/fonts.rs`, `fonts_data.rs` | wbudowane fonty offline (`/fonts/fonts.css`) |
| `source/web/renderer.js` | `ScenePlayer`, `PROPS`, `TYPES`, krzywe, pola, autofollow, tekst, ticker, zegar |
| `source/web/artist.html`, `artist.js` | edytor scen (zamrożony – zapas w przeglądarce); skrypt poza HTML (CSP) |
| `source/web/trio.html` | playout – jedna strona na stanowisko i telefon (układ dotykowy ≤ 760 px, jak panel VizRS CG Playout); HTML i style, skrypt w `web/trio/` |
| `source/web/trio/` | moduły ES Trio: `core.js` (DOM, antena, API, show i stan, blokady), `pages.js` (lista stron, edytor), `preview.js` (zoom podglądu), `fields.js` (pola, reguły, Word Replace, zapis), `onair.js` (sterowanie anteną), `rundown.js` (playlisty, rundown, makra), `system.js` (stan systemu, biblioteka show, import/eksport, klawiatura, okno natywne), `mobile.js` (telefon), `main.js` (wejście: `init()` modułów po kolei, zdarzenia z serwera); zmienne innego modułu przypisuje się przez `set…()` |
| `source/web/trio-sw.js`, `trio.webmanifest`, `trio-icon.*`, `login.html` | Trio jako aplikacja na telefon (PWA): service worker, manifest, ikony, ekran logowania |
| `source/web/dom.js` | zapis HTML do DOM: szablon `html` z automatycznym escapowaniem, `raw`, `setHtml`, `appendHtml`, `replaceHtml` – jedyne miejsce z `innerHTML` (zasada „Dane z zewnątrz są obce”); kopia w VizRS CG Artist (`tools/sync-cg.sh`) |
| `source/web/dialogs.js`, `native.js` | okna pytań aplikacji (`ask`, `askText`, `choose`) zamiast `confirm()`/`prompt()`; most strony z oknem natywnym |
| `source/web/toast.js`, `menu.js` | wspólne moduły pakietu (PLAN-ui U5): komunikat `.toast` (`toast(tekst, 'ok' \| 'bad')`) i menu kontekstowe `.ctxmenu` (`openMenu`, `buildMenu`, `closeMenu` – w granicach okna, zamykanie kliknięciem obok, Esc, utratą fokusu); kopie w VizRS CG Artist i panelu VizRS CG Playout |
| `source/web/field-rules.js` | reguły pól (limity, wersaliki, typografia) |
| `source/web/output.html`, `output.js` | wyjście OBS (`?layers`, `?bus=preview`, `?mode=fill|key`, `?bg`, `?checker`) |
| `source/web/index.html` (`index.js`), `login.html` (`login.js`), `native-class.js`, `ui.css`, `ui-frozen.css` | strona startowa; `ui.css` – style własne Trio i Artist (ładowane po `vizrs-ui.css`; tryb okna, ikony, płaska powierzchnia aplikacji); `ui-frozen.css` – zamrożony dawny wygląd tylko dla `/artist` (strona startowa i logowanie – `vizrs-ui.css`) |
| `source/web/ui-kit.html` (`ui-kit.js`) | wzorzec UI `/ui-kit` – galeria komponentów `vizrs-ui.css` (PLAN-ui U2), tylko rdzeń stylu, bez API |
| `source/web/vizrs-ui.css` | wspólny rdzeń wyglądu rodziny VizRS (tokeny i wszystkie kontrolki wspólne – przyciski, pola, panele, tabele, okna, okna pytań `dialogs.js`, komunikaty, pasek narzędzi, listy, segmenty, przełącznik, menu kontekstowe, diody, pasek stanu, przyciski komend emisji `button.cmd`); źródło kopii w VizRS CG Playout (`panel/scripts/sync-ui.sh`) i VizRS CG Artist (`tools/sync-cg.sh`), obie sprawdzane w CI (`--check`) – zmieniaj tylko tutaj |
| `source/web/i18n.js` | rdzeń języków, źródło kopii w Artist i CG Playout |
| `source/web/i18n-en.js` | słownik angielski stron i okna Trio |
| `source/web/text-model.js`, `richtext.js` | reguły pól, typografia PL, Word Replace; znaczniki `{b}{i}{u}{c=}{sz=}` i `[[ ]]` |
| `source/web/ticker-model.js`, `ticker-items.js`, `color-picker.js` | model wiadomości tickera; edytor listy wiadomości i wybór koloru (Trio i Artist) |
| `source/web/qr.js` | generator kodów QR offline |
| `source/web/motion.js` | ruch (`node.motion`): krzywe GSAP, presety IN/OUT, efekty tekstu, pętle uwagi, sekwencja `after` – czyste funkcje, rysuje `renderer.js` |
| `source/web/cgpack.js` | paczka belek VizRS `.cgpack` (sceny + strony + grafiki + czcionki): zapis ZIP, odczyt, instalacja plików, plan importu (`planImport`) i import wg planu |
| `source/web/pack-ui.js` | okna paczki wspólne dla Trio i VizRS CG Artist: plan importu (`planDialog`), wybór stron do eksportu (`pickPages`) |
| `source/web/demo_show.json` | show startowy (INFO24) |
| `source/tests/` | `vectors/` (model tekstu; `cgpack-placer.json` – reguły plików paczki, `cgpack-import.json` – odczyt, plan, import i eksport; oba wspólne z VizRS CG Artist), `cgpack.mjs` (reguły paczki), `e2e/` (Playwright; `ui-kit.js` – wzorzec UI), `golden/` (zrzuty wzorcowe) |
| `source/tests/i18n.mjs` | test rdzenia |
| `source/tests/i18n-extract.mjs` | test narzędzia słowników: co jest tekstem UI, a co kodem |
| `source/tests/ui-gate.mjs` | test bramki spójności UI: co jest zmianą wyglądu komponentu rdzenia |
| `source/tools/` | narzędzia pakietów, galerii, filmów i zgodności (`build-packs.mjs`, `gallery.js`, `engines.js`, `video.js`…); pełna lista: DOKUMENTACJA §14 |
| `source/tools/i18n-extract.mjs` | narzędzie słowników, źródło kopii |
| `source/tools/ui-gate.mjs` | bramka spójności UI (sdorpl/VizRS PLAN-ui U7): wygląd komponentów rdzenia tylko w `vizrs-ui.css`, wyjątki `/* ui-wyjatek: powód */`; źródło kopii w Artist i panelu CG Playout |
| `source/tools/i18n-check.sh` | bramka słowników |
| `examples/` | paczki `INFO24.cgpack`, `R7_NEWS.cgpack` (budowa: `tools/build-packs.mjs`); `archiwum/` – źródłowe `.show.json` i `assets/` (używane przez testy) |
| `deploy/`, `render.yaml` | systemd, launchd, Windows (NSSM), Docker compose + Caddy, nginx, Render.com, AppImage, `.deb` i `.rpm` (`deploy/rpm/`), paczka macOS `.app`/`.dmg` (`deploy/macos/`), skróty okien (Linux `.desktop`, Windows `.ps1`) |
| `tools/check-docs.sh` | kontrola dokumentacji stanu (wspólna dla pakietu, kopiowana przez `sync-zasady.sh`): `CHANGELOG.md` niepusty, z „Unreleased” i nagłówkiem wersji z manifestu, bez utraconych wpisów wobec HEAD~1; data `docs/STATUS.md` nie starsza niż wydanie |
| `tools/sync-zasady.sh` | zasady pakietu VizRS (bloki `pakiet:*` w `CLAUDE.md`, `GEMINI.md`, `docs/AGENCI.md`): to repo jest źródłem; pozostałe repo kopiują je tym skryptem (`--check` w CI) |
| `LICENSE`, `THIRD-PARTY.md` | licencja MIT; składniki zewnętrzne (fonty SIL OFL, crate'y okna i renderera) |
| `docs/` | dokumentacja (spis: `docs/README.md`); `docs/plany/` – plany i raport (dokumenty projektowe, nie opis bieżącego działania) |
| `Dockerfile` | obraz `scratch` ze statyczną binarką musl; wieloarchitekturowy (amd64, arm64 z optymalizacją pod Ampere A1 Neoverse-N1: `-C target-cpu=neoverse-n1 -C opt-level=3` przez `rust-lld` bez emulacji QEMU) |
| `bin/linux-x86_64/vizrs` | gotowa binarka Linux (w repo, używa jej `start-linux.sh`) |
| `vizrs-data/` | dane użytkownika (`show.json`, `assets/`, `backups/`, `log.jsonl`) — w `.gitignore`; przy pustym katalogu serwer wczytuje demo |

## Model w skrócie

Show = `scenes[]` (szablony z Artist) + `pages[]` (strona = numer + scena + `values`) + `playlists[]` + `rundowns[]` + `macros[]`.
Scena ma warstwę (`layer`), długość, stop pointy, drzewo węzłów (`nodes`) z `props`, `anim` (klucze `{t,v,e}`), `fields` (właściwość → pole kontrolne)
i `showIf` (wariant). Szczegóły: [docs/DOKUMENTACJA.md](DOKUMENTACJA.md) §3–4.
