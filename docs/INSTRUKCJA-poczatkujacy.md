<!-- translation-source: docs/GUIDE-beginner.md 8300344b72ee -->
[English](GUIDE-beginner.md) · **Polski**

# VizRS – instrukcja dla początkujących

> Krótka ścieżka od uruchomienia do pierwszej grafiki na antenie. Pełny opis: [DOKUMENTACJA.md](DOKUMENTACJA.md).

## Najważniejsze pojęcia (w 1 minutę)

| Pojęcie | Co to jest |
|---|---|
| **Scena** (szablon) | wygląd i animacja grafiki, projektowana w programie **VizRS CG Artist** (lub w zamrożonym `/artist`) – np. „Belka” |
| **Strona** | scena + konkretne dane + numer, np. *1001 Belka – budżet*; operator pracuje na stronach w **Trio** |
| **Pole kontrolne** ⛓ | właściwość sceny, którą operator zmienia na stronie (tekst, kolor, obraz…) |
| **Warstwa** | `back`, `main`, `front` lub własna; grafiki na tej samej warstwie się zastępują, na różnych grają razem. Zmienisz ją w Trio na liście **warstwa** nad polami strony – także na antenie; zmiana obejmuje wszystkie strony szablonu |
| **Stop point** | miejsce, w którym animacja się zatrzymuje: TAKE gra do 1. stopu, CONTINUE do kolejnego, OUT do końca |
| **Wyjście** | strona `/output`, którą OBS pokazuje jako przezroczystą grafikę |

## 1. Uruchomienie

| System | Polecenie |
|---|---|
| Debian / Ubuntu | `sudo apt install ./vizrs_<wersja>_amd64.deb` (plik z wydania na GitHub), potem w menu aplikacji **VizRS Trio** / **VizRS Trio – serwer zdalny** (Artist: zainstaluj pakiet [VizRS CG Artist](https://github.com/sdorpl/VizRS-CG-Artist/releases)) |
| Fedora / openSUSE | `sudo dnf install ./vizrs-<wersja>-1.x86_64.rpm` (plik z wydania na GitHub, od 26.11.17), potem w menu aplikacji **VizRS Trio** |
| inny Linux | `VizRS-Trio-…-x86_64.AppImage` z wydania na GitHub – nadaj prawo uruchamiania i kliknij (Artist: pobierz AppImage z wydań [VizRS CG Artist](https://github.com/sdorpl/VizRS-CG-Artist/releases)) |
| Linux, kopia repozytorium | `./start-linux.sh trio` (okno Trio) albo `./start-linux.sh artist` (zamrożony Artist w przeglądarce); `./start-linux.sh` = sam serwer |
| Windows | raz `build-windows.bat` (wymaga Rust z https://rustup.rs), potem `start-windows.bat` (okno Trio) albo `start-windows.bat artist` (zamrożony Artist w przeglądarce) |
| macOS | `VizRS-Trio-…-macos-arm64.dmg` (Apple Silicon, od 26.11.15) albo `…-macos-x86_64.dmg` (Intel, od 26.12.1) z wydania na GitHub – otwórz obraz i przeciągnij **VizRS Trio** do Programów; paczka nie ma podpisu Apple, więc za pierwszym razem: Ustawienia systemowe → Prywatność i ochrona → **Otwórz mimo to** |
| macOS, kopia repozytorium | `./build-macos-linux.sh`, potem `./bin/native/vizrs --data ./vizrs-data trio` |

**Okna aplikacji:** Trio otwiera się we własnym oknie (Edge/Chrome/Chromium bez pasków przeglądarki). Komenda `vizrs artist` otwiera zamrożony edytor `/artist` w oknie Chromium jako zapas. Drugie okno dołącza do już działającego serwera. Zamknięcie okna nie zdejmuje grafiki z anteny – serwer pracuje, dopóki OBS albo inne okno jest podłączone.
**Okno natywne (zalecane dla Trio):** `vizrs-shell` – Trio w prawdziwym oknie systemowym z menu i oknem wyjścia (Linux: `bin/linux-x86_64/vizrs-shell`; domyślnie Trio, wyjście: `vizrs-shell output`). Zamknięcie okna nie zdejmuje grafiki z anteny. Przy niezapisanych zmianach okno zapyta o zapis, a po awarii zaproponuje przywrócenie kopii roboczej. Wyjście na wybrany monitor: menu **Wyjście**. Do projektowania scen zainstaluj osobny program **[VizRS CG Artist](https://github.com/sdorpl/VizRS-CG-Artist/releases)** (Tauri 2: Linux .deb/.rpm/AppImage, Windows .msi/instalator, macOS .dmg).
Ikony w menu: Linux `deploy/install-desktop-linux.sh`, Windows `deploy\install-windows-shortcuts.ps1` (bez czarnego okna konsoli) – same wybiorą okno natywne, jeśli jest. Wyjście na drugi monitor zamiast OBS: `vizrs output --fullscreen --position 1920,0`.

**Inny serwer z ekranu logowania:** na ekranie logowania Trio w polu nad tokenem wpisz adres serwera (np. `cg.example.pl`) i token, potem **Połącz** – w aplikacji otworzy się okno „Połącz z serwerem” z tymi danymi, zatwierdź je przyciskiem **Połącz**.

**Logowanie kontem panelu:** w stosie z panelem VizRS CG Playout ekran logowania Trio może pokazać login i hasło – to Twoje konto z panelu (włącza to administrator panelu: Użytkownicy → „Logowanie w pakiecie VizRS”). Jeśli jesteś zalogowany w panelu pod tym samym adresem, Trio otworzy się od razu. Token serwera działa zawsze.

Sterowanie serwerem na VPS z własnego komputera: w oknie natywnym **Plik → Połącz z serwerem…** (Ctrl+Shift+K) – wpisz adres serwera i token, kliknij **Połącz** (zaznacz „zapamiętaj token”, by następnym razem wybrać serwer z listy; **Serwer lokalny** wraca do pracy na swoim komputerze). Z wiersza poleceń: `vizrs trio --connect https://twoj-serwer.pl --token TOKEN`.

Możesz też otworzyć strony w zwykłej przeglądarce:

- `http://localhost:8088/trio` – playout (operator),
- `http://localhost:8088/artist` – zamrożony zapas projektowania szablonów w przeglądarce (główny edytor: VizRS CG Artist),
- `http://localhost:8088/output?checker=1` – podgląd wyjścia.

Za pierwszym razem startuje przykładowy zestaw **INFO24** (belki, ticker, zegar, NA ŻYWO…).

**Język interfejsu:** w przeglądarce język przełączysz w menu Trio (**☰**) na liście języków, a w oknie natywnym Trio – w menu **Widok → Język** (pozycja „Auto” dopasowuje język do przeglądarki lub systemu).

## 2. Pierwsza grafika na antenie (5 minut, Trio)

1. Otwórz **Trio**. Na liście **Strony** kliknij *1001* (albo wpisz `1001` i Enter).
2. W środkowej kolumnie zmień tekst w polu „Treść belki”. Podgląd pod polami pokazuje wynik od razu.
3. Naciśnij **F1** (TAKE). Grafika wchodzi na antenę – widać ją w monitorze **PGM** po prawej i na liście **Na antenie**.
4. Popraw tekst i naciśnij **F4** (UPDATE) – dane zmieniają się bez ponownej animacji.
5. Naciśnij **F3** (OUT) – grafika schodzi.
6. **Ctrl+S** zapisuje zmiany na stronie (TAKE wysyła to, co jest w polach, także bez zapisu).

## 3. Własna strona z szablonu

1. W Trio, panel **Szablony**: kliknij **＋** przy wybranym szablonie.
2. Powstaje nowa strona z kolejnym numerem i wartościami domyślnymi. Zmień numer i nazwę w nagłówku edytora.
3. Wypełnij pola i zapisz (**Ctrl+S**).
4. Przycisk **⧉ Duplikuj** pod listą stron tworzy kopię bieżącej strony – wygodne przy serii podpisów.

## 4. Pierwsza belka w Artist (10 minut)

> **Projektowanie scen:** do tworzenia i edycji szablonów zalecany jest osobny program **[VizRS CG Artist](https://github.com/sdorpl/VizRS-CG-Artist/releases)** (`vizrs-cg-artist`, Tauri 2 dla systemów Linux, Windows i macOS), który działa bez serwera i wysyła gotowe sceny na serwer vizrs. W serwerze VizRS CG System edytor `/artist` w przeglądarce pozostaje jako zamrożony zapas (np. na zdalnym VPS bez instalacji aplikacji).

Panele Artist można poszerzać i zwężać, przeciągając cienkie rozdzielacze między nimi (dwuklik przywraca rozmiar); podpowiedzi skrótów dla panelu pod kursorem są w pasku stanu na dole okna.

1. Otwórz **Artist** → **＋ Nowa**, podaj nazwę sceny.
2. Kliknij puste tło kanwy – po prawej pojawią się **ustawienia sceny**. Ustaw **warstwę** (np. `main`) i **długość** (np. 1,5 s).
3. **＋ Dodaj… → Prostokąt**. W **Właściwościach** ustaw X, Y, szerokość, wysokość i kolor tła belki (panel pokazuje najpierw podstawowe ustawienia – rzadsze odsłoni „＋ … rzadziej używanych” albo przycisk **Wszystko**; szukaj wpisując `/`; prawy klik na nazwie przywraca wartość domyślną) (możesz też przeciągać element na kanwie; strzałki przesuwają o 1 px, z Shift o 10 px; kółko myszy powiększa kanwę, środkowy przycisk przesuwa widok, Shift+1 dopasowuje całą scenę).
4. **＋ Dodaj… → Tekst**. Ustaw położenie, font, rozmiar, kolor. Nowy tekst ma dopasowanie `squeeze`: długi tekst zostanie ściśnięty, najwyżej do `min. ściśnięcie` (60%). Dla belki dwuwierszowej ustaw `maks. linii` = 2 i wybierz `squeeze-each` (operator łamie wiersze Enterem, każdy wiersz ściska się osobno, wysokość liter ta sama) albo `squeeze-lines` (wiersze dzielą się same; „łamanie wierszy” = `fill` wypełnia najpierw pierwszy wiersz, jak belki TVP), dla wąskiej plakietki o stałej szerokości – `squeeze-shrink` (po ściśnięciu zmniejsza font).
5. Przy właściwości **tekst** kliknij **⛓** – powstaje pole kontrolne. W ustawieniach sceny (puste tło) nadaj mu etykietę, np. „Treść belki”.
6. **Zapisz** (Ctrl+S), potem **＋ Utwórz stronę w Trio** w ustawieniach sceny.

### Własna czcionka i grafiki – paczka belek
1. Zaznacz tekst, kliknij **⤒** przy polu **font** i wybierz plik czcionki (`.ttf`, `.otf`, `.woff`, `.woff2`) – tekst od razu jej używa, a czcionka pojedzie z paczką belki.
2. Grafikę albo czcionkę, której scena nie wskazuje wprost, dołącz w ustawieniach sceny (puste tło): **Zasoby paczki** → **＋ Wgraj i dołącz**. Wgrana czcionka jest na liście fontów pod nazwą pliku (np. `MojFont.ttf`). Tę samą czcionkę wystarczy wgrać raz – ponowne wgranie (także w paczce) używa już wgranej, a plik o zajętej nazwie i innej treści dostaje nazwę `MojFont_2.ttf`, niczego nie nadpisując.
3. **⇩ Paczka** → zaznacz sceny → **Pobierz .cgpack** (jedną, bieżącą scenę zapisze też **⇩ Eksport**). Same strony (z ich scenami) zapisze w Trio **⇩ Eksport paczki** – zaznacz strony i **Zapisz .cgpack**.
4. Na innym stanowisku albo w innym show: **⇧ Import** w Artist albo **▾ → ⇧ Import paczki** w Trio (menu przy liście show) i wskaż plik. Najpierw zobaczysz **plan**: co jest nowe, co już jest. Scena, która jest już w show w innej wersji (albo inna scena o tej samej nazwie), czeka na Twoją decyzję: **Zaktualizuj** (strony zostają – tak podmienisz poprawioną belkę), **Kopia** (nowa scena „nazwa (2)”) albo **Pomiń**. Zajęty numer strony dostaje nowy numer; **przesuń numery o** np. 1000 przenosi całą oprawę do osobnego bloku. **⇧ Importuj** zapisuje sceny, strony, grafiki i czcionki razem.
5. Belki i strony przenoś zawsze paczką `.cgpack`; **▾ → ⇩ Kopia show** w Trio to tylko kopia zapasowa całego show, bez grafik i czcionek. Nie usuwaj starej sceny, żeby wgrać nową – usunięcie zabiera jej strony; użyj **Zaktualizuj** w planie importu.
4. Komputer z OBS nie musi mieć czcionki – wyjście pobiera ją z serwera VizRS.

### Tło dopasowane do tekstu (autofollow)

Zaznacz prostokąt i w grupie **Autofollow** wpisz w polu „śledź węzeł(y)” nazwę węzła tekstu. Prostokąt dopasuje szerokość (oś `w`) albo wysokość (`h`) do treści, z marginesem `margines`.
Element przy prawej krawędzi ekranu ustaw z **punktem X = right** – będzie rósł w lewo.

## 5. Animacja wejścia i wyjścia

1. Ustaw głowicę osi czasu na **0** (Home). Zaznacz prostokąt, ustaw **maska P%** = 100 i kliknij **◆** przy tej właściwości.
2. Przesuń głowicę na **0,4 s**, ustaw **maska P%** = 0 – klucz powstaje sam (właściwość ma już animację). Belka „wyjeżdża” z lewej.
3. W **0,6 s** kliknij **＋ Stop** – tu grafika stanie po TAKE.
4. Za stop pointem (np. 1,0–1,4 s) zrób odwrotną animację – to będzie wyjście (OUT).
5. Sprawdź: **▶ Take**, **⏏ Out** na osi czasu. Klik w klucz pozwala zmienić krzywą (`out` – hamowanie, `back` – lekkie przestrzelenie).

Gotowy zestaw kluczy możesz zapisać jako **preset animacji** (Właściwości, zakładka **Ruch** → Presety animacji → ＋ zapisz) i stosować na innych węzłach.

### Szybciej: ruch bez kluczy
1. Zaznacz węzeł i w panelu Właściwości otwórz zakładkę **Ruch**.
2. **wejście** – wybierz efekt (np. *przesłona pozioma*, *wjazd*, *wyskok*), kierunek, czas i opóźnienie. **wyjście** – tak samo.
3. Przy tekście: **tekst IN** (np. *znaki: w górę*, *maszyna do pisania*, *licznik liczby*) i **tekst OUT**.
4. **pętla** – np. *pulsowanie* plakietki „NA ŻYWO” albo *połysk* paska; gra, gdy grafika stoi na wizji.
5. Kliknij **⟲ Dopasuj stop i długość** – stop point stanie po wejściu, a scena wydłuży się o wyjście. Sprawdź **▶ Take** i **⏏ Out**.

### Sekwencja wielu elementów
1. Na osi czasu kliknij **≣ Sekwencja** – zamiast kluczy zobaczysz paski wejścia (niebieskie) i wyjścia (pomarańczowe) każdego elementu.
2. Zaznacz grupę belki i kliknij **⇶ Kaskada** – elementy wejdą jeden po drugim co „krok” (np. 0,1 s), a zejdą w odwrotnej kolejności. **↳ Po kolei** – każdy wchodzi, gdy skończy się poprzedni.
3. Przeciągnij pasek, aby przesunąć start; przeciągnij jego prawą krawędź, aby wydłużyć ruch.
4. Chcesz dopracować ruch ręcznie? Zaznacz element i kliknij **◆ Na klucze** – preset zamieni się na zwykłe klucze. W drugą stronę działa **◇ Z kluczy**: klucze wejścia/wyjścia zamienią się na preset (gdy nie pasują dokładnie, Artist zapyta o przybliżenie).

## 6. Wyświetlenie w OBS

1. OBS → Źródła → **+** → **Przeglądarka**.
2. URL wyjścia, szerokość 1920, wysokość 1080. Adres najprościej skopiować z Trio: przycisk **OBS ⧉** nad monitorem PGM (w oknie natywnym także menu **Wyjście → Adres dla OBS…**) – okno sam wybiera port, więc nie zawsze jest to `http://localhost:8088/output`.
3. Zaznacz **„Odśwież przeglądarkę, gdy scena staje się aktywna”** – po odświeżeniu VizRS odtwarza bieżący stan anteny.
4. Opcjonalnie: Trio jako dock w OBS (*Docki → Niestandardowe docki przeglądarki* → `http://localhost:8088/trio`).

Mikser z kluczowaniem (ATEM, Tricaster): dwa źródła – `/output?mode=fill` i `/output?mode=key`.

Kanał wypalany na serwerze bez karty graficznej (playout kanału): adres `/output?fps=25&fx=step` – animacje w klatkażu kanału, miganie i pętle uwagi schodkami. Na takim kanale ticker lepiej w trybie `roll` albo `wipe` niż `crawl`, a na grafikach wiszących godzinami (logo, „Na żywo”) unikaj migania i pętli – liczy się, jak często obraz się zmienia, a nie jak duża jest grafika.

## 7. Ticker

1. Wczytaj stronę z tickerem (w INFO24: *3001*).
2. Pole wiadomości to lista: kategoria + treść. **Enter** dodaje wiadomość, **Ctrl+↑↓** przesuwa, ✕ usuwa. Wklejenie kilku wierszy tworzy kilka wiadomości.
3. Najechanie myszą na wiadomość pokazuje ją w podglądzie.
4. Na antenie **UPDATE** (F4) dokłada zmiany bez restartu przewijania.
5. Kolor kategorii: kliknij kwadrat przed nazwą kategorii i wybierz kolor (pole barwy, `#hex` albo próbka) – zmieni się we wszystkich wiadomościach tej kategorii na stronie. **ze sceny** wraca do koloru z szablonu, **Esc** lub **Enter** zamyka okienko. Bez kategorii kwadrat koloruje etykietę szablonu (np. PILNE), a gdy jej nie ma, przenosi do pola kategorii.

Zapis tekstowy wiadomości: `PILNE|Treść`, z kolorem kategorii `SPORT#1f8a4c|Treść`, bez kategorii – sama treść.

## 8. Program na żywo: rundown i makra

- **Rundown** (prawa kolumna): **＋ strona** dodaje zaznaczoną stronę, kolejność zmieniasz przeciąganiem, przy pozycji możesz dopisać notatkę. **F8 (NEXT)** bierze następną pozycję na antenę (▶ = następna, ● = na antenie, ✓ = odegrana).
- **Makra**: jedna komenda w wierszu, np.
  ```
  CLEAR
  TAKE 1001
  +2.5 TAKE 3001
  ```
  **⇥ z anteny** zapisuje bieżący zestaw grafik jako makro (preset segmentu).
- **Czas na kanale** (tylko z VizRS CG Playout i ErsatzTV): rozwiń **⏱ kanał** pod nazwą strony i wybierz np. wejście *przed końcem* 60 s, zejście 5 s – belka „Za chwilę” pojawi się minutę przed końcem audycji. Zapisz stronę.
- **Skrót strony**: kliknij pole „skrót” w nagłówku edytora i naciśnij np. Ctrl+1 – ten skrót robi TAKE strony, a gdy jest na antenie, OUT.

### Sterowanie z telefonu

1. Uruchom serwer w sieci: `vizrs --bind 0.0.0.0 --token <hasło>`.
2. Na telefonie w tej samej sieci otwórz `http://<adres-komputera>:8088/trio?token=<hasło>` – to samo Trio, na telefonie samo przechodzi w układ dotykowy.
3. Dotknij stronę na liście, a potem **TAKE** na dole ekranu. Tekst zmienisz w zakładce **Edycja**.

Dotknięcie strony tylko ją wybiera, na antenę idzie dopiero **TAKE**. Czas na kanale (**⏱ kanał**) ustawisz w **Edycji** pod polami strony, tak jak w Trio. Przytrzymanie strony otwiera menu z ARM, a zakładki zmienisz także przesunięciem palcem. Show, kanał, ⚙ Stan i CLEAR ALL są w szufladzie pod **☰**. Żeby mieć ikonę na ekranie: na iPhonie Safari → **Udostępnij** → **Do ekranu początkowego**; na Androidzie **☰** → **Zainstaluj aplikację** (wymaga HTTPS). Opis: [DOKUMENTACJA §9.9](DOKUMENTACJA.md#99-trio-na-telefonie-i-w-wąskim-oknie).

## 9. Ściąga skrótów

**Trio**

| Skrót | Działanie |
|---|---|
| F1 / Ctrl+Enter | TAKE |
| F2 | CONTINUE |
| F3 | OUT |
| F4 | UPDATE |
| F6 | ARM (Preview) |
| F8 | NEXT (rundown) |
| cyfry + Enter | wczytaj stronę |
| ↑ / ↓ | poprzednia / następna strona |
| Ctrl+S | zapisz stronę |
| Ctrl+Spacja | Word Replace (skrót → słowo) |
| Shift+Esc | CLEAR ALL |
| prawy przycisk na stronie / warstwie (okno natywne) | menu: TAKE, ARM, CONTINUE, UPDATE, OUT, Duplikuj, Usuń |
| Enter / Esc w oknie pytania | wyróżniony przycisk / Anuluj (pod otwartym pytaniem skróty Trio nie działają) |

**Artist**

| Skrót | Działanie |
|---|---|
| Ctrl+S | zapisz |
| Ctrl+Z / Ctrl+Y | cofnij / ponów |
| Ctrl+D | duplikuj węzeł |
| Delete | usuń węzeł / klucz |
| Spacja | odtwórz / pauza |
| Home / End | początek / koniec |
| M | marker |
| strzałki (+Shift) | przesuń o 1 (10) px |

**Podgląd w Trio:** kółko = zoom, przeciąganie = przesunięcie, dwuklik w element = powiększ, dwuklik w tło = kadr na element, ⤢ = cały ekran.

## 10. Najczęstsze problemy

| Problem | Co zrobić |
|---|---|
| OBS nic nie pokazuje | Trio → **⚙ Stan**: czy „Wyjścia” ≥ 1? W OBS kliknij *Odśwież pamięć podręczną bieżącej strony* w źródle Przeglądarka. Sprawdź URL i token. |
| Zmiana szablonu nie widać na antenie | to celowe: warstwa ma znacznik **⏳ nowa wersja** – kliknij **Wdróż teraz** albo zrób ponowny TAKE. |
| Czerwone „⚠ zapis show nieudany” | brak miejsca lub praw zapisu do `vizrs-data/`; antena działa, edycje nie są zapisywane. |
| „⚠ błędy scen: N” | ⚙ Stan → lista błędów; wadliwy element jest ukryty, reszta gra. Popraw scenę w Artist. „tekst nie mieści się” = tekst na antenie wystaje poza belkę – skróć go i daj UPDATE. |
| Tekst za długi / ściśnięty | pod polem widać `ściśnięcie: 72%` albo `w1: 72%` – pomarańczowe = ściśnięte, czerwone = bardzo ściśnięte; **⚠ nie mieści się** = tekst wystaje poza belkę: skróć go albo podziel na wiersze (Enter). |
| Inny font na antenie niż w Artist | używaj fontów wbudowanych (Oswald, Barlow Condensed, Inter, Roboto, Roboto Condensed, Montserrat) albo wgraj plik fontu do assets (Zasoby paczki → ＋ Wgraj i dołącz) i wybierz go w polu font; OBS pobiera go z serwera. |
| „🔒 edytuje …” przy stronie | stronę edytuje inny operator; zapis wymaga potwierdzenia, blokada wygasa po 45 s. |
| Każda audycja ma mieć własną grafikę | Trio → lista show w pasku górnym: wybierz audycję; **▾** → nowy show albo kopia bieżącego. |
| Trzeba wrócić do wcześniejszej wersji show | ⚙ Stan → **Kopie zapasowe show** → Przywróć. |
| Zdjąć wszystko natychmiast | **Shift+Esc** (CLEAR ALL). |

Więcej: [RUNBOOK.md](RUNBOOK.md) (awarie i lista kontrolna przed emisją).
