# Plany i analizy

Dokumenty projektowe: decyzje, etapy i ich uzasadnienie. Bieżący stan prac jest w [../STATUS.md](../STATUS.md), znane braki w [../LUKI.md](../LUKI.md), kolejność domykania otwartych punktów całego pakietu – [PLAN-domkniecie.md w sdorpl/VizRS](https://github.com/sdorpl/VizRS/blob/main/PLAN-domkniecie.md).

| Dokument | Stan | Zakres |
|---|---|---|
| [PLAN-rozbudowy.md](PLAN-rozbudowy.md) | wdrożony (2.0.0) | etapy F0–F4, założenia wierności Viz Artist / Trio Z1–Z10 |
| [PLAN-ticker.md](PLAN-ticker.md) | wdrożony (2.0.0); T5.2 – nie robimy (2026-12-26) | tickery (T1–T7) |
| [PLAN-natywne-i-serwer.md](PLAN-natywne-i-serwer.md) | N0–N4.1 wdrożone (2.0.1), N4.2–N4.3 w 26.11.13, N4.5 (`.dmg`) w 26.11.15; N4.4, N5 – nie robimy (2026-12-26) | okna aplikacji, okno natywne `vizrs-shell`, VPS/Docker |
| [PLAN-gtk4.md](PLAN-gtk4.md) | zastąpiony planem pakietu [PLAN-gtk4.md w sdorpl/VizRS](https://github.com/sdorpl/VizRS/blob/main/PLAN-gtk4.md) (K0–K5, 2026-11-29) – zapis historyczny | przebudowa okna natywnego na Linuksie na GTK 4 i WebKitGTK 6.0 |
| [PLAN-kanal.md](PLAN-kanal.md) | realizacja w ffplayout porzucona (2026-10-24, repo archiwalne); kanał: VizRS CG Playout (ErsatzTV) | VizRS Playout – branding kanału sterowany harmonogramem (Viz Multichannel) |
| [PLAN-native.md](PLAN-native.md) | N1–N5 zrobione (26.12.11); dalej pomiar na A1 (N0) | renderer natywny `vizrs-render` dla playoutu kanału bez GPU: sceny rysowane bez Chromium, braki do Chromium |
| [PLAN-za-chwile.md](PLAN-za-chwile.md) | Z1–Z4 i Z6 wdrożone (Z4: `{next_start_iso}` w CG Playout, 2026-11-24), Z5 niepotrzebne; test na stosie czeka | belka „Za chwilę / Następnie” N s przed końcem audycji: planowanie względem końca w VizRS CG Playout (`on_end`, parametry elementu), scena w VizRS |
| [PLAN-lekkie-output.md](PLAN-lekkie-output.md) | wdrożony (L1–L4 2026-10-24, L5 w VizRS CG Artist 26.12.12) | lekkie `/output` dla bezgłowego Chromium bez GPU (Ampere A1): `?fps=N`, schodkowe efekty, wskazówki dla scen kanału |
| [PLAN-panel-wlasciwosci.md](PLAN-panel-wlasciwosci.md) | P1–P8 wdrożone (P8 – edycja wielu zaznaczonych – w VizRS CG Artist 26.11.5) | prostszy panel Właściwości w Artist: zwijane sekcje, wiersze złożone, tryb podstawowy, widoczność warunkowa, szukanie, zakładki |
| [PLAN-jeden-ruch.md](PLAN-jeden-ruch.md) | J1–J5 wdrożone (2026-11-14; J1–J4 w VizRS CG Artist), J6 przeniesiony do PLAN-ruch-belek | jeden model ruchu w Artist: presety jako klipy na wspólnej osi czasu z kluczami |
| [PLAN-ruch-belek.md](PLAN-ruch-belek.md) | wdrożony (2026-11-16: A0b, A1, A2, B1–B4; A3 i B5 odłożone 2026-12-26, A4 – nie) | wzajemny ruch belek jak dokowanie w BTB CG: część A – zgodność i błąd anteny A0b, część B – ponad BTB (krawędź i dynamiczna wysokość B1, łańcuch, stos; LUKI #7) |
| [PLAN-artist-osobny.md](PLAN-artist-osobny.md) | A0–A7 wdrożone (A1 – crate `vizrs-model` w 26.11.12, używany przez VizRS CG Artist 26.11.12; A5 – 2026-12-27, w `main` Artist) | **VizRS CG Artist** – osobne repo i aplikacja (Tauri 2: Linux, Windows, macOS, wydanie 0.3.0 z 2026-11-07): pliki i okno w Ruście, kanwa i panele w JS (walidacja `vizrs-model` i paczki `.cgpack` w Ruście – A1, A5); w VizRS CG System: `vizrs-shell` tylko Trio/wyjście, `/artist` w serwerze zamrożony do 3.0 |
| [PLAN-wyglad-live-i-tauri.md](PLAN-wyglad-live-i-tauri.md) | W0–W3, T1–T2 wdrożone (2026-11-12/13); T3 później | wygląd VizRS Live w Trio i Artist (wspólny rdzeń stylu), jeden frontend www + okno, okno Trio i okno panelu (dawny VizRS Live) na Tauri 2 |
| [PLAN-przenoszenie.md](PLAN-przenoszenie.md) | P0–P4 wdrożone (2026-11-14), P5 (atomowy import) – nie robimy (2026-12-26) | przenoszenie i edycja elementów grafiki w pakiecie VizRS: jedna tożsamość sceny dla importu `.cgpack` i wysyłki z Artist, plan przed zapisem, eksport stron z Trio, błędy `cgpack.js` (P0–P5) |
| [PLAN-ampere-optymalizacja.md](PLAN-ampere-optymalizacja.md) | A2 (`neoverse-n1` w `Dockerfile`) wdrożony (2.0.20); A1 – do zrobienia; A3, A4 – nie robimy (2026-12-25) | optymalizacja VizRS CG System i renderera natywnego `vizrs-render` na Oracle Ampere A1 (ARM64, Neoverse-N1) |
| [PLAN-playout-ampere-optymalizacja.md](PLAN-playout-ampere-optymalizacja.md) | częściowo: klatkaż, preset, plansza `STANDBY` w CG Playout; przydział rdzeni – nie | optymalizacja VizRS CG Playout, wrappera `vizrs-ffmpeg`, filtru `overlay` i koderów pod Ampere A1 |
| [PLAN-live-ampere-optymalizacja.md](PLAN-live-ampere-optymalizacja.md) | częściowo: GC .NET w `docker-compose.ampere.yml`, panel zamiast Blazora (R10); VizRS Live jest dziś częścią CG Playout | optymalizacja VizRS Live (ErsatzTV legacy + Next), środowiska .NET CLR, profili FFmpeg i skanera mediów na Ampere A1 |

## Plany dalekosiężne

Pomysły na rozwój pakietu VizRS bez decyzji i terminu – kierunek, nie zobowiązanie.

| Dokument | Stan | Zakres |
|---|---|---|
| [PLAN-vizrs-live.md](PLAN-vizrs-live.md) | historyczny: VizRS Live wchłonięty przez VizRS CG Playout (`panel/`, od 26.11.11, 2026-11-16), repo `VizRS-Live-Playout` zarchiwizowane; dalszy rozwój panelu – `PLAN-mcr.md` w CG Playout | **VizRS Live** – nakładka na ErsatzTV legacy z funkcjami jego UI (kanały, media, harmonogramy, EPG), spięta z grafiką VizRS i VizRS CG Playout |

Założenia Z1–Z10 z planu rozbudowy obowiązują przy każdej nowej funkcji.
