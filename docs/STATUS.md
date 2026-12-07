# STATUS – stan prac

> Aktualizuj w tym samym commicie, który zmienia stan. Plan: [plany/PLAN-rozbudowy.md](plany/PLAN-rozbudowy.md).
>
> **Ostatnia aktualizacja:** 2026-12-07

## Bieżący etap
**Wydanie 26.12.9** (2026-12-07): sprawdzenie „pójdzie natywnie?” w `vizrs-model` (`native::check_scene`, KN1 planu VizRS CG Artist S22) – `vizrs-render` z niego korzysta; `serde_json` 1.0.157 w rendererze i oknie (RUSTSEC-2026-0649, -0650). 26.12.8 (2026-12-06): przyciski komend emisji w rdzeniu (`button.cmd`), wspólne moduły komunikatu i menu kontekstowego `toast.js` i `menu.js` (sdorpl/VizRS PLAN-ui U5), bramka spójności UI `tools/ui-gate.mjs` w CI (U7). 26.12.7 (2026-12-06): Trio i strona startowa na wspólnych komponentach rdzenia (sdorpl/VizRS PLAN-ui U4) – diody, segmenty, pasek narzędzi, menu kontekstowe, okno ⚙ Stan, pasek stanu; edytor tickera z oknami pytań pakietu; `i18n.js` tłumaczy podpowiedzi pól wielowierszowych. 26.12.6 (2026-12-06): wspólne komponenty w `vizrs-ui.css` (sdorpl/VizRS PLAN-ui U2) – segmenty, przełącznik, menu kontekstowe, diody stanu, pasek narzędzi, listy, pasek stanu i okna pytań w rdzeniu; galeria komponentów `/ui-kit`. 26.12.5 (2026-12-04): spójny UI pakietu (sdorpl/VizRS PLAN-ui U1, U3, U8) – czcionka Inter w `vizrs-ui.css`, nagłówek w jednym wierszu z logo-ikoną aplikacji i akcjami bez ramki, w Trio paczki i kopie show w menu ▾ przy liście show, strona startowa z nagłówkiem aplikacji; zasada Z14 obejmuje całe UI. 26.12.4 (2026-12-03): własna ikona VizRS Trio z napisem VizRS (okno, paczki, instalator Windows, aplikacja na telefonie, favicon stron) – każda aplikacja pakietu ma własną ikonę z jednej rodziny. 26.12.3 (2026-12-03): okno podglądu wyjścia w 16:9 (obszar strony 16:9, kadr kanału widoczny niezależnie od kształtu okna); narzędzie słowników `i18n-extract.mjs` widzi szablony zagnieżdżone, pola etykiet i `data-hint`, nie gubi tekstów po wyrażeniu regularnym we wstawce (test `source/tests/i18n-extract.mjs`); `i18n.js` – pusta wstawka wzorca; podgląd Trio i kanwa `/artist` poza słownikiem (`translate="no"`). 26.12.2 (2026-12-03): spójny wygląd pakietu – strona startowa i logowanie na tokenach `vizrs-ui.css`, jednolite okno „O programie” w oknie Trio (zasada pakietu Z14); instrukcje użytkownika domyślnie po angielsku (`README.md`, `QUICK_START.txt`, `docs/GUIDE-beginner.md`) z przekładem polskim obok. 26.12.1 (2026-12-02): VizRS Trio na macOS Intel (`…-macos-x86_64.dmg`), AppImage z informacją o aktualizacji i `.zsync`, instrukcje użytkownika po angielsku. 26.11.19 (26.11.18 bez wydania): wielojęzyczny interfejs – Trio, strony serwera i okno Trio po polsku albo po angielsku, wykrywanie języka i wybór ręczny (plan pakietu PLAN-i18n I1–I3). 26.11.17 – VizRS Trio jako `.rpm` dla Fedory i openSUSE. 26.11.16 – okno Trio na Tauri 2.13 (`glib` 0.22, `webkit2gtk` 3 – bez ostrzeżenia *unsound*, PLAN-gtk4 K0 w centrum pakietu), stabilniejsze testy e2e. 26.11.15 – CSP stron UI bez skryptów inline (LUKI #21), VizRS Trio na macOS jako `.dmg` (N4.5), audyt zależności, `cookie`/`url` w oknie natywnym, nazwa „panel VizRS CG Playout”. 26.11.14 – przeładowanie Trio bez blokady strony na 45 s, wydanie z bramką CI. 26.11.13 – okno Trio z zasobnikiem, skrótami globalnymi i logowaniem kontem panelu; renderer natywny z ruchem `node.motion` 2D i WebP. Od 26.11.1 (2026-11-12) numeracja rok.miesiąc.rewizja; wersje sąsiadów – `ZGODNOSC.md` w [sdorpl/VizRS](https://github.com/sdorpl/VizRS/blob/main/ZGODNOSC.md).

**Ruch belek (powiązania dock)** – [plany/PLAN-ruch-belek.md](plany/PLAN-ruch-belek.md): wdrożony (2026-11-16) – cel na innej warstwie w wyjściu jednej warstwy (A0b), krzywa `ease` (A1), edytor w VizRS CG Artist (A2), reguła krawędzi z obrysu celu, łańcuch, największe przesunięcie, powrót po OUT celu (B1–B4). Odłożone: ustawianie w Trio (A3), nazwany stos (B5).

**Osobny Artist (VizRS CG Artist)** – krok A7 planu [plany/PLAN-artist-osobny.md](plany/PLAN-artist-osobny.md) wdrożony (2026-11-07): projektowanie scen to od teraz osobny program **VizRS CG Artist** (`vizrs-cg-artist`, repo https://github.com/sdorpl/VizRS-CG-Artist, wydanie 0.3.0 z 2026-11-07, Tauri 2). W `vizrs-shell` okno Artist usunięte – powłoka obsługuje tylko Trio i wyjście (podgląd); `vizrs-shell artist` i podanie pliku kończą się błędem (kod 2) z odesłaniem do VizRS CG Artist. Paczki `.deb` i AppImage bez wpisów Artist (tylko Trio; brak skojarzeń MIME `.cgpack`/`.vizrs.json`), a `/artist` serwera zostaje jako zamrożony zapas w przeglądarce do 3.0.

**Okna aplikacji i serwer** – [plany/PLAN-natywne-i-serwer.md](plany/PLAN-natywne-i-serwer.md): okna aplikacji Trio i serwer na VPS/Docker (wydane w 2.0.1, w `main`).

**Playout kanału** – [plany/PLAN-kanal.md](plany/PLAN-kanal.md): własny playout na bazie ffplayout („VizRS Playout”, repo `VizRS ffPlayout System`) **porzucony 2026-10-24** – repozytorium zostaje jako archiwum i wzorzec. Kanał z grafiką VizRS: **VizRS CG Playout** (sidecar dla ErsatzTV, `../VizRS CG Playout`) – komendy na start klipu, reklamy bez grafiki, wtapianie `/output` bezgłowym Chromium.

**Renderer natywny** – [plany/PLAN-native.md](plany/PLAN-native.md): `vizrs-render` (`source/render/`, w `main`) rysuje antenę bez Chromium dla playoutu kanału (VizRS CG Playout wkompilowuje go w obraz `vizrs-cg`); N1, N2 zrobione, N3/N4 częściowo w 26.11.13 (ruch 2D, WebP nieruchome); następne: reszta N3/N4 (3D, efekty tekstu, pętle, tło, glitch/RGB), pomiar na Ampere A1, N5 (`renderer: auto` domyślnie).

**Artist i model** – A1 [plany/PLAN-artist-osobny.md](plany/PLAN-artist-osobny.md): crate `vizrs-model` (`source/model/`) w 26.11.12, VizRS CG Artist 26.11.12 waliduje nim magazyn lokalny. A5 (`.cgpack` w Ruście) odłożony (decyzja 2026-12-07); T3 (usunięcie `/artist`) – wydanie 3.0.

| Etap | Stan |
|---|---|
| N0 fundament CLI (`VIZRS_*`, `serve`, `--healthcheck`, blokada katalogu danych, token wymagany w sieci) | zrobione |
| N1 Docker i VPS (`Dockerfile`, compose + Caddy, nginx, RUNBOOK, job CI `docker`) | zrobione; obraz sprawdza CI (lokalnie brak Dockera – sprawdzona statyczna binarka musl w pustym środowisku) |
| N2 bezpieczeństwo sieciowe (token wyjścia, spowalnianie prób, limit na adres, termin nagłówków, `--trust-proxy`, `--log-stdout`, SIGTERM) | zrobione |
| N3 okna aplikacji (`vizrs artist|trio|output`, `--connect`, `vizrs-app` bez konsoli, skróty Linux/Windows, wskaźnik połączenia, `tests/e2e/app.js`) | zrobione; Windows/macOS: sprawdzona kompilacja (clippy dla celów), uruchomienie okien – do sprawdzenia na tych systemach |
| N4.1 okno natywne `vizrs-shell` (Trio i wyjście; menu, pisownia pl, dołączanie/uruchamianie serwera, skróty, CI, `tools/engines.js`; Artist to osobny program VizRS CG Artist) | zrobione; Linux sprawdzony w działaniu, Windows – kompilacja (clippy), macOS – CI |
| Krok A7 planu PLAN-artist-osobny (wydzielenie Artist do osobnego programu VizRS CG Artist 0.3.0 na Tauri 2; w `vizrs-shell` tylko Trio i wyjście, `/artist` jako zamrożony zapas w przeglądarce) | zrobione (2026-11-07) |
| N4.2 zasobnik, N4.3 skróty globalne okna Trio | zrobione – wydanie 26.11.13 |
| Instalator Windows (Inno Setup) | zrobione (2.0.20) |
| N4.5 paczka macOS `.app`/`.dmg` (`deploy/macos/`, test z obrazu w CI i wydaniu) | zrobione – wydanie 26.11.15; podpis Apple Developer ID i notaryzacja – brak certyfikatu (LUKI #19) |
| N5 relay i kanały | opcjonalne – czeka na decyzję |

## Zrobione (wg planu)
| Etap | Kroki | Gdzie |
|---|---|---|
| F0 | F0.1 testy (`cargo test`, 72), F0.2 E2E (`tests/e2e/run.js`, `artist.js`), F0.3 zrzuty wzorcowe (`golden.js`, 39 stron), F0.4 CI, F0.5 STATUS/LUKI | `source/tests`, `.github/workflows/ci.yml` |
| F1 | F1.1 token/`--bind`/CSRF, F1.2 kopie show, F1.3 `rev`+409, F1.4 walidacja (`validate.rs`), F1.5 odporność serwera, F1.6 izolacja błędów węzłów + `/api/report`, F1.7 snapshot bez migotania, F1.8 fonty offline, F1.9 `/health` | `engine.rs`, `guard.rs`, `validate.rs`, `fonts.rs`, `renderer.js` |
| F2 | F2.1 rundown, F2.2 skróty stron, F2.3 preview bus + key/fill, F2.4 odroczony szablon + deploy, F2.5 makra/komendy zbiorcze, F2.6 presety segmentów (makra „z anteny”), F2.7 log audytowy, F2.8 znacznik zapisu, F2.9 OSC/webhook/zmienne Companion | `engine.rs`, `main.rs`, `osc.rs`, `hook.rs`, `trio.html` |
| F3 | F3.1 reguły pól, F3.2 tekst sformatowany, F3.3 Word Replace (+ pisownia przeglądarki), F3.4 dock, F3.5 markery/zoom/kopiuj-wklej/ramka/DnD w drzewie, F3.6 presety animacji, F3.7 edycja w podglądzie | `artist.html`, `trio.html`, `richtext.js`, `renderer.js` |
| Ticker | T1 model i parser (`ticker-model.js`, `ticker.rs`, wspólne wektory), T2 renderer (ciągłość przy UPDATE, whip, separatory, błysk, squeeze), T3 edytor wiadomości w Trio, T4 Artist (panel trybu, presety, reguły pola), T5.1 komendy `TICKER`/`/api/ticker`/OSC, T7 testy | [plany/PLAN-ticker.md](plany/PLAN-ticker.md), `web/ticker-*.js`, `src/ticker.rs` |
| Tekst | ściskanie (`squeeze` do `squeezeMin` bez zmiany fontu, `squeeze-shrink`), wskaźnik i ostrzeżenie w Trio, dopasowanie wiadomości tickera | `renderer.js`, `trio.html`, `validate.rs` |
| Paczki i ruch | paczka belek `.cgpack` (sceny + strony + grafiki + czcionki, czcionki z serwera na /output); ruch bez kluczy (`node.motion`: 21 presetów IN/OUT, 30 efektów tekstu na wejściu i 26 na wyjściu, 11 pętli, krzywe GSAP); prosty tryb sekwencji w Artist (kaskada, po kolei, na klucze i z kluczy) | `web/cgpack.js`, `web/motion.js`, `artist.html`, `renderer.js` |
| Lekkie wyjście | `/output?fps=N` (pętla w klatkażu kanału), `?fx=step` (efekty uwagi schodkami), uśpienie pętli bez stron, wskazówki dla scen kanału; L5 (wskaźnik w Artist) – LUKI #20 | [plany/PLAN-lekkie-output.md](plany/PLAN-lekkie-output.md), `renderer.js`, `motion.js`, `output.html` |
| F4 | F4.1 wektory modelu tekstu, F4.3 blokady edycji, F4.4 `deploy/`, runbook | `tests/vectors`, `deploy/`, `docs/` |

## Następne zadanie
Wybierz z [LUKI.md](LUKI.md) pozycję o najwyższym priorytecie (G1 → G2 → G3). Otwarte plany (szczegóły w [plany/README.md](plany/README.md)):
- spójny UI pakietu (sdorpl/VizRS PLAN-ui): U2 wydane w 26.12.6; U4 w Trio i na stronie startowej wydane w 26.12.7, U5 (`toast.js`, `menu.js`, `button.cmd`) i U7 (bramka `tools/ui-gate.mjs`) wydane w 26.12.8 (Artist, panel i AppManager – w ich wydaniach);
- renderer natywny – reszta N3/N4, pomiar na A1 (N0, PLAN-ampere A1/A3/A4), N5;
- KN1 planu VizRS CG Artist `docs/plany/PLAN-kanal-natywny.md` (S22) – **wydane w 26.12.9**: sprawdzenie „pójdzie natywnie?” w `vizrs-model` (`source/model/src/native.rs`), `vizrs-render` z niego korzysta; dalej KN2 w Artist;
- L5 – wskaźnik scen z ciągłym ruchem w Artist (LUKI #20, praca w VizRS CG Artist);
- odłożone: A5 (`.cgpack` w Ruście, decyzja 2026-12-07); do decyzji: T3 (usunięcie `/artist`, 3.0), A3/B5 ruchu belek, P5 przenoszenia, T5.2 tickera, N5; GTK 4 – plan pakietu PLAN-gtk4.md w sdorpl/VizRS (najpierw K0: Tauri 2.13).

## Blokery / uwagi
- Binarki macOS/Windows buduje CI (`.github/workflows/ci.yml`); lokalnie przetestowano tylko Linux x86_64.
- E2E wymaga Playwright (`PLAYWRIGHT_DIR`); zrzuty wzorcowe zależą od maszyny/fontów (test lokalny).
