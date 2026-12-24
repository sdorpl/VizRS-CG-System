# VizRS CG System

Lekki klon duetu **Viz Artist** (projektowanie szablonów) + **Viz Trio** (playout stron) dla grafiki telewizyjnej na żywo.
Serwer w Rust bez zależności zewnętrznych; grafika renderuje się w przeglądarce jako przezroczysta strona 1920×1080,
którą OBS (albo vMix, Tricaster, ATEM przez Fill/Key) pobiera jako źródło **Przeglądarka**.
Projektowanie scen to od 2026-11-07 osobny program **VizRS CG Artist** (`../VizRS CG Artist`, Tauri 2) – kopiuje moduły
rysowania z `source/web` (`tools/sync-cg.sh` po jego stronie), więc zmiana w `renderer.js` i spółce trafia tam przez synchronizację.
`/artist` w serwerze jest **zamrożony** (zapas do pracy w przeglądarce, do 3.0): tylko poprawki błędów, nowe funkcje Artist – w VizRS CG Artist.

<!-- pakiet:A – blok wspólny pakietu VizRS; źródło: VizRS CG System/CLAUDE.md, kopie: tools/sync-zasady.sh (nie edytuj w kopii) -->
Język pracy z użytkownikiem, dokumentacji dla programistów, komentarzy, komunikatów i UI: **polski** – pisz zgodnie z otoczeniem; **commity i `CHANGELOG.md` – po angielsku** (wpisy do 26.12.x zostają po polsku; zmiany przed wydaniem – sekcja `## Unreleased`). Jedyny wyjątek: sidecar VizRS CG Playout (`src/` w korzeniu tamtego repo) – kod, komentarze i logi po angielsku; jego dokumentacja i panel – po polsku. **UI jest wielojęzyczne**: tekst UI (strony i okna) piszesz po polsku (język źródłowy), a przekład trafia do każdego słownika aplikacji `i18n-<język>.js` w tym samym commicie (rdzeń `i18n.js`, okna – `lang.rs`; bramka `i18n-check.sh`; sdorpl/VizRS `PLAN-i18n.md`); nazwy i treść użytkownika w UI – w `translate="no"`. **Instrukcje użytkownika są dwujęzyczne, domyślnie po angielsku**: `README.md` i instrukcje dla użytkownika (`docs/GUIDE*.md`, `QUICK_START.txt`) piszesz po angielsku (źródło; GitHub domyślnie pokazuje angielski), a przekład polski leży obok (`README.pl.md`, `docs/INSTRUKCJA*.md`, `SZYBKI_START.txt`; przełącznik języka w pierwszym wierszu obu plików) ze znacznikiem `translation-source` i zmienia się w tym samym commicie co źródło (bramka `tools/check-translations.sh`, w CI przez `tools/check-docs.sh`; zmiana źródła, która przekładu nie dotyczy – `tools/check-translations.sh --stamp <przekład>`). Dokumentacja dla programistów (DOKUMENTACJA, API, RUNBOOK, STATUS, LUKI, plany, zasady) – tylko po polsku.

## Pakiet VizRS

To repo jest częścią pakietu **VizRS**. **Centrum projektu (hub i wiki): [sdorpl/VizRS](https://github.com/sdorpl/VizRS)** (lokalnie `../VizRS`) – opis pakietu i każdej aplikacji, styki (`STYKI.md`), zgodność wydań (`ZGODNOSC.md`), stos, porty i spis całej dokumentacji. Co dotyczy więcej niż jednej aplikacji, opisuj tam; szczegóły aplikacji – w jej repozytorium.

| Aplikacja (katalog obok, `../`) | Rola | Dostawca styku |
|---|---|---|
| **VizRS CG System** (`VizRS CG System`) | silnik grafiki: Trio, wyjście `/output`, TCP 6100, HTTP/SSE, `vizrs-render`; źródło wspólnego kodu i zasad pakietu | protokół VizRS, `/output`, `vizrs-render`, format show i `.cgpack` (`docs/API.md`) |
| **VizRS CG Artist** (`VizRS CG Artist`) | edytor scen i animacji (Tauri 2) | – (klient CG System) |
| **VizRS CG Playout** (`VizRS CG Playout`) | sidecar grafiki i live ingest obok ErsatzTV; panel kanału nad ErsatzTV legacy (`panel/`, dawny VizRS Live): VizRS Bridge, natywny klient panelu; stos compose | Live API `:7700`, API panelu i most `/vizrs-bridge/*` (`docs/API.md`) |

VizRS Live (panel, most, okno) połączono 2026-11-15 z VizRS CG Playout w jeden produkt **„VizRS CG Playout”** z jedną wersją i jednym wydaniem (decyzja D1, plan: sdorpl/VizRS §3); repo `sdorpl/VizRS-Live-Playout` przechodzi do archiwum.

Zgodność – wszystkie aplikacje w bieżących wersjach działają razem:
- **Aplikacje rozmawiają tylko przez styki** z `STYKI.md` (TCP 6100, HTTP/SSE, `/output`, `vizrs-render`, format show i `.cgpack`, Live API, API panelu, most) – bez czytania plików, baz i katalogów danych sąsiada.
- **Styk zmienia się po obu stronach w tym samym cyklu.** Opis styku jest u dostawcy; klient opisuje tylko, jak z niego korzysta.
- **Starsza wersja sąsiada nie psuje aplikacji ani emisji** – brak nowego pola lub ścieżki to „niedostępne w tej wersji”, nie błąd.
- **Wydania razem:** przed wydaniem sprawdź z bieżącymi wersjami sąsiadów; zmianę wymagającą nowszego sąsiada odnotuj w `CHANGELOG.md` z minimalną wersją.
- **Po wydaniu – centrum projektu (tylko przy wydaniu):** w sdorpl/VizRS wiersz w `ZGODNOSC.md` (wersja, data, pliki, nowe minimalne wersje sąsiadów); zmiana funkcji albo styku – także README (§1–§2, z przekładem `README.pl.md`) i `STYKI.md`; nowy dokument – wiersz w spisie dokumentacji README. Stanu planów aplikacji centrum nie powtarza (README §9 odsyła do `docs/STATUS.md` aplikacji) – zmiana stanu punktu nie wymaga commitu w centrum.
- **Plan w innym repo:** wdrożenie punktu planu, który leży w sąsiednim repozytorium (np. A1 Artist w CG System, renderer natywny w CG System i CG Playout), aktualizuje stan tego planu w tym samym cyklu – commit w repo planu, nie tylko w repo kodu.
<!-- /pakiet:A -->

<!-- tylko-claude -->
## Zacznij każdą sesję tutaj

<!-- pakiet:S -->
- Przeczytaj [docs/STATUS.md](docs/STATUS.md) (etap, następne zadanie), [docs/LUKI.md](docs/LUKI.md) (braki G1 niezawodność i bezpieczeństwo → G2 wierność → G3 funkcje), `git log -5 --format='%h %s'` i `git status`.
- **Czytaj zakres, nie całe pliki.** Duże dokumenty (`docs/DOKUMENTACJA.md`, plany, `docs/API.md`, `CHANGELOG.md`) – najpierw nagłówki (`grep -n '^#'`), potem właściwy § (`offset`/`limit`). Przy zmianie zachowania przeczytaj jego § DOKUMENTACJI – zaktualizujesz go w tym samym commicie. Praca wg planu: tabela punktów i opis swojego punktu; analizy i opisy punktów zrobionych są w `docs/plany/archiwum/` – tylko gdy punkt się do nich odwołuje.
- **Długie wyjścia do pliku.** Bramka, kompilacja, testy, logi kontenerów – przekieruj do pliku w katalogu tymczasowym i czytaj `tail`/`grep` (błędy, podsumowanie), nie całość.
- **Najpierw graf.** Pytania o kod, zależności plików i styki: `/graphify query "<pytanie>"` (inne agenty: `graphify query|explain|path`; graf repo `graphify-out/graph.json`, pakietu `--graph "../graphify-vizrs/pakiet/graphify-out/graph.json"`). Mapa plików: `docs/STRUKTURA.md`. Graf to skrót, nie źródło prawdy – przed zmianą przeczytaj wskazane pliki; bez `graphify-out/` (CI, świeży klon) – zwykłe wyszukiwanie. Po zmianach kodu `../graphify-vizrs/odswiez.sh <fragment nazwy repo>`; ekstrakcja dokumentacji z modelem – tylko na prośbę.
- Zmiana dotyka styku z inną aplikacją – opis styku u dostawcy (tabela „Pakiet VizRS”) i sprawdzenie drugiej strony.
<!-- /pakiet:S -->
- Plany projektu: [docs/plany/](docs/plany/README.md). Przy tickerach: [PLAN-ticker.md](docs/plany/PLAN-ticker.md); przy większych pracach: [PLAN-rozbudowy.md](docs/plany/PLAN-rozbudowy.md); okna aplikacji i serwer VPS/Docker: [PLAN-natywne-i-serwer.md](docs/plany/PLAN-natywne-i-serwer.md); playout kanału (VizRS CG Playout, osobne repo): [PLAN-kanal.md](docs/plany/PLAN-kanal.md), lekkie wyjście: [PLAN-lekkie-output.md](docs/plany/PLAN-lekkie-output.md).

<!-- /tylko-claude -->

## Niepodważalne zasady

### Wspólne dla pakietu

<!-- pakiet:B -->
- **Emisja nie pada przez nasz błąd.** Błędy przez `Result`, limity czasu na połączeniach, blokady odporne na zatrucie; awaria grafiki, panelu albo zapisu na dysk nie zatrzymuje anteny ani kanału.
- **Dane z zewnątrz są obce.** Wejście z sieci, plików, ErsatzTV i sąsiadów – walidacja i limity. DOM: `textContent`, HTML tylko szablonem `html` z `dom.js` (`setHtml` – jedyne `innerHTML`; wyjątek: zamrożony `/artist`) albo `h()` panelu; bez `eval`. Serwer z UI wysyła CSP bez skryptów inline (braki istniejących – w LUKI).
- **Sekrety zostają w oknie albo w serwerze.** Tokeny dokleja pośrednik okna albo serwera – strona ich nie zna; pola sekretów w odpowiedziach maskowane, w logach ich nie ma.
- **Strona nie ma dostępu do systemu.** Okno przyjmuje komunikaty strony tylko z białej listy (`src/bridge.rs`) z limitami i tylko od strony bieżącego serwera (uprawnienie `ipc` dla jednego adresu); okno połączenia wbudowane w binarkę.
- **Żądanie zmieniające stan sprawdza pochodzenie** (`Sec-Fetch-Site`/`Origin`/`Host` albo własny nagłówek); serwery okien – tylko `127.0.0.1`, z sekretem okna.
- **Nowe wejście = granica danych + test** – nowe pole modelu, trasa, opcja, komenda, wiersz białej listy albo komunikat okna: w tym samym commicie limit/walidacja w miejscu granicy („Tego projektu”) i test.
- **Zapis atomowy, jeden zapisujący:** plik tymczasowy, `fsync`, `rename`; katalog danych ma jednego właściciela (`.vizrs.lock` w formacie serwera); uszkodzonego pliku się nie nadpisuje.
- **Zależności tylko z listy.** Serwery `vizrs` i `vizrs-live` – bez zależności; front-end – czysty JS (moduły ES), bez bundlera, bibliotek i CDN. Okna Tauri, renderer natywny i sidecar – tylko crate'y z nagłówka ich `Cargo.toml`; nowa zależność to decyzja użytkownika.
- **Okno to klient:** osobny workspace i `Cargo.lock`, nie wkompilowuje serwera (uruchamia go albo dołącza), nie powiela logiki strony (skróty edycji zostają w stronie).
- **UI wbudowane w binarkę:** nowy plik strony = wpis w `STATIC` (`include_str!`); z dysku – `--web <katalog>`.
- **Kod wspólny tylko przez synchronizację.** Źródłem kodu, wyglądu (`vizrs-ui.css`), modułów okna (`gpu.rs`, `scale.rs`, `screen.rs`, `conn_url.rs`) i zasad jest VizRS CG System; kopie – skrypty `tools/sync-cg.sh`, `scripts/sync-ui.sh`, `tools/sync-zasady.sh` (`--check` w CI), nigdy ręcznie. Cudzy kod – licencja zgodna z MIT i wpis w `THIRD-PARTY.md`. ErsatzTV – tylko przez jego interfejsy (element „script”, ścieżka FFmpeg, startup hook mostu, komendy MediatR), bez kopiowania i zmian.
- **Spójny wygląd pakietu – całe UI, nie tylko barwy.** Każdy ekran każdej aplikacji (strony, okna, AppManager) z komponentów `vizrs-ui.css` (AppManager – kopia w `theme.rs`): czcionka Inter z pakietu, barwy, promienie i cienie z tokenów; przyciski, pola, zakładki, panele, tabele, pigułki stanu, okna dialogowe (`dialogs.js`, nie `confirm()`), komunikaty (`toast.js`), menu kontekstowe (`menu.js`), przyciski komend emisji (`button.cmd`) – wspólne klasy i moduły, aplikacja dokłada tylko układ i treść; pilnuje tego bramka `tools/ui-gate.mjs` w CI każdej aplikacji (wygląd komponentu rdzenia w stylach aplikacji – tylko z `/* ui-wyjatek: powód */`). Nagłówek w jednym wierszu: logo z ikoną aplikacji (`--logo`), nawigacja / kontekst, jedna pigułka stanu, akcje bez ramki, wybór języka, konto; rzadsze akcje w menu, nie w drugim wierszu. Każda aplikacja ma własną ikonę z rodziny pakietu (znak nad napisem VizRS; źródło `icon.svg` w repozytorium). Okna mają to samo menu (Plik / Widok / Pomoc; macOS – menu programu, Edycja, Okno) z Pomoc → Sprawdź aktualizacje i O programie; „O programie”: nazwa, wersja i technika okna, dane aplikacji (serwer, moduły, katalog danych), © VizRS, licencja MIT z `THIRD-PARTY.md`, wydania. Kolor spoza tokenów tylko dla treści (grafika, wideo, narzędzia kanwy). Nowy wspólny element UI – najpierw w CG System, w pozostałych aplikacjach w tym samym cyklu; odstępstwo z powodem – w DOKUMENTACJI aplikacji. Plan: sdorpl/VizRS `PLAN-ui.md`.
- **Licencja MIT** (`LICENSE`, `Copyright (c) 2026 sdorpl`, pole `license` w manifestach).
- **Wersja rok.miesiąc.rewizja** (`26.11.1`, `26.11.2`, w grudniu `26.12.1`; bez zer wiodących). Znacznik `v<wersja>` = wersja we wszystkich manifestach („Tego projektu”). Wydania z `main` (`main-oldstable` – stan sprzed 26.11.1), tylko przez `release.yml`: wywołuje `ci.yml` tego commita, sprawdza manifesty, publikuje po zielonym.
- **Gdzie co opisywać:** README wprowadza i odsyła; działanie, opcje i zmienne – tylko `docs/DOKUMENTACJA.md` (nie powielaj w README, planach, STATUS ani `CLAUDE.md`); API dostawcy – `docs/API.md`; praca użytkownika – `docs/INSTRUKCJA*.md`; wdrożenie i awarie – `docs/RUNBOOK.md`; mapa plików – `docs/STRUKTURA.md`; plany – `docs/plany/` + wiersz w `docs/plany/README.md` (tabela „Punkt | Zakres | Wymaga | Stan”, opis punktu wykonalny w świeżej sesji, jeden punkt = jedna sesja; opisy zrobionych punktów i zamknięte analizy – do `docs/plany/archiwum/`); cały pakiet – sdorpl/VizRS.
- **Dokumentacja razem z kodem:** commit zmieniający zachowanie (UI, API, format, opcje, obrazy) aktualizuje DOKUMENTACJĘ, a przy codziennej pracy – instrukcję; API – `docs/API.md`; wdrożenie – RUNBOOK; zmiany – `CHANGELOG.md` („Unreleased”, po angielsku); zamknięta luka – wiersz z `docs/LUKI.md` usunięty; nowy albo przeniesiony plik – `docs/STRUKTURA.md`.
- **Stan – jedno źródło, wszystkie miejsca w jednym commicie.** Stan punktu (zrobione / częściowo / czeka / decyzja / propozycja, z wersją) trzyma tabela planu; nagłówek planu, wiersz w `docs/plany/README.md` i `docs/STATUS.md` podają go krótko, LUKI – tylko braki. Wydanie aktualizuje STATUS (data, etap, następne); scalenie do `main` usuwa zapisy „na gałęzi X”. Nowa propozycja od razu dostaje wiersz z numerem (numerów nie używa się ponownie). `CHANGELOG.md` tylko się wydłuża – pilnuje tego i daty STATUS `tools/check-docs.sh`.
- **Produkcji i danych użytkownika nie ruszaj bez prośby.** Testy na kopii danych, innym porcie (`--port 8099`, `--tcp 0`) albo stosie testowym; działających serwerów, stosów i kontenerów nie zatrzymuj (mogą nadawać); po teście w Dockerze sprzątasz tylko swoje – bez `down -v` i `volume prune`. Wyjątki – „Tego projektu”.
- **Zobacz wynik:** przy pracy nad UI zrzut ekranu (Playwright, PNG poza repo) obejrzany przed commitem.
<!-- /pakiet:B -->

### Tego projektu

- **Rdzeń bez zależności:** `source/Cargo.toml` (`vizrs`) nie ma sekcji zależności – własny HTTP/1.1, SSE, JSON, OSC; wyjście działa offline.
- **Okno `source/shell/`** (`vizrs-shell`, Tauri 2, [PLAN-wyglad-live-i-tauri.md](docs/plany/PLAN-wyglad-live-i-tauri.md) T1): crate'y z nagłówka `source/shell/Cargo.toml`; zasobnik i skróty globalne tylko tutaj (prośba użytkownika 2026-11-24); uruchamia `vizrs serve --idle-exit` albo dołącza do działającego. Zmiana renderera → `node tools/engines.js` (Chromium vs WebView okna – 0 różnic).
- **Jeden renderer:** `web/renderer.js` (`ScenePlayer`) rysuje wyjście OBS, podgląd Trio i kanwę Artist – logiki rysowania nie duplikuj.
- **Renderer natywny `source/render/`** (`vizrs-render`, [PLAN-native.md](docs/plany/PLAN-native.md)) – drugi wykonawca tej samej semantyki dla playoutu kanału bez GPU, crate'y z nagłówka `source/render/Cargo.toml`; czego nie umie, zgłasza (`check`, flaga klatki) zamiast zgadywać. Zmiana rysowania, tekstu, krzywych albo tickera w `renderer.js` → ta sama w `source/render/` + `node tools/native-compare.js`; zmiana w `motion.js` → ta sama w `source/render/` i `source/model/src/native.rs` + `node tools/motion-compare.js`.
- **Miejsca zasad pakietu:** granica danych – `source/model/src/validate.rs` (każdy zapis show; nowe pole = reguła + test); pochodzenie żądań i tokeny – `source/src/guard.rs`; biała lista okna – `source/shell/src/bridge.rs` (`allow_server`); zapis atomowy i blokada – `source/src/engine/persist.rs`, `datalock.rs`; odporność – blokady `lk()`, wolny klient SSE odłączany.
- **Model tekstu** (`web/text-model.js`) pilnują wektory `source/tests/vectors/*.json` – zmiana zachowania = zmiana wektorów w tym samym commicie.
- **UI w binarce:** `STATIC` w `source/src/static_files.rs`, z dysku `--web source/web`. `start-linux.sh` uruchamia `bin/linux-x86_64/vizrs` z repo – commit zmieniający UI albo serwer podmienia ją na `source/target/release/vizrs` (`vizrs-shell` – commit zmieniający `source/shell/`).
- **Gdzie co opisywać (uzupełnienie):** paczki – `examples/README.md`; instrukcja operatora – `docs/INSTRUKCJA-poczatkujacy.md`; API (TCP 6100, HTTP/SSE, `/output`, `vizrs-render`) – `docs/API.md`; model show – DOKUMENTACJA §3–4.
- **Manifesty wersji:** `source/Cargo.toml`, `source/shell/Cargo.toml`, `source/shell/tauri.conf.json` (`source/render/` ma własną wersję protokołu; po zmianie wersji odśwież też `source/render/Cargo.lock` – `cargo update -p vizrs-model --offline`, inaczej budowa `--locked` w obrazie VizRS CG Playout pada).

## Współpraca z Gemini

<!-- pakiet:C -->
Szczegóły: [docs/AGENCI.md](docs/AGENCI.md) (wspólny dla pakietu). W skrócie:

- **Claude dowodzi i jako jedyny pisze kod** (lista „Kod” niżej oraz zasady, CI, Docker, testy, skrypty, manifesty, licencje, białe listy, decyzje w planach). **Gemini** redaguje wskazane pliki z listy „Dokumentacja”, uruchamia bramkę z listy „Bramka” i streszcza wynik, streszcza długie wyjścia, przeszukuje źródła (sąsiednie repo – tylko do czytania); nie commituje.
- **Kontekst Gemini:** `agy` sam wczytuje `AGENTS.md` i `GEMINI.md` (także w `-p`; importów `@plik` nie rozwija). `AGENTS.md` to **wyciąg** z `CLAUDE.md` bez części `<!-- tylko-claude -->` (start sesji, uruchamianie, testy, commity) – generuje go `tools/sync-zasady.sh`, `--check` porównuje; zwykły plik, nie dowiązanie (Portainer GitOps odrzuca symlinki). `GEMINI.md` i `docs/AGENCI.md` – wspólne dla pakietu.
- **Wywołanie:** `PATH="$HOME/.gemini/bin:$PATH" agy-delegate [-m "Gemini Hydrogen (Medium)"] [--digest] [--mode plan] --dir . "<zlecenie>"` (albo `--tier flash|flash-lo|pro` – modele z ustawień wtyczki, dziś Gemini Helium Medium/Low/High; przełączniki `agy` – AGENCI §5). Kody: 10 limit, 11 logowanie, 12 czas, 14 brak modelu, 15 odmowa uprawnień, 3 pusta odpowiedź; na stderr `AGY_USAGE`. Tylko subskrypcja Google. `--yolo` / `--dangerously-skip-permissions` – nigdy (zgoda na cały komputer). Polityka z tego bloku zastępuje wstrzykiwaną przez wtyczkę antigravity (jej `coding_policy` – wyłączone).
- **Próg opłacalności:** zlecenie ma koszt stały (zlecenie, czekanie, przegląd) – małe i wymagające decyzji zadania rób sam. Zlecaj duże porcje tekstu przy niewielu decyzjach (proza dokumentacji, też w kilku repo naraz; przeszukanie dużych źródeł; nieustrukturyzowane logi), jedno duże zamiast wielu małych, ze streszczeniem (`--digest`). Plików przerobionych przez Gemini nie czytaj ponownie – przeglądaj diff.
- **Weryfikacja:** przed zleceniem `git status` (i `git diff`, gdy pliki mają zmiany), po – diff razem z usuniętymi wierszami. Kod 0 i „gotowe” niczego nie dowodzą; bramkę uruchom sam, w czystym stanie (`agy` potrafi połatać środowisko, żeby test przeszedł); liczby, ścieżki i stany sprawdź z kodem.
<!-- /pakiet:C -->

### Ten projekt

- **Kod (tylko Claude):** `source/**` – serwer (`source/src/*.rs`; `validate.rs` – granica danych, `guard.rs` – tokeny i CSRF), strony i moduły `source/web/*` (wkompilowane w binarkę), okno `source/shell/` (`src/bridge.rs` – biała lista), renderer `source/render/`, testy i narzędzia; `deploy/**`, `start-*`, `build-*`, `bin/`, `examples/*.cgpack`, `examples/**/*.json`, `render.yaml`, `Dockerfile`, `tools/sync-zasady.sh`, `tools/check-docs.sh`.
- **Dokumentacja (Gemini – tylko pliki wskazane w zleceniu):** `README.md`, `README.pl.md`, `CHANGELOG.md`, `SZYBKI_START.txt`, `QUICK_START.txt`, `examples/README.md`, `docs/DOKUMENTACJA.md`, `docs/INSTRUKCJA-poczatkujacy.md`, `docs/GUIDE-beginner.md`, `docs/API.md`, `docs/COMPANION.md`, `docs/RUNBOOK.md`, `docs/STATUS.md`, `docs/LUKI.md`, `docs/README.md`.
- **Bramka (Gemini może uruchomić i streścić):** `cargo clippy --manifest-path source/Cargo.toml --all-targets -- -D warnings`, `cargo test --manifest-path source/Cargo.toml`, `cargo build --release --manifest-path source/Cargo.toml` (okno i renderer: `source/shell/Cargo.toml`, `source/render/Cargo.toml`); `cargo fmt` tylko z `--check`.

<!-- tylko-claude -->
## Uruchamianie

```bash
./start-linux.sh                                   # bin/linux-x86_64/vizrs --data ./vizrs-data
cd source && cargo build --release                 # budowa
./target/release/vizrs --data ../vizrs-data --web web   # UI z dysku (bez przebudowy przy zmianach web/)
```

| Adres | Co |
|---|---|
| `http://localhost:8088/` | strona startowa |
| `/artist` | Artist — projektowanie scen (zamrożony; właściwy edytor: VizRS CG Artist) |
| `/trio` | Trio — playout; na telefonie i w wąskim oknie układ dotykowy (`/mobile` przekierowuje tutaj) |
| `/output` | wyjście dla OBS (przezroczyste) |
| `/ui-kit` | wzorzec UI – galeria komponentów `vizrs-ui.css` (PLAN-ui U2) |

Do testów ręcznych uruchamiaj osobny serwer na kopii danych i innym porcie (`--port 8099 --tcp 0 --data <kopia>`), żeby nie ruszać `vizrs-data/` użytkownika.

## Testy (bramka przed commitem)

```bash
cd source
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
node tests/vectors/run.js
node tests/e2e/run.js target/release/vizrs        # Trio/Output (Playwright, PLAYWRIGHT_DIR=…)
node tests/e2e/mobile.js target/release/vizrs     # Trio w układzie telefonu
node tests/e2e/artist.js target/release/vizrs     # Artist (zamrożony /artist)
node tests/e2e/pack.js target/release/vizrs       # paczka .cgpack
node tests/e2e/app.js target/release/vizrs        # okna aplikacji (udawana przeglądarka)
node tests/e2e/panel-login.js target/release/vizrs   # logowanie kontami panelu (udawany panel)
node tests/e2e/ui-kit.js target/release/vizrs        # wzorzec UI /ui-kit (komponenty vizrs-ui.css)
node tests/ui-gate.mjs && node tools/ui-gate.mjs web   # bramka spójności UI (wygląd komponentów tylko w vizrs-ui.css)
(cd shell && cargo clippy --all-targets -- -D warnings && cargo test && cargo build --release)   # okno natywne
node tests/e2e/shell.js target/release/vizrs shell/target/release/vizrs-shell     # okno natywne w działaniu (otwiera okna)
node tests/e2e/native-smoke.js target/release/vizrs shell/target/release/vizrs-shell   # test dymny okna (CI: Windows z instalatora, macOS)
node tools/engines.js target/release/vizrs shell/target/release/vizrs-shell       # zgodność WebView z Chromium (otwiera okno)
(cd render && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test && cargo build --release)   # renderer natywny
node tools/native-compare.js                      # zgodność renderera natywnego z Chromium (każda obsługiwana strona < 2%)
node tools/motion-compare.js                      # to samo dla ruchu: presety, efekty tekstu, pętle, tło, animowany WebP (< 2%)
node tests/cgpack.mjs                             # reguły zasobów paczki (nazwy, czcionki bez duplikatów)
node tests/motion.js && node tests/e2e/motion.js target/release/vizrs   # ruch (node.motion)
node tests/e2e/golden.js target/release/vizrs     # zrzuty wzorcowe (lokalnie, zależne od fontów)
../tools/sync-zasady.sh --check                  # AGENTS.md = CLAUDE.md (zasady pakietu)
../tools/check-docs.sh                           # CHANGELOG bez utraconych wpisów, nagłówek wersji, data STATUS
```

Playwright nie jest zależnością repo: `PLAYWRIGHT_DIR` wskazuje katalog z `node_modules/playwright` (bez niej – zwykłe `require('playwright')`).
Przy pracy nad UI **zobacz wynik** — zrzut ekranu z Playwright (pliki PNG trzymaj poza repo).

## Commity

<!-- pakiet:D -->
- Jedna spójna zmiana = jeden commit, po angielsku, tylko zielone stany (bramka z „Testy”). **Temat do ~90 znaków** – co i dlaczego (punkt planu: „K15: …”); szczegóły w treści po pustym wierszu, bez powtarzania diffu.
- Pliki dodawaj jawnie (`git add ścieżka`), nie `git add -A`. Nie commituj `target/`, plików wygenerowanych (`gen/`, `permissions/autogenerated/` Tauri, `bin/`, `obj/` mostu .NET), zrzutów, logów, dzienników automatów, plików tymczasowych, `.env` i ich kopii ani sekretów (także w danych startowych).
- Commit i push tylko na prośbę użytkownika.
<!-- /pakiet:D -->
<!-- /tylko-claude -->
