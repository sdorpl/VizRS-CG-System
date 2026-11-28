# Dokumentacja VizRS

## Użytkownicy

| Dokument | Dla kogo | Zawartość |
|---|---|---|
| [../SZYBKI_START.txt](../SZYBKI_START.txt) | każdy | uruchomienie i adresy na jednej stronie |
| [INSTRUKCJA-poczatkujacy.md](INSTRUKCJA-poczatkujacy.md) | nowy operator / grafik | uruchomienie, pierwsza grafika na antenie, pierwsza belka w Artist, OBS, ściąga skrótów, typowe problemy |
| [DOKUMENTACJA.md](DOKUMENTACJA.md) | wszyscy | pełny opis: architektura, model show, węzły i właściwości, animacja, pola i reguły, tekst, ticker, Artist, Trio, wyjście, opcje, dane, testy |
| [../examples/README.md](../examples/README.md) | grafik, operator | paczki INFO24 i R7 NEWS (`.cgpack`), strony demo |
| [../CHANGELOG.md](../CHANGELOG.md) | wszyscy | historia zmian |

## Integracja i wdrożenie

| Dokument | Dla kogo | Zawartość |
|---|---|---|
| [API.md](API.md) | integratorzy | HTTP, TCP, OSC, webhook, SSE, parametry wyjścia |
| [COMPANION.md](COMPANION.md) | realizator | Bitfocus Companion / Stream Deck |
| [RUNBOOK.md](RUNBOOK.md) | dyżur techniczny | awarie, odtwarzanie danych, VPS i Docker, Render.com, usługa systemowa, lista kontrolna przed emisją |
| [../deploy/vizrs-windows.md](../deploy/vizrs-windows.md) | administrator | VizRS jako usługa Windows (NSSM) |

## Zespół i rozwój

| Dokument | Zawartość |
|---|---|
| [STATUS.md](STATUS.md) | bieżący etap prac, następne zadanie, blokery |
| [LUKI.md](LUKI.md) | znane braki, uszeregowane G1 → G2 → G3 |
| [plany/](plany/README.md) | plany i analizy (rozbudowa 2.0, tickery, okna i serwer, playout kanału, lekkie wyjście) |
| [../CLAUDE.md](../CLAUDE.md) | zasady pracy z kodem, testy, commity (programiści i agenci; `AGENTS.md` – wyciąg dla Gemini) |
| [STRUKTURA.md](STRUKTURA.md) | mapa plików repozytorium i model show w skrócie |
| [AGENCI.md](AGENCI.md), [../GEMINI.md](../GEMINI.md) | podział pracy Claude (kod, decyzje) i Gemini / Antigravity CLI (dokumentacja, bramka, streszczenia) |
