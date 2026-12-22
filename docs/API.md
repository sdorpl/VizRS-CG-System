# VizRS – API (HTTP, TCP, OSC, webhook)

W tabelach ścieżki HTTP podano bez przedrostka `/api` (`/take/1001` = `/api/take/1001`). Bez przedrostka działają tylko `/health`, `/events` i `/output`. Metody `GET` działają tam, gdzie wpisano „GET” (Companion / Stream Deck).
Przy `--token`: nagłówek `Authorization: Bearer <token>`, `X-Token: <token>` albo `?token=<token>`. Żądania z obcych witryn są odrzucane (403).
Token wyjścia (`--output-token`) daje tylko odczyt: `GET /output`, skrypty/style, `/fonts/*`, `/assets/*`, `/events`, `/health`, `GET /api/assets`, `POST /api/report`; wszystko inne → 403.
Po 5 nieudanych próbach tokenu z jednego adresu odpowiedzi 401 są opóźniane (do 3 s).
Konta panelu VizRS CG Playout (opcja `--panel-login`, DOKUMENTACJA §12): ciasteczko `vizrs_session` z `POST /login` działa jak token operatora. Bez tokenu (ekran logowania): `GET /login/info` → `{"panel":bool}` (czy panel pozwala logować się swoimi kontami), `POST /login` `{"user","password"}` → 200 i `Set-Cookie: vizrs_session=…` albo 401 `{"error":…}` (zły login lub hasło, panel nie pozwala, panel nie odpowiada), `POST /logout` – koniec sesji konta. Serwer korzysta przy tym z API panelu `/api/sso…` (opis u dostawcy: VizRS CG Playout `docs/API.md` §2).
Kody: `400` zły argument/walidacja · `401` brak tokenu · `403` obca witryna albo token wyjścia poza odczytem · `409` konflikt rewizji (`rev`) lub blokady · `413` treść żądania ponad 64 MB · `500` błąd zapisu na dysk · `503` za dużo połączeń (łącznie albo z jednego adresu).

## Show, strony, sceny, playlisty, rundowny, makra
| Metoda i ścieżka | Opis |
|---|---|
| `GET /show`, `PUT /show[?force=1]` | cały show; `PUT` to import (plik z innym `rev` → 409, `force=1` nadpisuje) |
| `POST /<rodzaj>`, `PUT /<rodzaj>/<id>`, `DELETE /<rodzaj>/<id>` | rodzaje: `scenes`, `pages`, `playlists`, `rundowns`, `macros`; `rev` w ciele = wykrywanie konfliktu (409) |
| `GET /state` | stan anteny (warstwy, `pending`, `hasDock`/`dockOff`), preview, rundowny (kursor, odegrane), `errors`, `saveError`, `locks`, `rev` |
| `GET /variables` | płaski słownik zmiennych dla Companion (`layer_main`, `layer_main_name`, `layers_on_air`, `rundown_<id>_next`…) |
| `GET /health`, `GET /api/health` | zdrowie systemu: status, wersja, uptime, wyjścia, błędy scen, ostatnie zdarzenie, kopie, `instance` (identyfikator procesu serwera z blokady katalogu danych), `tokenRequired` / `outputToken` – czy serwer wymaga tokenu i czy ma token wyjścia (same flagi, bez wartości). `?attach=1` – pyta okno, które zaraz się podłączy: serwer `--idle-exit` / `--linger` zaczyna odliczanie od nowa (zwykłe `/health` z monitoringu go nie podtrzymuje) |

## Playout
| Ścieżka | Opis |
|---|---|
| `GET\|POST /take/<strony>[?pole=wartość…]` | TAKE; lista po przecinku `1001,3001`; wartości z query lub `{"values":{…}}` |
| `GET\|POST /arm/<strony>` | uzbrojenie na wyjściu Preview (`/output?bus=preview`) |
| `GET\|POST /preview/clear` | czyści Preview |
| `GET\|POST /continue/<warstwy\|strony>` | CONTINUE (lista po przecinku) |
| `GET\|POST /out/<warstwy\|strony>` | OUT (lista po przecinku) |
| `GET\|POST /clear` | zdejmuje wszystko |
| `GET\|POST\|PATCH /update/<strona>[?save=0]` | podmiana danych na antenie bez ponownej animacji |
| `GET\|POST /deploy/<warstwa>` | wdraża nową wersję szablonu do warstwy na antenie (bez animacji) |
| `POST /layer/<strona>[?force=1]` | zmienia warstwę szablonu strony (`{"layer":"front"}`), zapisuje ją i przenosi grafikę z anteny i Preview bez animacji; zajęta warstwa anteny → 409, `force=1` zastępuje tamtą grafikę |
| `GET\|POST /dock/<warstwa>/off\|on` | wyłącza/włącza powiązanie (dock) sceny – nadpisanie operatora |
| `GET\|POST /carousel/start/<playlista>`, `/carousel/stop[?out=0]` | karuzela playlisty |
| `GET\|POST /rundown/<id>/next`, `/take/<pozycja>`, `/cursor/<pozycja>`, `/reset` | rundown: NEXT, wzięcie pozycji, ustawienie kursora, zerowanie |
| `GET\|POST /macro/<nazwa\|id>`, `/macro/stop` | makro (kroki z opóźnieniami); nowe makro przerywa poprzednie |
| `GET /ticker/<strona[:pole]>` | wiadomości tickera strony: `{"field":"items","items":[{"cat","color","text"}]}` |
| `GET\|POST /ticker/<strona>/add?item=KAT\|treść`, `/set/<n>?item=…`, `/del/<n>`, `/clear` | zmiana listy (n od 1; `item` także w treści `{"item":"…"}`); zapisuje stronę i – gdy jest na antenie – aktualizuje bez restartu przewijania; odpowiedź jak UPDATE + `items` |

`take`, `continue`, `out`, `clear`, `state`, `deploy`, `dock`, `rundown`, `macro`, `carousel` z `?channel=<kanał>` działają na antenie kanału (jak TCP `@<kanał>`); `state` podaje listę anten w `channels`. `POST /channels/<kanał>` dodaje kanał (`{"name":"…"}` nadaje mu nazwę dla operatora, `state.channelNames`), `DELETE /channels/<kanał>` zdejmuje jego grafikę i usuwa go.

## Zasoby i narzędzia
| Ścieżka | Opis |
|---|---|
| `GET /assets`, `POST /assets?name=plik.png`, `DELETE /assets/<nazwa>` | obrazy/wideo/fonty (dozwolone: png jpg jpeg gif webp svg mp4 webm ttf otf woff woff2; plik do 64 MB, łącznie do 2 GB). `POST` o zajętej nazwie zastępuje plik. `GET /assets?hash=1` (od 26.12.10) dodaje do każdej pozycji `size` (bajty) i `sha256` (szesnastkowo) – porównanie treści bez pobierania; starszy serwer pomija parametr i pól nie ma |
| `GET /fonts` | rodziny fontów dostępnych offline (wbudowane) |
| `GET\|PUT /animpresets` | biblioteka presetów animacji (Artist) |
| `GET\|PUT /wordreplace` | lista zamian słów stanowiska (`{"@p":["Prezydent"]}`) |
| `GET /shows` | biblioteka show: `{active, shows:[{id,name,scenes,pages}]}` |
| `POST /shows/switch/<id>` | przełącza aktywny show (zdejmuje wszystko z anteny) |
| `POST /shows` `{name, copy}` | nowy show (pusty albo kopia bieżącego), od razu aktywny |
| `DELETE /shows/<id>` | usuwa nieaktywny show z biblioteki |
| `GET /backups`, `POST /backups/restore/<nazwa>` | kopie zapasowe show |
| `GET /locks`, `POST\|PUT /lock/<rodzaj>/<id>?who=…`, `POST\|DELETE /unlock/<rodzaj>/<id>?who=…[&force=1]` | blokady edycji (45 s bez odświeżenia) |
| `POST /report`, `GET\|DELETE /errors` | błędy scen zgłaszane przez wyjście (także „tekst nie mieści się (ściśnięcie poniżej N%)” – przepełnienie tekstu na antenie) |
| `GET /audit[?n=100]` | ostatnie komendy z logu audytowego |

## TCP (port 6100; przy `--token` pierwsza linia `AUTH <token>`)
`TAKE <strona[,strona…]> [k=v|k2=v2]` · `ARM <strona>` · `CONTINUE <warstwa|strona>` · `OUT <warstwa|strona>` · `CLEAR` · `UPDATE <strona> k=v|…` · `LIVE <strona> k=v|…` (bez zapisu)
· `TICKER <strona[:pole]> LIST|ADD <KAT|treść>|SET <n> <KAT|treść>|DEL <n>|CLEAR`
· `NEXT <rundown>` · `RUNDOWN TAKE <rundown> [pozycja]` · `RUNDOWN RESET <rundown>` · `MACRO <nazwa>` · `MACRO STOP` · `CAROUSEL START <playlista>` · `CAROUSEL STOP` · `STATE` · `PING`.
Odpowiedź: `OK {json}` albo `ERR komunikat`.
Kanały playoutu: `@<kanał> <komenda>` (`@2 TAKE 4001 a=b`) działa na osobnej antenie kanału, widocznej na `/output?bus=ch-<kanał>`; główna antena i komendy bez `@` zostają bez zmian. Na kanale działają też `ARM` (Preview jest wspólny), `CONTINUE`, `OUT`, `CLEAR`, `STATE`, `NEXT`, `RUNDOWN`, `MACRO`, `CAROUSEL` oraz wspólne dla stron `UPDATE`, `LIVE`, `TICKER`. Każda antena ma własny kursor rundownu, karuzelę, makro i powiązania (dock). Antena powstaje przy pierwszym `TAKE` albo `POST /channels/<kanał>` (do 64, nazwa: litery, cyfry, `.`, `-`, `_`, do 32 znaków); lista kanałów przeżywa restart (`channels.json`), ich grafika nie, a przełączenie show ją czyści.

## OSC (UDP; `--osc 8000`)
`/vizrs/take 1001` · `/vizrs/arm 1001` · `/vizrs/out main` · `/vizrs/continue main` · `/vizrs/clear` · `/vizrs/next <rundown>` · `/vizrs/macro <nazwa>` · `/vizrs/update 1001 pole wartość [pole wartość…]` · `/vizrs/ticker 3001 ADD SPORT|Gol` (argumenty jak w TCP `TICKER`).
Przy `--token` adres musi mieć postać `/vizrs/<token>/take …`.

## Webhook (`--webhook http://host:port/ścieżka`)
`POST` JSON: `{"event":"onAir","layer":"main","page":{"number":1001,"name":"…"},"ts":…}`, `{"event":"offAir","layer":"main"|"*"}`, `{"event":"error","layer":"<scena>","message":"…"}`. Tylko `http://` (bez TLS).

## Strumień zdarzeń (SSE) `GET /events`
Zdarzenia: `snapshot` (stan startowy; osobny z `bus:"preview"`), `take`, `continue`, `out`, `clear`, `update`, `rescene`, `relayer`, `dock`, `show`, `state`, `error`, `wordreplace`.
Serwer nie ma WebSocket – zdarzenia idą wyłącznie przez SSE (`GET /events`). Wyjścia wideo (NDI, SRT, RTMP) nie są częścią VizRS CG System: obraz daje strona `/output` (przeglądarka, OBS) albo `vizrs-render stream` (VizRS CG Playout).

## Wyjście `/output`
`?layers=main,front` · `?bg=%2300ff00` · `?w=1280&h=720` · `?checker=1` · `?status=1` · `?bus=preview` · `?bus=ch-2` (antena kanału, TCP `@2`) · `?mode=fill` (kolor na czerni) · `?mode=key` (alfa jako luma). Fill + Key = dwa źródła przeglądarki dla ATEM/Tricastera.
Lekkie wyjście dla bezgłowego Chromium (playout kanału): `?fps=25` (animacje najwyżej N kl./s) · `?fx=step` (efekty uwagi schodkami, efekty ruchowe wyłączone); szczegóły w DOKUMENTACJA §10.
Taśma crawla przesuwana przez playout (DevTools `Runtime.evaluate` na `/output`): `window.vizrsTape.state()` · `.external(id, on)` · `.film(id, s)`; szczegóły w DOKUMENTACJA §10.
