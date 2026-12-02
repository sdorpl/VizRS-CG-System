<!-- translation-source: docs/INSTRUKCJA-poczatkujacy.md 010d32357db0 -->
[Polski](INSTRUKCJA-poczatkujacy.md) · **English**

# VizRS – Beginner's Guide

> A short path from launch to your first graphics on air. Full description: [DOKUMENTACJA.md](DOKUMENTACJA.md) (in Polish).

## Key Concepts (in 1 minute)

| Concept | What it is |
|---|---|
| **Scene** (template) | look and animation of the graphics, designed in **VizRS CG Artist** (or in the frozen `/artist`) – e.g. "Lower Third" |
| **Page** | scene + specific data + number, e.g. *1001 Lower Third – budget*; the operator works with pages in **Trio** |
| **Control field** ⛓ | a scene property that the operator changes on a page (text, color, image…) |
| **Layer** | `back`, `main`, `front`, or custom; graphics on the same layer replace each other, while those on different layers play together. You can change it in Trio from the **layer** list above the page fields – even on air; the change applies to all pages of the template |
| **Stop point** | a point where the animation pauses: TAKE plays to the 1st stop, CONTINUE to the next, OUT to the end |
| **Output** | the `/output` page that OBS displays as transparent graphics |

## 1. Running

| System | Command |
|---|---|
| Debian / Ubuntu | `sudo apt install ./vizrs_<version>_amd64.deb` (file from GitHub release), then in the applications menu **VizRS Trio** / **VizRS Trio – remote server** (Artist: install the [VizRS CG Artist](https://github.com/sdorpl/VizRS-CG-Artist/releases) package) |
| Fedora / openSUSE | `sudo dnf install ./vizrs-<version>-1.x86_64.rpm` (file from GitHub release, since 26.11.17), then in the applications menu **VizRS Trio** |
| other Linux | `VizRS-Trio-…-x86_64.AppImage` from GitHub release – grant execute permission and click (Artist: download AppImage from [VizRS CG Artist](https://github.com/sdorpl/VizRS-CG-Artist/releases) releases) |
| Linux, repository copy | `./start-linux.sh trio` (Trio window) or `./start-linux.sh artist` (frozen Artist in browser); `./start-linux.sh` = server only |
| Windows | once `build-windows.bat` (requires Rust from https://rustup.rs), then `start-windows.bat` (Trio window) or `start-windows.bat artist` (frozen Artist in browser) |
| macOS | `VizRS-Trio-…-macos-arm64.dmg` (Apple Silicon, since 26.11.15) or `…-macos-x86_64.dmg` (Intel, since 26.12.1) from GitHub release – open the image and drag **VizRS Trio** to Applications; the package has no Apple signature, so the first time: System Settings → Privacy & Security → **Open Anyway** |
| macOS, repository copy | `./build-macos-linux.sh`, then `./bin/native/vizrs --data ./vizrs-data trio` |

**App windows:** Trio opens in its own window (frameless Edge/Chrome/Chromium). The `vizrs artist` command opens the frozen `/artist` editor in a Chromium window as a fallback. A second window attaches to an already running server. Closing the window does not take graphics off air – the server keeps running as long as OBS or another window is connected.
**Native window (recommended for Trio):** `vizrs-shell` – Trio in a real system window with a menu and output window (Linux: `bin/linux-x86_64/vizrs-shell`; Trio by default, output: `vizrs-shell output`). Closing the window does not take graphics off air. If there are unsaved changes, the window will ask to save, and after a crash it will offer to restore the working copy. Output to a selected monitor: **Output** menu. For scene design, install the separate **[VizRS CG Artist](https://github.com/sdorpl/VizRS-CG-Artist/releases)** program (Tauri 2: Linux .deb/.rpm/AppImage, Windows .msi/installer, macOS .dmg).
Menu icons: Linux `deploy/install-desktop-linux.sh`, Windows `deploy\install-windows-shortcuts.ps1` (no black console window) – they will automatically pick the native window if present. Output to a second monitor instead of OBS: `vizrs output --fullscreen --position 1920,0`.

**Another server from the login screen:** on the Trio login screen, in the field above the token, enter the server address (e.g. `cg.example.pl`) and token, then **Connect** – the "Connect to server" window will open in the app with this data, confirm it with **Connect**.

**Logging in with a panel account:** in a stack with the VizRS CG Playout panel, the Trio login screen may show login and password – this is your panel account (enabled by the panel administrator: Users → "Log in across VizRS suite"). If you are logged into the panel at the same address, Trio will open right away. The server token always works.

Controlling a VPS server from your computer: in the native window **File → Connect to server…** (Ctrl+Shift+K) – enter the server address and token, click **Connect** (check "remember token" to select the server from the list next time; **Local server** returns to working on your own computer). From the command line: `vizrs trio --connect https://your-server.pl --token TOKEN`.

You can also open the pages in a regular browser:

- `http://localhost:8088/trio` – playout (operator),
- `http://localhost:8088/artist` – frozen template design fallback in browser (main editor: VizRS CG Artist),
- `http://localhost:8088/output?checker=1` – output preview.

On first launch, the sample **INFO24** set starts (lower thirds, ticker, clock, LIVE…).

**Interface language:** in the browser, you can switch the language in the Trio menu (**☰**) in the language list, and in the native Trio window – in the **View → Language** menu ("Auto" matches the browser or system language).

## 2. First Graphics on Air (5 minutes, Trio)

1. Open **Trio**. In the **Pages** list, click *1001* (or type `1001` and press Enter).
2. In the middle column, change the text in the "Treść belki" field. The preview below the fields shows the result immediately.
3. Press **F1** (TAKE). The graphics go on air – you can see them in the **PGM** monitor on the right and in the **On air** list.
4. Edit the text and press **F4** (UPDATE) – the data changes without re-animating.
5. Press **F3** (OUT) – the graphics go off air.
6. **Ctrl+S** saves changes on the page (TAKE sends whatever is in the fields, even without saving).

## 3. Custom Page from a Template

1. In Trio, **Templates** panel: click **＋** next to the selected template.
2. A new page is created with the next number and default values. Change the number and name in the editor header.
3. Fill in the fields and save (**Ctrl+S**).
4. The **⧉ Duplicate** button below the page list creates a copy of the current page – handy for a series of lower thirds.

## 4. First Lower Third in Artist (10 minutes)

> **Scene design:** for creating and editing templates, the separate **[VizRS CG Artist](https://github.com/sdorpl/VizRS-CG-Artist/releases)** program (`vizrs-cg-artist`, Tauri 2 for Linux, Windows, and macOS) is recommended; it works without a server and sends finished scenes to the vizrs server. In VizRS CG System, the `/artist` editor in the browser remains as a frozen fallback (e.g. on a remote VPS without installing the app).

Artist panels can be widened and narrowed by dragging the thin dividers between them (double-click restores size); shortcut hints for the panel under the cursor are in the status bar at the bottom of the window.

1. Open **Artist** → **＋ New**, enter a scene name.
2. Click the empty canvas background – **scene settings** will appear on the right. Set the **layer** (e.g. `main`) and **duration** (e.g. 1.5 s).
3. **＋ Add… → Rectangle**. In **Properties**, set X, Y, width, height, and the lower third background color (the panel shows basic settings first – rarer ones are revealed by "＋ … rarely used" or the **All** button; search by typing `/`; right-click on a name restores the default value) (you can also drag the element on the canvas; arrow keys move by 1 px, with Shift by 10 px; mouse wheel zooms the canvas, middle button pans the view, Shift+1 fits the entire scene).
4. **＋ Add… → Text**. Set position, font, size, color. New text has `squeeze` fitting: long text will be squeezed, at most down to `min squeeze` (60%). For a two-line lower third, set `max lines` = 2 and choose `squeeze-each` (the operator breaks lines with Enter, each line squeezes separately, letter height stays the same) or `squeeze-lines` (lines wrap automatically; "line wrapping" = `fill` fills the first line first, like TVP lower thirds), for a narrow fixed-width badge – `squeeze-shrink` (shrinks the font after squeezing).
5. Next to the **text** property, click **⛓** – a control field is created. In scene settings (empty background), give it a label, e.g. "Lower third text".
6. **Save** (Ctrl+S), then **＋ Create page in Trio** in scene settings.

### Custom Font and Graphics – Lower Third Package
1. Select the text, click **⤒** next to the **font** field, and choose a font file (`.ttf`, `.otf`, `.woff`, `.woff2`) – the text uses it immediately, and the font will travel with the lower third package.
2. Graphics or fonts that the scene does not reference directly can be attached in scene settings (empty background): **Package assets** → **＋ Upload and attach**. An uploaded font appears in the font list under its file name (e.g. `MyFont.ttf`). You only need to upload the same font once – re-uploading (including in a package) reuses the existing one, and a file with a taken name and different content gets named `MyFont_2.ttf` without overwriting anything.
3. **⇩ Package** → select scenes → **Download .cgpack** (a single current scene can also be saved with **⇩ Export**). Pages alone (with their scenes) can be saved in Trio via **⇩ Export package** – select pages and **Save .cgpack**.
4. On another workstation or in another show: **⇧ Import** in Artist or **⇧ Import package** in Trio and select the file. First you will see a **plan**: what is new, what is already there. A scene that is already in the show in a different version (or another scene with the same name) awaits your decision: **Update** (pages stay – this is how you replace a fixed lower third), **Copy** (new scene "name (2)"), or **Skip**. A taken page number gets a new number; **shift numbers by** e.g. 1000 moves the entire graphics package into a separate block. **⇧ Import** saves scenes, pages, graphics, and fonts together.
5. Always transfer lower thirds and pages using a `.cgpack` package; **⇩ Show backup** in Trio is only a backup of the entire show, without graphics and fonts. Do not delete the old scene to upload a new one – deleting removes its pages; use **Update** in the import plan.
4. The computer running OBS does not need to have the font installed – the output fetches it from the VizRS server.

### Background Fitted to Text (autofollow)

Select the rectangle and in the **Autofollow** group, enter the text node name in the "follow node(s)" field. The rectangle will fit its width (`w` axis) or height (`h`) to the content, with `margin`.
For an element at the right edge of the screen, set **X point = right** – it will grow to the left.

## 5. In and Out Animation

1. Set the timeline playhead to **0** (Home). Select the rectangle, set **mask R%** = 100 and click **◆** next to this property.
2. Move the playhead to **0.4 s**, set **mask R%** = 0 – a keyframe is created automatically (the property already has animation). The lower third "slides in" from the left.
3. At **0.6 s**, click **＋ Stop** – this is where the graphics will pause after TAKE.
4. After the stop point (e.g. 1.0–1.4 s), create the reverse animation – this will be the out (OUT).
5. Test it: **▶ Take**, **⏏ Out** on the timeline. Clicking a keyframe lets you change the curve (`out` – ease out, `back` – slight overshoot).

You can save a finished set of keyframes as an **animation preset** (Properties, **Animation** tab → Animation presets → ＋ save) and apply it to other nodes.

### Faster: Keyframeless Animation
1. Select a node and open the **Animation** tab in the Properties panel.
2. **in** – choose an effect (e.g. *horizontal wipe*, *slide in*, *pop*), direction, duration, and delay. **out** – same way.
3. For text: **text IN** (e.g. *chars: up*, *typewriter*, *number counter*) and **text OUT**.
4. **loop** – e.g. *pulse* for a "LIVE" badge or *shine* for a bar; plays while the graphics are holding on air.
5. Click **⟲ Fit stop and duration** – the stop point will be placed after the in-animation, and the scene will extend to fit the out-animation. Test **▶ Take** and **⏏ Out**.

### Multi-Element Sequence
1. On the timeline, click **≣ Sequence** – instead of keyframes, you will see in (blue) and out (orange) bars for each element.
2. Select the lower third group and click **⇶ Cascade** – elements will enter one after another every "step" (e.g. 0.1 s), and exit in reverse order. **↳ Sequential** – each enters when the previous one finishes.
3. Drag a bar to shift its start; drag its right edge to extend the animation.
4. Want to fine-tune the animation manually? Select an element and click **◆ To keyframes** – the preset converts to regular keyframes. **◇ From keyframes** works the other way: in/out keyframes convert to a preset (if they don't match exactly, Artist will ask about approximating).

## 6. Displaying in OBS

1. OBS → Sources → **+** → **Browser**.
2. Output URL, width 1920, height 1080. The easiest way is to copy the URL from Trio: the **OBS ⧉** button above the PGM monitor (in the native window also **Output → Address for OBS…**) – the window chooses a port automatically, so it is not always `http://localhost:8088/output`.
3. Check **"Refresh browser when scene becomes active"** – after refreshing, VizRS restores the current air status.
4. Optional: Trio as a dock in OBS (*Docks → Custom Browser Docks* → `http://localhost:8088/trio`).

Switcher with keying (ATEM, Tricaster): two sources – `/output?mode=fill` and `/output?mode=key`.

Channel burned in on a server without a GPU (channel playout): URL `/output?fps=25&fx=step` – animations at the channel's frame rate, blinking and attention loops in steps. On such a channel, a ticker works better in `roll` or `wipe` mode than `crawl`, and on graphics staying on screen for hours (logo, "Live") avoid blinking and loops – what matters is how often the image changes, not how large the graphic is.

## 7. Ticker

1. Load a page with a ticker (in INFO24: *3001*).
2. The messages field is a list: category + content. **Enter** adds a message, **Ctrl+↑↓** moves, ✕ removes. Pasting multiple lines creates multiple messages.
3. Hovering over a message shows it in the preview.
4. On air, **UPDATE** (F4) applies changes without restarting the scroll.
5. Category color: click the square before the category name and pick a color (color picker, `#hex`, or swatch) – it changes for all messages of this category on the page. **from scene** resets to the template color, **Esc** or **Enter** closes the popup. Without a category, the square colors the template label (e.g. URGENT), and if there is none, moves focus to the category field.

Text format for messages: `URGENT|Content`, with category color `SPORT#1f8a4c|Content`, without category – just the content.

## 8. Live Show: Rundown and Macros

- **Rundown** (right column): **＋ page** adds the selected page, reorder by dragging, you can add a note next to an item. **F8 (NEXT)** takes the next item on air (▶ = next, ● = on air, ✓ = played).
- **Macros**: one command per line, e.g.
  ```
  CLEAR
  TAKE 1001
  +2.5 TAKE 3001
  ```
  **⇥ from air** saves the current set of graphics as a macro (segment preset).
- **Channel timing** (only with VizRS CG Playout and ErsatzTV): expand **⏱ channel** below the page name and choose e.g. enter *before end* 60 s, exit 5 s – a "Coming up" lower third will appear one minute before the end of the show. Save the page.
- **Page shortcut**: click the "shortcut" field in the editor header and press e.g. Ctrl+1 – this shortcut triggers TAKE for the page, and when it is on air, OUT.

### Controlling from a Phone

1. Start the server on the network: `vizrs --bind 0.0.0.0 --token <password>`.
2. On a phone on the same network, open `http://<computer-address>:8088/trio?token=<password>` – the same Trio, on a phone it automatically switches to a touch layout.
3. Tap a page in the list, then **TAKE** at the bottom of the screen. You can change the text in the **Edit** tab.

Tapping a page only selects it; it goes on air only after **TAKE**. You can set channel timing (**⏱ channel**) in **Edit** below the page fields, just like in Trio. Pressing and holding a page opens a menu with ARM, and you can also switch tabs by swiping. Show, channel, ⚙ Status, and CLEAR ALL are in the drawer under **☰**. To have an icon on the home screen: on iPhone Safari → **Share** → **Add to Home Screen**; on Android **☰** → **Install app** (requires HTTPS). Description: [DOKUMENTACJA §9.9](DOKUMENTACJA.md#99-trio-na-telefonie-i-w-wąskim-oknie).

## 9. Shortcut Cheat Sheet

**Trio**

| Shortcut | Action |
|---|---|
| F1 / Ctrl+Enter | TAKE |
| F2 | CONTINUE |
| F3 | OUT |
| F4 | UPDATE |
| F6 | ARM (Preview) |
| F8 | NEXT (rundown) |
| digits + Enter | load page |
| ↑ / ↓ | previous / next page |
| Ctrl+S | save page |
| Ctrl+Space | Word Replace (shortcut → word) |
| Shift+Esc | CLEAR ALL |
| right-click on page / layer (native window) | menu: TAKE, ARM, CONTINUE, UPDATE, OUT, Duplicate, Delete |
| Enter / Esc in confirmation dialog | highlighted button / Cancel (Trio shortcuts are disabled while a dialog is open) |

**Artist**

| Shortcut | Action |
|---|---|
| Ctrl+S | save |
| Ctrl+Z / Ctrl+Y | undo / redo |
| Ctrl+D | duplicate node |
| Delete | delete node / keyframe |
| Space | play / pause |
| Home / End | start / end |
| M | marker |
| arrow keys (+Shift) | move by 1 (10) px |

**Preview in Trio:** wheel = zoom, drag = pan, double-click element = zoom in, double-click background = frame element, ⤢ = full screen.

## 10. Common Issues

| Issue | What to do |
|---|---|
| OBS shows nothing | Trio → **⚙ Status**: is "Outputs" ≥ 1? In OBS, click *Refresh cache of current page* in the Browser source. Check URL and token. |
| Template change not visible on air | this is intentional: the layer has a **⏳ new version** badge – click **Deploy now** or do another TAKE. |
| Red "⚠ show save failed" | out of disk space or write permissions to `vizrs-data/`; air keeps running, edits are not saved. |
| "⚠ scene errors: N" | ⚙ Status → error list; the faulty element is hidden, the rest plays. Fix the scene in Artist. "text does not fit" = text on air overflows the lower third – shorten it and press UPDATE. |
| Text too long / squeezed | below the field you see `squeeze: 72%` or `l1: 72%` – orange = squeezed, red = heavily squeezed; **⚠ does not fit** = text overflows the lower third: shorten it or split into lines (Enter). |
| Different font on air than in Artist | use built-in fonts (Oswald, Barlow Condensed, Inter, Roboto, Roboto Condensed, Montserrat) or upload a font file to assets (Package assets → ＋ Upload and attach) and select it in the font field; OBS fetches it from the server. |
| "🔒 editing …" next to page | another operator is editing the page; saving requires confirmation, lock expires after 45 s. |
| Each show needs its own graphics | Trio → show list in the top bar: select show; **▾** → new show or copy of current. |
| Need to revert to an earlier version of the show | ⚙ Status → **Show backups** → Restore. |
| Take everything off air immediately | **Shift+Esc** (CLEAR ALL). |

More: [RUNBOOK.md](RUNBOOK.md) (in Polish) (failures and pre-broadcast checklist).
