// E2E VizRS: uruchamia binarkę na wolnym porcie z pustym katalogiem danych i sprawdza UI w Chromium.
//   node tests/e2e/run.js [ścieżka-do-vizrs]
// Playwright: zmienna PLAYWRIGHT_DIR (katalog z node_modules/playwright) albo zwykłe `require('playwright')`.
const { spawn } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');

function loadPlaywright() {
  const dirs = [process.env.PLAYWRIGHT_DIR].filter(Boolean);
  for (const d of dirs) { try { return require(require.resolve('playwright', { paths: [d] })); } catch (e) { /* dalej */ } }
  return require('playwright');
}

const BIN = path.resolve(process.argv[2] || path.join(__dirname, '../../target/release/vizrs'));
const PORT = 18000 + Math.floor(Math.random() * 1000);
const B = `http://127.0.0.1:${PORT}`;
const TOKEN = 'e2e-token-1';
let failures = 0;
const ok = (cond, msg, info) => { console.log((cond ? 'PASS ' : 'FAIL ') + msg + (!cond && info !== undefined ? ' → ' + JSON.stringify(info) : '')); if (!cond) failures++; };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function waitUp() {
  for (let i = 0; i < 50; i++) { try { await fetch(B + '/api/state', { headers: { 'X-Token': TOKEN } }); return; } catch (e) { await sleep(100); } }
  throw new Error('serwer nie wystartował');
}

(async () => {
  const { chromium } = loadPlaywright();
  const data = fs.mkdtempSync(path.join(os.tmpdir(), 'vizrs-e2e-'));
  const srv = spawn(BIN, ['--port', String(PORT), '--tcp', '0', '--data', data, '--token', TOKEN], { stdio: 'ignore' });
  let browser;
  try {
    await waitUp();
    const api = (p, o = {}) => fetch(B + p, { ...o, headers: { 'X-Token': TOKEN, ...(o.headers || {}) } }).then((r) => r.json());

    // --- zabezpieczenia ---
    ok((await fetch(B + '/api/state')).status === 401, 'API bez tokenu → 401');
    ok((await fetch(B + '/trio')).status === 401, 'UI bez tokenu → 401');
    ok((await fetch(B + '/api/state', { headers: { 'Sec-Fetch-Site': 'cross-site', 'X-Token': TOKEN } })).status === 403, 'żądanie cross-site → 403');
    ok((await fetch(B + '/api/clear', { headers: { Origin: 'http://evil.example', 'X-Token': TOKEN } })).status === 403, 'obcy Origin → 403');

    browser = await chromium.launch();

    // testy sprawdzają polskie napisy: przeglądarka po polsku (i18n.js wybiera język z przeglądarki, a CI ma en-US)

    for (const k of ['newContext', 'newPage']) { const f = browser[k].bind(browser); browser[k] = (o = {}) => f({ locale: 'pl-PL', ...o }); }
    const ctx = await browser.newContext({ viewport: { width: 1920, height: 1080 } });
    const errs = [];
    const page = async (url) => {
      const p = await ctx.newPage();
      p.on('pageerror', (e) => errs.push(url + ': ' + e.message));
      // pytania zadaje okno aplikacji (dialogs.js), nie confirm()/prompt() przeglądarki
      p.on('dialog', (d) => { if (d.type() === 'beforeunload') return d.accept(); errs.push(url + ': okienko przeglądarki: ' + d.message()); d.dismiss(); });
      await p.goto(B + url);
      return p;
    };

    // --- Output + Trio (cookie z tokenem ustawiane przy pierwszym wejściu) ---
    const out = await page('/output?checker=1&token=' + TOKEN);
    await sleep(800);
    await api('/api/take/1001?headline=E2E%20TEKST');
    await sleep(2200);
    ok(await out.evaluate(() => document.body.innerText.includes('E2E TEKST')), 'TAKE → tekst widoczny na Output');
    await api('/api/update/1001?headline=ZMIENIONE&save=0');
    await sleep(800);
    ok(await out.evaluate(() => document.body.innerText.includes('ZMIENIONE')), 'UPDATE na żywo → Output');
    await api('/api/out/main');
    await sleep(2500);
    ok(await out.evaluate(() => !document.body.innerText.includes('ZMIENIONE')), 'OUT → tekst znika z Output');

    // --- zepsuty węzeł nie psuje reszty sceny ani innych warstw; błąd trafia do serwera ---
    const show = await api('/api/show');
    show.scenes.push({
      id: 'bad', name: 'Bad', layer: 'front', width: 1920, height: 1080, duration: 1, stops: [],
      nodes: [
        { id: 'n1', type: 'text', name: 'zly', props: { text: { nie: 'tekst' }, font: [1], size: 'x' }, anim: {} },
        { id: 'n2', type: 'rect', name: 'dobry', props: { x: 10, y: 10, w: 200, h: 50, color: '#ff0000' } },
      ],
    });
    show.pages.push({ id: 'pbad', number: 9000, scene: 'bad', values: {} });
    const imp = await fetch(B + '/api/show?force=1', { method: 'PUT', headers: { 'X-Token': TOKEN }, body: JSON.stringify(show) });
    ok(imp.status === 200, 'import show z force=1 → 200');
    await api('/api/take/1001?headline=PRZED');
    await api('/api/take/9000');
    await sleep(1800);
    ok(await out.evaluate(() => document.body.innerText.includes('PRZED')), 'błędna scena nie psuje innych warstw');
    ok(await out.evaluate(() => { const r = document.querySelector('.vz-layer[data-layer="front"] .vz-rect'); return !!r && r.style.display !== 'none'; }), 'zdrowy węzeł w tej samej scenie nadal się rysuje');
    // wymuszony wyjątek w węźle (getter rzucający) – izolacja + zgłoszenie do serwera
    const isolated = await out.evaluate(async () => {
      const { ScenePlayer } = await import('/renderer.js');
      const div = document.createElement('div'); document.body.appendChild(div);
      const bad = { id: 'b', type: 'rect', name: 'wybuchowy' };
      Object.defineProperty(bad, 'props', { get() { throw new Error('boom-e2e'); } });
      const good = { id: 'g', type: 'rect', name: 'dobry', props: { x: 0, y: 0, w: 50, h: 50, color: '#0f0' } };
      const pl = new ScenePlayer(div, { name: 'WymuszonyBlad', width: 1920, height: 1080, duration: 1, stops: [], nodes: [bad, good] }, {});
      pl.seek(0);
      const g = div.querySelector('[data-id="g"]'), b = div.querySelector('[data-id="b"]');
      const r = { goodShown: g.style.display !== 'none', badHidden: b.style.display === 'none' };
      pl.destroy(); div.remove();
      return r;
    });
    ok(isolated.goodShown && isolated.badHidden, 'wyjątek w jednym węźle: wadliwy ukryty, reszta sceny gra');

    // --- scena, która stoi, nie jest odrysowywana w każdej klatce (zegar – raz na sekundę, UPDATE budzi) ---
    const idle = await out.evaluate(async () => {
      const { ScenePlayer } = await import('/renderer.js');
      const wait = (ms) => new Promise((r) => setTimeout(r, ms));
      const div = document.createElement('div'); document.body.appendChild(div);
      const mk = (nodes) => { const pl = new ScenePlayer(div, { name: 'Bezczynna', width: 1920, height: 1080, duration: 0.3, stops: [0.3], nodes }, { t: 'A' }); pl.n = 0; const ap = pl._apply.bind(pl); pl._apply = (...a) => { pl.n++; return ap(...a); }; pl.take(); return pl; };
      const r = {};
      const st = mk([{ id: 'r', type: 'rect', props: { x: 0, y: 0, w: 100, h: 100, color: '#123', shadow: 8 } }, { id: 'x', type: 'text', fields: { text: 't' }, props: { x: 0, y: 0, w: 400, h: 60, text: 'A' } }]);
      await wait(800); st.n = 0; await wait(1000);
      r.staticApplies = st.n;
      st.update({ t: 'ZMIANA' }); await wait(50);
      r.updated = div.querySelector('[data-id="x"]').textContent === 'ZMIANA';
      st.destroy();
      const ck = mk([{ id: 'c', type: 'clock', props: { x: 0, y: 0, w: 300, h: 60, mode: 'up', format: 'mm:ss' } }]);
      await wait(400); ck.n = 0;
      const seen = new Set();
      for (let i = 0; i < 26; i++) { seen.add(div.querySelector('[data-id="c"]').textContent); await wait(100); }
      r.clockApplies = ck.n; r.clockTexts = seen.size;
      ck.destroy();
      const tr = mk([{ id: 'k', type: 'ticker', props: { x: 0, y: 0, w: 800, h: 60, tickerMode: 'roll', hold: 1, text: 'PIERWSZA\nDRUGA' } }]);
      await wait(300); tr.n = 0;
      const msgs = new Set();
      for (let i = 0; i < 25; i++) { const v = [...div.querySelectorAll('[data-id="k"] span')].find((e) => e.parentElement.style.visibility === 'visible'); msgs.add(v?.textContent); await wait(100); }
      r.rollApplies = tr.n; r.rollMsgs = msgs.size;
      tr.destroy();
      const bl = mk([{ id: 'b', type: 'rect', props: { x: 0, y: 0, w: 50, h: 50, color: '#f00', blink: 1 } }]);
      await wait(600); bl.n = 0; await wait(1000);
      r.blinkApplies = bl.n;
      bl.destroy(); div.remove();
      return r;
    });
    ok(idle.staticApplies <= 2, 'scena stojąca nie jest odrysowywana w każdej klatce', idle);
    ok(idle.updated, 'UPDATE budzi stojącą scenę', idle);
    ok(idle.clockTexts >= 3 && idle.clockApplies <= 12, 'zegar odrysowuje się raz na sekundę i tyka dalej', idle);
    ok(idle.rollMsgs >= 2 && idle.rollApplies < 120, 'ticker roll: rotacja gra dalej, między przejściami scena stoi', idle);
    ok(idle.blinkApplies >= 20, 'miganie gra płynnie (odrysowanie w każdej klatce)', idle);
    await sleep(600);
    const errs0 = await api('/api/errors');
    ok(errs0.some((e) => e.message.includes('boom-e2e')), 'błąd węzła zgłoszony do /api/errors');
    ok((await api('/health')).sceneErrors >= 1, '/health pokazuje błędy scen');
    await api('/api/errors', { method: 'DELETE' });
    await api('/api/clear');

    // --- fonty offline ---
    const css = await fetch(B + '/fonts/fonts.css', { headers: { 'X-Token': TOKEN } });
    ok(css.status === 200 && (await css.text()).includes('Barlow Condensed'), 'fonts.css serwowany lokalnie');
    ok(await out.evaluate(async () => { await document.fonts.load('700 20px "Barlow Condensed"'); return document.fonts.check('700 20px "Barlow Condensed"'); }), 'Barlow Condensed ładuje się offline');
    ok(await out.evaluate(() => ![...document.querySelectorAll('link')].some((l) => /fonts\.googleapis/.test(l.href && l.href) && /Barlow\+Condensed/.test(l.href))), 'brak żądania Google Fonts dla fontu offline');

    // --- snapshot bez migotania (reconnect) ---
    const t0 = await api('/api/take/1002');
    await sleep(2000);
    const flick = await out.evaluate(async () => {
      const host = window.__host; // udostępnione przez output.html
      const before = document.querySelector('.vz-layer[data-layer="main"] .vz-scene');
      const snap = await fetch('/api/state').then((r) => r.json());
      return { hasHost: !!host, same: !!before };
    });
    ok(flick.same, 'warstwa main istnieje przed snapshotem');
    const same = await out.evaluate(async () => {
      const { LayerHost } = await import('/renderer.js');
      const div = document.createElement('div'); document.body.appendChild(div);
      const h = new LayerHost(div);
      const ev = await new Promise((res) => { const es = new EventSource('/events'); es.onmessage = (m) => { es.close(); res(JSON.parse(m.data)); }; });
      h.handle(ev);
      const first = div.querySelector('.vz-scene');
      h.handle(ev); // ponowny snapshot tego samego stanu – ten sam węzeł DOM
      const second = div.querySelector('.vz-scene');
      return ev.t === 'snapshot' && !!first && first === second;
    });
    ok(same, 'ponowny snapshot nie przebudowuje tej samej strony (brak migotania)');
    await api('/api/clear');

    // --- odroczona aktualizacja szablonu ---
    await api('/api/take/1001?headline=SZABLON');
    const sc = (await api('/api/show')).scenes.find((x) => x.name === 'Belka');
    sc.name = 'Belka v2';
    const put = await fetch(B + '/api/scenes/' + sc.id, { method: 'PUT', headers: { 'X-Token': TOKEN }, body: JSON.stringify(sc) });
    ok(put.status === 200, 'zapis szablonu na antenie przyjęty');
    let stt = await api('/api/state');
    ok(stt.layers.some((l) => l.pending), 'warstwa oznaczona jako „czeka nowa wersja szablonu”');
    sc.rev = 0; // nieaktualny odczyt
    const stale = await fetch(B + '/api/scenes/' + sc.id, { method: 'PUT', headers: { 'X-Token': TOKEN }, body: JSON.stringify(sc) });
    ok(stale.status === 409, 'nieaktualny rev sceny → 409');
    await api('/api/deploy/main', { method: 'POST' });
    stt = await api('/api/state');
    ok(!stt.layers.some((l) => l.pending), 'po „Wdróż teraz” brak oczekującej aktualizacji');
    await api('/api/clear');

    // --- Trio: klawisze ---
    const trio = await page('/trio');
    await sleep(800);
    await trio.click('text=Belka PILNE – A2');
    await trio.keyboard.press('F1');
    await sleep(1200);
    let st = await api('/api/state');
    ok(st.layers.some((l) => l.page.number === 1002), 'Trio F1 → TAKE strony 1002');
    await trio.keyboard.press('F3');
    await sleep(600);
    st = await api('/api/state');
    ok(st.layers.length === 0, 'Trio F3 → OUT');

    // --- Artist ---
    const art = await page('/artist');
    await sleep(800);
    ok((await art.locator('#tl').count()) > 0, 'Artist: oś czasu załadowana');

    // --- v1.3: ARM / preview bus, key/fill ---
    await api('/api/arm/1002?headline=ARMED');
    const prv = await page('/output?bus=preview&checker=1');
    await sleep(2200);
    ok(await prv.evaluate(() => document.body.innerText.includes('ARMED')), 'ARM → strona widoczna na wyjściu Preview');
    ok(await out.evaluate(() => !document.body.innerText.includes('ARMED')), 'ARM nie wchodzi na wyjście Program');
    ok((await api('/api/state')).layers.length === 0, 'ARM nie zmienia stanu anteny');
    await api('/api/preview/clear', { method: 'POST' });
    await sleep(400);
    ok(await prv.evaluate(() => !document.body.innerText.includes('ARMED')), 'preview/clear czyści wyjście Preview');
    await prv.close();

    const sh2 = await api('/api/show');
    sh2.scenes.push({ id: 'kf', name: 'KeyFill', layer: 'front', width: 1920, height: 1080, duration: 0.2, stops: [0.2],
      nodes: [{ id: 'r1', type: 'rect', name: 'a', props: { x: 100, y: 100, w: 400, h: 200, color: '#ff0000' } },
              { id: 'r2', type: 'rect', name: 'b', props: { x: 700, y: 100, w: 400, h: 200, color: '#ff000080' } }] });
    sh2.pages.push({ id: 'pkf', number: 9100, scene: 'kf', values: {} });
    await fetch(B + '/api/show?force=1', { method: 'PUT', headers: { 'X-Token': TOKEN }, body: JSON.stringify(sh2) });
    await api('/api/take/9100');
    const px = async (mode) => {
      const pg = await ctx.newPage();
      await pg.setViewportSize({ width: 1920, height: 1080 });
      await pg.goto(B + '/output?mode=' + mode);
      await sleep(1500);
      const png = await pg.screenshot();
      await pg.close();
      const probe = await ctx.newPage();
      const r = await probe.evaluate(async (b64) => {
        const img = new Image(); img.src = 'data:image/png;base64,' + b64; await img.decode();
        const c = document.createElement('canvas'); c.width = img.width; c.height = img.height; const g = c.getContext('2d'); g.drawImage(img, 0, 0);
        const at = (x, y) => Array.from(g.getImageData(x, y, 1, 1).data).slice(0, 3);
        return { solid: at(300, 200), half: at(900, 200), none: at(1500, 800) };
      }, png.toString('base64'));
      await probe.close();
      return r;
    };
    const near = (a, b, t = 14) => a.every((v, i) => Math.abs(v - b[i]) <= t);
    const fill = await px('fill'), key = await px('key');
    ok(near(fill.solid, [255, 0, 0]) && near(fill.half, [128, 0, 0]) && near(fill.none, [0, 0, 0]), 'Fill: kolor na czerni (pełny, półprzezroczysty, tło)');
    ok(near(key.solid, [255, 255, 255]) && near(key.half, [128, 128, 128]) && near(key.none, [0, 0, 0]), 'Key: alfa jako luma (biały / szary / czarny)');
    await api('/api/clear');

    // --- v1.3: komendy zbiorcze, makro, rundown (API) ---
    await api('/api/take/1001,3001');
    ok((await api('/api/state')).layers.length === 2, 'TAKE z listą stron (1001,3001) → dwie warstwy');
    await api('/api/out/main,back');
    ok((await api('/api/state')).layers.length === 0, 'OUT z listą warstw → antena czysta');
    await api('/api/macros', { method: 'POST', body: JSON.stringify({ id: 'mk', name: 'Seg', steps: [{ cmd: 'CLEAR', delay: 0 }, { cmd: 'TAKE 1001', delay: 0 }, { cmd: 'TAKE 3001', delay: 0.4 }] }) });
    await api('/api/macro/Seg', { method: 'POST' });
    await sleep(200);
    ok((await api('/api/state')).layers.length === 1, 'makro: pierwszy krok natychmiast, drugi po opóźnieniu');
    await sleep(600);
    ok((await api('/api/state')).layers.length === 2, 'makro: po opóźnieniu dwie warstwy');
    await api('/api/clear');
    const pgs = (await api('/api/show')).pages;
    await api('/api/rundowns', { method: 'POST', body: JSON.stringify({ id: 'rdx', name: 'Dziennik', items: [
      { id: 'a', page: pgs.find((p) => p.number === 1001).id, note: 'otwarcie' }, { id: 'b', page: pgs.find((p) => p.number === 1002).id, note: '' }] }) });

    // --- v1.3: Trio – rundown, skrót strony, ARM (UI) ---
    await trio.reload();
    await sleep(800);
    await trio.click('[data-tab="rd"]');
    await sleep(300);
    ok((await trio.locator('#rd .item').count()) === 2, 'Trio: rundown pokazuje 2 pozycje');
    await trio.keyboard.press('F8');
    await sleep(900);
    let st2 = await api('/api/state');
    ok(st2.layers.some((l) => l.page.number === 1001) && st2.rundowns.find((r) => r.id === 'rdx').cursor === 'b', 'Trio: F8 (NEXT) bierze 1. pozycję i przesuwa kursor');
    await trio.click('#rdNext');
    await sleep(900);
    st2 = await api('/api/state');
    ok(st2.layers.some((l) => l.page.number === 1002), 'Trio: przycisk NEXT bierze 2. pozycję');
    ok(st2.rundowns.find((r) => r.id === 'rdx').done.includes('a'), '1. pozycja oznaczona jako odegrana');
    await api('/api/clear');
    // skrót strony: ustawiamy przez API (z rev), naciskamy w Trio
    const p3003 = (await api('/api/show')).pages.find((p) => p.number === 3003);
    await api('/api/pages/' + p3003.id, { method: 'PUT', body: JSON.stringify({ ...p3003, hotkey: 'Ctrl+Alt+K' }) });
    await trio.reload(); await sleep(800);
    await trio.keyboard.press('Control+Alt+K');
    await sleep(800);
    ok((await api('/api/state')).layers.some((l) => l.page.number === 3003), 'Trio: skrót Ctrl+Alt+K wywołuje TAKE strony');
    await trio.keyboard.press('Control+Alt+K');
    await sleep(800);
    ok((await api('/api/state')).layers.length === 0, 'Trio: ten sam skrót zdejmuje stronę z anteny');
    await trio.click('text=Belka – budżet'); await trio.keyboard.press('F6'); await sleep(700);
    ok((await api('/api/state')).preview.some((x) => x.page.number === 1001), 'Trio: F6 uzbraja stronę w preview');
    await api('/api/preview/clear', { method: 'POST' });

    // --- v1.4: tekst sformatowany (znaczniki), reguły pól, Word Replace, edycja w podglądzie ---
    const sh3 = await api('/api/show');
    sh3.scenes.push({ id: 'rules', name: 'Reguly', layer: 'front', width: 1920, height: 1080, duration: 0.2, stops: [0.2],
      fieldMeta: {
        title: { label: 'Tytuł', maxChars: 20, softMax: 10, upper: true, typo: true, tab: 2, help: 'wpisz tytuł' },
        sub: { label: 'Podtytuł', maxLines: 2, tab: 1 },
        ro: { label: 'Stały', readonly: true, tab: 3 },
        each: { label: 'Wiersze', maxLines: 2, tab: 4 },
      },
      nodes: [
        { id: 'tt', type: 'text', name: 'titleNode', fields: { text: 'title' }, props: { x: 100, y: 100, w: 1200, h: 100, size: 60, color: '#ffffff', font: 'Barlow Condensed', text: 'Tytul', textFit: 'squeeze-lines', maxLines: 2 } },
        { id: 'st', type: 'text', name: 'subNode', fields: { text: 'sub' }, props: { x: 100, y: 300, w: 1200, h: 100, size: 50, color: '#ffffff', font: 'Barlow Condensed', text: 'Sub', textFit: 'squeeze-lines', maxLines: 2 } },
        { id: 'fl', type: 'text', name: 'fillNode', fields: { text: 'fill' }, props: { x: 800, y: 700, w: 1000, h: 300, size: 60, color: '#ffffff', font: 'Barlow Condensed', text: 'Fill', textFit: 'squeeze-lines', maxLines: 3, lineBreak: 'fill', fillSqueeze: 0.9 } },
        { id: 'ea', type: 'text', name: 'eachNode', fields: { text: 'each' }, props: { x: 100, y: 700, w: 600, h: 140, size: 50, color: '#ffffff', font: 'Barlow Condensed', text: 'Each', textFit: 'squeeze-each', maxLines: 2, squeezeMin: 0.6 } },
        { id: 'rt', type: 'text', name: 'roNode', fields: { text: 'ro' }, props: { x: 100, y: 500, w: 600, h: 60, size: 40, color: '#ffffff', font: 'Barlow Condensed', text: 'stały' } },
      ] });
    sh3.pages.push({ id: 'prules', number: 9200, scene: 'rules', values: { title: 'a', sub: 'b', ro: 'stały' } });
    await fetch(B + '/api/show?force=1', { method: 'PUT', headers: { 'X-Token': TOKEN }, body: JSON.stringify(sh3) });
    await fetch(B + '/api/wordreplace', { method: 'PUT', headers: { 'X-Token': TOKEN }, body: JSON.stringify({ '@p': ['Prezydent'], '@m': ['Minister', 'Ministra'] }) });

    // render znaczników na Output
    await api('/api/take/9200?sub=' + encodeURIComponent('Zwykły {b}gruby{/b} {c=#ff0000}czerwony{/c} {u}pod{/u} {sz=150}duży{/sz} [[wyróżnienie]]'));
    await sleep(1800);
    const fm = await out.evaluate(() => {
      const root = document.querySelector('[data-id="st"] span');
      const sp = [...root.querySelectorAll('span')];
      const css = (t) => { const e = sp.find((x) => x.textContent === t); return e ? getComputedStyle(e) : null; };
      return {
        bold: css('gruby')?.fontWeight, red: css('czerwony')?.color, under: css('pod')?.textDecorationLine, big: sp.find((x) => x.textContent === 'duży')?.style.fontSize,
        mark: !!root.querySelector('mark'), raw: root.textContent.includes('{b}') || root.textContent.includes('{c='),
      };
    });
    ok(Number(fm.bold) >= 800 && fm.red === 'rgb(255, 0, 0)' && fm.under === 'underline' && fm.big === '150%' && fm.mark && !fm.raw, 'znaczniki {b} {c=} {u} {sz=} [[ ]] renderują się, bez surowych znaczników', fm);
    // znacznik obejmujący dwa wiersze (squeeze-lines) – każdy wiersz poprawny
    await api('/api/take/9200?sub=' + encodeURIComponent('{b}pierwszy\ndrugi{/b}'));
    await sleep(1200);
    const carry = await out.evaluate(() => [...document.querySelector('[data-id="st"] > span').children].map((l) => (l.querySelector('span') ? getComputedStyle(l.querySelector('span')).fontWeight : 'brak')));
    ok(carry.length === 2 && carry.every((w) => Number(w) >= 800), 'znacznik {b}…{/b} przenosi się na oba wiersze', carry);
    // twarda spacja (typografia „i\u00a0słowo”) nie jest miejscem podziału przy automatycznym łamaniu
    const nbText = Array.from({ length: 14 }, (_, i) => `I\u00a0SŁOWO${i}`).join(' ');
    await api('/api/take/9200?sub=' + encodeURIComponent(nbText));
    await sleep(1200);
    const nb = await out.evaluate(() => [...document.querySelector('[data-id="st"] > span').children].map((l) => l.textContent));
    ok(nb.length === 2 && nb.every((l) => l.startsWith('I\u00a0SŁOWO') && !/ I$/.test(l)), 'łamanie wierszy nie rozdziela „I\u00a0SŁOWO” (twarda spacja)', nb);
    // lineBreak: fill – pierwszy wiersz wypełniony (ściśnięty najwyżej do fillSqueeze), każdy wiersz z własnym ściśnięciem
    const flText = 'PREZYDENT ANDRZEJ DUDA ZABRAŁ GŁOS WS. UCHWAŁY DOTYCZĄCEJ ZMIAN W MEDIACH PUBLICZNYCH ORAZ W SPRAWIE FINANSOWANIA';
    await api('/api/take/9200?fill=' + encodeURIComponent(flText));
    await sleep(1200);
    const fl = await out.evaluate(() => [...document.querySelector('[data-id="fl"] > span').children].map((l) => ({ t: l.textContent, s: +((l.style.transform.match(/scaleX\(([\d.]+)\)/) || [0, 1])[1]) })));
    ok(fl.length >= 2 && fl.length <= 3 && fl.map((l) => l.t).join(' ') === flText && fl[0].s >= 0.9 - 1e-6 && fl.every((l) => l.s >= 0.6 - 1e-6),
      'lineBreak fill: wiersze wypełniane, ściśnięcie pierwszego ≥ fillSqueeze', fl);
    // squeeze-each: wiersze operatora, każdy ściśnięty osobno, font (wysokość) bez zmian
    const eachLines = () => out.evaluate(() => [...document.querySelector('[data-id="ea"] > span').children].map((l) => ({ t: l.textContent, tf: l.style.transform, fs: l.style.fontSize })));
    const sx = (tf) => +(/scaleX\(([\d.]+)\)/.exec(tf)?.[1] ?? 1);
    await api('/api/take/9200?each=' + encodeURIComponent('Krótki\nBardzo długi drugi wiersz belki, który trzeba ścisnąć'));
    await sleep(1200);
    let el2 = await eachLines();
    ok(el2.length === 2 && sx(el2[0].tf) === 1 && sx(el2[1].tf) < 1 && sx(el2[1].tf) >= 0.6 && el2.every((l) => !l.fs), 'squeeze-each: każdy wiersz ma własne ściśnięcie, font bez zmian', el2);
    await api('/api/take/9200?each=' + encodeURIComponent('Wiersz o wiele za długi nawet przy granicy ściśnięcia sześćdziesięciu procent, naprawdę bardzo długi\nDrugi'));
    await sleep(1200);
    el2 = await eachLines();
    ok(el2.length === 2 && sx(el2[0].tf) === 0.6 && el2.every((l) => !l.fs), 'squeeze-each: za długi wiersz zatrzymuje się na squeezeMin (font bez zmian)', el2);
    const errsOver = await api('/api/errors');
    ok(errsOver.some((e) => e.scene === 'Reguly' && e.message.includes('nie mieści się') && e.message.includes('60%')), 'wyjście zgłasza przepełnienie tekstu do /api/errors', errsOver);
    await api('/api/errors', { method: 'DELETE' });
    await api('/api/clear');

    // pole w Trio z regułami
    await trio.reload(); await sleep(900);
    await trio.fill('#filter', '9200'); await sleep(200);
    await trio.click('#pages .item'); await sleep(500);
    const order = await trio.evaluate(() => [...document.querySelectorAll('#fields [data-f]')].map((e) => e.dataset.f));
    ok(order.join() === 'sub,title,ro,each,fill', 'kolejność Tab wg reguły tab (sub, title, ro, each; pole bez reguły na końcu)', order);
    ok(await trio.evaluate(() => document.querySelector('#fields').innerText.includes('wpisz tytuł')), 'podpowiedź pola widoczna');
    ok(await trio.evaluate(() => document.querySelector('[data-f="ro"]').readOnly), 'pole readonly');
    const tf = trio.locator('[data-f="title"]');
    await tf.fill('');
    await tf.type('wersaliki');
    ok((await tf.inputValue()) === 'WERSALIKI', 'reguła upper zamienia na wersaliki');
    ok((await trio.locator('[data-cnt="title"]').innerText()).startsWith('9 / 20'), 'licznik znaków 9 / 20');
    await tf.type('abc');
    ok(await trio.evaluate(() => document.querySelector('[data-cnt="title"]').className.includes('warn')), 'licznik żółty po przekroczeniu softMax');
    await tf.fill('');
    await tf.type('x'.repeat(30));
    ok((await tf.inputValue()).length <= 20, 'twardy limit maxChars nie pozwala przekroczyć 20 znaków');
    // typografia na zakończenie edycji: „a i w” → twarde spacje, cudzysłowy
    await tf.fill('w domu i "tam" - ok');
    await tf.blur(); await sleep(300);
    const typo = await tf.inputValue();
    ok(typo.includes('W\u00a0DOMU') && typo.includes('I\u00a0\u201eTAM\u201d') && typo.includes('\u2013'), 'polska typografia po zakończeniu edycji', typo);
    // limit linii (sub: maxLines 2)
    const sf = trio.locator('[data-f="sub"]');
    await sf.fill('');
    await sf.click(); await trio.keyboard.type('a'); await trio.keyboard.press('Enter'); await trio.keyboard.type('b'); await trio.keyboard.press('Enter'); await trio.keyboard.type('c');
    ok((await sf.inputValue()).split('\n').length <= 2, 'maxLines blokuje trzecią linię');
    // pasek formatowania: pogrubienie zaznaczenia
    await sf.fill('zaznacz mnie');
    await sf.evaluate((e) => { e.focus(); e.setSelectionRange(8, 12); });
    await trio.click('[data-rtb="sub"] [data-fmt="b"]');
    ok((await sf.inputValue()) === 'zaznacz {b}mnie{/b}', 'przycisk B owija zaznaczenie w {b}…{/b}');
    await trio.click('[data-rtb="sub"] [data-fmt="b"]');
    ok((await sf.inputValue()) === 'zaznacz mnie', 'ponowne B zdejmuje pogrubienie');
    // Word Replace
    await trio.reload(); await sleep(900);
    await trio.fill('#filter', '9200'); await sleep(200);
    await trio.click('#pages .item'); await sleep(400);
    const sf2 = trio.locator('[data-f="sub"]');
    await sf2.fill('');
    await sf2.click(); await trio.keyboard.type('Spotkał się z @p');
    await trio.keyboard.press('Control+Space');
    ok((await sf2.inputValue()) === 'Spotkał się z Prezydent', 'Word Replace: @p + Ctrl+Spacja → Prezydent', await sf2.inputValue());
    await sf2.fill('@m'); await sf2.click(); await sf2.evaluate((e) => e.setSelectionRange(2, 2));
    await trio.keyboard.press('Control+Space'); await sleep(200);
    ok(await trio.evaluate(() => !document.querySelector('#wrMenu').hidden), 'Word Replace: wiele słów → menu wyboru');
    await trio.keyboard.press('2'); await sleep(200);
    ok((await sf2.inputValue()) === 'Ministra', 'Word Replace: wybór klawiszem 2', await sf2.inputValue());
    // klik w element podglądu przenosi do pola
    await sf2.fill('Podgląd'); await sleep(300);
    const box = await trio.evaluate(() => { const it = [...document.querySelectorAll('#pvStage [data-id="tt"]')][0]; const r = it.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; });
    await trio.mouse.click(box.x, box.y); await sleep(200);
    ok(await trio.evaluate(() => document.activeElement?.dataset?.f === 'title'), 'klik w element podglądu ustawia fokus w jego polu');

    // --- v2.0: powiązania (dock) ---
    const sh4 = await api('/api/show');
    const rectScene = (id, name, layer, extra = {}) => ({ id, name, layer, width: 1920, height: 1080, duration: 0.2, stops: [0.2],
      nodes: [{ id: id + 'n', type: 'rect', name: id, props: { x: 100, y: 800, w: 300, h: 100, color: '#00ff00' } }], ...extra });
    sh4.scenes.push(rectScene('dkA', 'DockA', 'main', { dock: [{ target: 'layer:back', dx: 0, dy: -100, dur: 0.3 }, { target: 'page:9302', dx: 50, dy: 0, dur: 0.3 }] }));
    sh4.scenes.push(rectScene('dkB', 'DockB', 'back'));
    sh4.scenes.push(rectScene('dkC', 'DockC', 'front'));
    // tekst i ruch: pomiar tekstu zatwierdza style nowego elementu – bez poprawki przesunięcie dojeżdżało z położenia bazowego
    sh4.scenes.push(rectScene('dkE', 'DockE', 'z1_e', { duration: 0.8, stops: [0.4], dock: [{ target: 'layer:back', dx: 0, dy: -60, dur: 0.6, ease: 'out' }],
      nodes: [{ id: 'dkEn', type: 'rect', name: 'plakietka', props: { x: 100, y: 700, w: 300, h: 50, color: '#d0102b' }, motion: { in: { type: 'zoom', dur: 0.3 } },
        children: [{ id: 'dkEt', type: 'text', name: 'napis', props: { x: 10, y: 0, w: 280, h: 50, text: 'Wydanie specjalne', size: 28, color: '#ffffff' } }] }] }));
    sh4.pages.push({ id: 'pdkE', number: 9305, scene: 'dkE', values: {} });
    sh4.pages.push({ id: 'pdkA', number: 9301, scene: 'dkA', values: {} }, { id: 'pdkB', number: 9302, scene: 'dkB', values: {} }, { id: 'pdkC', number: 9303, scene: 'dkC', values: {} });
    await fetch(B + '/api/show?force=1', { method: 'PUT', headers: { 'X-Token': TOKEN }, body: JSON.stringify(sh4) });
    const dockTf = () => out.evaluate(() => { const e = document.querySelector('.vz-layer[data-layer="main"] .vz-scene'); return e ? new DOMMatrix(getComputedStyle(e).transform).f + ',' + new DOMMatrix(getComputedStyle(e).transform).e : 'brak'; });
    await api('/api/take/9301'); await sleep(900);
    ok((await dockTf()) === '0,0', 'dock: bez grafiki z reguły scena stoi w miejscu', await dockTf());
    await api('/api/take/9303'); await sleep(700); // inna warstwa (front) – nie wyzwala reguły
    ok((await dockTf()) === '0,0', 'dock: obca warstwa nie przesuwa', await dockTf());
    await api('/api/take/9302'); await sleep(900); // back + page:9302 → dy -100, dx 50
    ok((await dockTf()) === '-100,50', 'dock: layer:back i page:9302 sumują przesunięcie (−100, +50)', await dockTf());
    await api('/api/dock/main/off', { method: 'POST' }); await sleep(800);
    ok((await dockTf()) === '0,0', 'dock: nadpisanie operatora (off) zeruje przesunięcie', await dockTf());
    ok((await api('/api/state')).layers.find((l) => l.layer === 'main').dockOff === true, 'dock: stan dockOff w /api/state');
    await api('/api/dock/main/on', { method: 'POST' }); await sleep(800);
    ok((await dockTf()) === '-100,50', 'dock: ponowne włączenie przywraca przesunięcie', await dockTf());
    // odświeżenie wyjścia (snapshot) odtwarza przesunięcie
    const out2 = await page('/output?checker=1'); await sleep(1200);
    ok(await out2.evaluate(() => { const e = document.querySelector('.vz-layer[data-layer="main"] .vz-scene'); return new DOMMatrix(getComputedStyle(e).transform).f === -100; }), 'dock: nowe wyjście (snapshot) ma przesunięcie od razu');
    await out2.close();
    // wyjście jednej warstwy (?layers=main, jak proces warstwy w playoucie): cel z warstwy spoza filtra też przesuwa
    const out3l = await page('/output?checker=1&layers=main&token=' + TOKEN); await sleep(1200);
    const tfL = () => out3l.evaluate(() => { const e = document.querySelector('.vz-layer[data-layer="main"] .vz-scene'); return e ? new DOMMatrix(getComputedStyle(e).transform).f : null; });
    ok((await tfL()) === -100 && (await out3l.evaluate(() => !document.querySelector('.vz-layer[data-layer="back"] .vz-scene'))), 'dock: ?layers=main – cel z innej warstwy (snapshot) przesuwa, sam cel nie jest rysowany', await tfL());
    await api('/api/out/back'); await sleep(900);
    ok((await tfL()) === 0, 'dock: ?layers=main – zejście celu z innej warstwy (out) – powrót', await tfL());
    await api('/api/take/9302'); await sleep(900);
    ok((await tfL()) === -100, 'dock: ?layers=main – wejście celu z innej warstwy (take) przesuwa', await tfL());
    await out3l.close();
    // grafika z regułą wchodząca, gdy cel już jest na antenie – od razu na miejscu (jak w BTB CG), bez dojazdu
    const tfE = () => out.evaluate(() => { const e = document.querySelector('.vz-layer[data-layer="z1_e"] .vz-scene'); return e ? new DOMMatrix(getComputedStyle(e).transform).f : null; });
    await api('/api/take/9305'); await sleep(120);
    ok((await tfE()) === -60, 'dock: grafika wchodząca przy celu na antenie stoi od razu na miejscu', await tfE());
    await api('/api/out/back'); await sleep(250);
    const midE = await tfE();
    ok(midE > -60 && midE < 0, 'dock: zejście celu – powrót płynny (przejście)', midE);
    const trE = await out.evaluate(() => document.querySelector('.vz-layer[data-layer="z1_e"] .vz-scene')?.style.transition || '');
    ok(/0\.6s cubic-bezier\(0?\.22, ?1, ?0?\.36, ?1\)/.test(trE), 'dock: krzywa reguły (ease: out) także przy powrocie', trE);
    await api('/api/take/9302'); await sleep(900);
    await api('/api/out/z1_e'); await sleep(500);
    await api('/api/out/back'); await sleep(900);
    ok((await dockTf()) === '0,0', 'dock: po zdjęciu grafiki scena wraca na miejsce', await dockTf());
    await api('/api/clear');

    // --- powiązania krawędzi (edge, B1–B4): obrys celu w spoczynku, łańcuch, największe przesunięcie, powrót po OUT celu ---
    const fn = await out.evaluate(async () => {
      const m = await import('/renderer.js'), r = {};
      r.top = m.edgeShift('top', 15, [220, 930, 560, 974], [220, 859, 1870, 975]);
      r.miss = m.edgeShift('top', 15, [220, 930, 560, 974], [1000, 859, 1300, 975]);
      r.bottom = m.edgeShift('bottom', 10, [0, 100, 100, 150], [0, 0, 100, 120]);
      r.right = m.edgeShift('right', 0, [0, 0, 50, 50], [10, 10, 80, 40]);
      const air = [{ layer: 'main', scene: 'Belka', rect: [200, 950, 1700, 990] }, { layer: 'back', scene: 'Pas', rect: [0, 1000, 1920, 1080] }];
      r.max = m.dockShift([{ target: 'scene:Belka|scene:Pas', edge: 'top', gap: 5 }], air, 'z2_ws', { rect: [200, 930, 500, 970] });
      r.chain = m.dockShift([{ target: 'scene:Belka', edge: 'top', gap: 5 }], air, 'z2_ws', { rect: [200, 930, 500, 970], offset: () => ({ dx: 0, dy: -30 }) });
      r.fallback = m.dockShift([{ target: 'scene:Belka', edge: 'top', dy: -77 }], [{ layer: 'main', scene: 'Belka', rect: null }], 'z2_ws', { rect: [0, 0, 1, 1] });
      r.mixed = m.dockShift([{ target: 'layer:main', dy: -10 }, { target: 'layer:main', edge: 'top' }], air, 'z2_ws', { rect: [200, 930, 500, 970] });
      r.backStart = m.dockHits({ target: 'layer:main' }, [{ layer: 'main', leaving: true }], 'x').length;
      r.backEnd = m.dockHits({ target: 'layer:main', back: 'end' }, [{ layer: 'main', leaving: true }], 'x').length;
      r.cyc = [...(m.dockCycles(new Map([['a', ['b']], ['b', ['a']], ['c', ['a']]]))).keys()].sort().join(',');
      r.outMs = m.outMs({ duration: 2, stops: [0.5] });
      return r;
    });
    ok(fn.top === -130 && fn.miss === 0 && fn.bottom === 30 && fn.right === 80, 'dock edge: odsunięcie z obrysów, tylko przy kolizji', fn);
    ok(fn.max.dy === -25 && fn.chain.dy === -55 && fn.fallback.dy === -77 && fn.mixed.dy === -30, 'dock edge: największe z celów, łańcuch, zapasowe dy, stała + krawędź', fn);
    ok(fn.backStart === 0 && fn.backEnd === 1 && fn.cyc === 'a,b' && fn.outMs === 1500, 'dock: back end, pętle, czas OUT', fn);
    const sh5 = await api('/api/show');
    const rs = (id, x, y, w, h, extra = {}) => ({ id, type: 'rect', name: id, props: { x, y, w, h, color: '#3060c0' }, ...extra });
    const scn = (id, name, layer, nodes, extra = {}) => ({ id, name, layer, width: 1920, height: 1080, duration: 0.4, stops: [0.2], nodes, ...extra });
    sh5.scenes.push(scn('egP', 'EPas', 'back', [rs('egPr', 0, 1000, 1920, 80)], { duration: 1.2 }));
    sh5.scenes.push(scn('egB', 'EBelka', 'main', [rs('egBr', 200, 950, 1500, 40, { fields: { h: 'wys' } })], { dock: [{ target: 'scene:EPas', edge: 'top', gap: 10 }] }));
    sh5.scenes.push(scn('egW', 'EWs', 'z2_ws', [rs('egWr', 200, 930, 300, 40)], { dock: [{ target: 'scene:EBelka|scene:EPas', edge: 'top', gap: 5, dur: 0.2 }, { target: 'scene:EPas', dx: 40, back: 'end', dur: 0.2 }] }));
    sh5.pages.push({ id: 'pegP', number: 9401, scene: 'egP', values: {} }, { id: 'pegB', number: 9402, scene: 'egB', values: { wys: '40' } }, { id: 'pegW', number: 9403, scene: 'egW', values: {} });
    const putE = await fetch(B + '/api/show?force=1', { method: 'PUT', headers: { 'X-Token': TOKEN }, body: JSON.stringify(sh5) });
    ok(putE.ok, 'show z regułami edge / gap / back zapisany (validate.rs)', putE.status);
    const solo = await page('/output?checker=1&layers=z2_ws&token=' + TOKEN);
    const tfOf = (pg, layer) => pg.evaluate((l) => { const e = document.querySelector(`.vz-layer[data-layer="${l}"] .vz-scene`); if (!e) return null; const m = new DOMMatrix(getComputedStyle(e).transform); return [m.e, m.f]; }, layer);
    await api('/api/take/9401'); await api('/api/take/9402'); await api('/api/take/9403'); await sleep(1100);
    ok(JSON.stringify(await tfOf(out, 'z2_ws')) === '[40,-25]' && JSON.stringify(await tfOf(out, 'main')) === '[0,0]', 'dock edge na wyjściu: WS nad belką (−25) i stałe dx przy pasie', [await tfOf(out, 'z2_ws'), await tfOf(out, 'main')]);
    await api('/api/update/9402?wys=70&save=0'); await sleep(900);
    ok(JSON.stringify(await tfOf(out, 'main')) === '[0,-30]' && JSON.stringify(await tfOf(out, 'z2_ws')) === '[40,-55]', 'dock edge: wyższa belka (UPDATE) odsuwa się od pasa, WS jedzie z nią (łańcuch)', [await tfOf(out, 'main'), await tfOf(out, 'z2_ws')]);
    ok(JSON.stringify(await tfOf(solo, 'z2_ws')) === '[40,-55]', 'dock edge: wyjście samej warstwy (?layers=z2_ws) liczy to samo', await tfOf(solo, 'z2_ws'));
    await api('/api/out/back'); await sleep(500); // OUT pasa trwa 1 s: reguła back: end czeka
    const midB = await tfOf(out, 'z2_ws');
    await sleep(1100);
    const endB = await tfOf(out, 'z2_ws');
    ok(midB?.[0] === 40 && endB?.[0] === 0, 'dock back: end – dx zostaje do końca OUT celu, potem wraca', [midB, endB]);
    await solo.close();
    await api('/api/clear');

    // --- TAKE w czasie OUT na tej samej warstwie: schodząca grafika kończy swoje wyjście obok wchodzącej ---
    const sh6 = await api('/api/show');
    const gone = { anim: { x: [{ t: 0.2, v: 0 }, { t: 1.7, v: 1000 }] } }; // OUT trwa 1,5 s
    sh6.scenes.push(scn('toA', 'TOut', 'main', [rs('toAr', 0, 100, 300, 80, gone)], { duration: 1.7 }), scn('toB', 'TIn', 'main', [rs('toBr', 0, 300, 300, 80)]));
    sh6.pages.push({ id: 'ptoA', number: 9411, scene: 'toA', values: {} }, { id: 'ptoB', number: 9412, scene: 'toB', values: {} });
    await fetch(B + '/api/show?force=1', { method: 'PUT', headers: { 'X-Token': TOKEN }, body: JSON.stringify(sh6) });
    const onMain = () => out.evaluate(() => [...document.querySelectorAll('#stage > .vz-layer[data-layer="main"] .vz-scene')].map((e) => Math.max(...[...e.querySelectorAll('*')].map((x) => Math.round(x.getBoundingClientRect().left)))));
    await out.bringToFront(); // przeglądarka z oknami wstrzymuje animacje karty w tle
    await api('/api/take/9411'); await sleep(700);
    await api('/api/out/main'); await sleep(300);
    await api('/api/take/9412'); await sleep(200);
    const to1 = await onMain(); await sleep(250);
    const to2 = await onMain(); await sleep(1300);
    const to3 = await onMain();
    ok(to1.length === 2 && to2.length === 2 && to2[0] > to1[0] && to3.length === 1 && to3[0] === 0, 'TAKE w czasie OUT: wyjście gra do końca obok nowej grafiki', [to1, to2, to3]);
    await api('/api/clear');

    // --- ściskanie tekstu (squeeze): wskaźnik w Trio, ostrzeżenie po przekroczeniu squeezeMin ---
    await trio.reload(); await sleep(900);
    await trio.fill('#filter', '1102'); await sleep(200);
    await trio.click('#pages .item'); await sleep(500);
    await trio.locator('[data-f="name"]').fill('prof. Konstanty Ildefons Gałczyński-Brzęczyszczykiewicz-Wolański, Politechnika Warszawska'); await sleep(600);
    const sqName = await trio.locator('[data-sq="name"]').innerText();
    ok(/ściśnięcie: \d+%/.test(sqName) && !sqName.includes('nie mieści'), 'Trio: squeeze – wskaźnik ściśnięcia pola', sqName);
    await trio.locator('[data-f="title"]').fill('Bardzo długi opis funkcji gościa programu '.repeat(7)); await sleep(600);
    const sqTitle = await trio.locator('[data-sq="title"]').innerText();
    ok(sqTitle.includes('nie mieści się') && sqTitle.includes('60%'), 'Trio: squeeze – ostrzeżenie poniżej granicy squeezeMin (font bez zmian)', sqTitle);
    ok(await trio.evaluate(() => { const s = document.querySelector('#pvStage [data-id="p_title"] > span'); return s && getComputedStyle(s).fontSize === '32px' && /scaleX\(0\.6\)/.test(s.style.transform); }), 'podgląd: squeeze ściska do 60% bez zmiany fontu');

    // --- v2.0: blokady edycji (dwóch operatorów) ---
    {
      await trio.goto('about:blank'); await sleep(400); // główna strona Trio zwalnia swoje blokady (pagehide)
      // beacon zwalniający przy wcześniejszym trio.reload() potrafi przegrać z przeładowaniem – blokada zostaje
      // wtedy do wygaśnięcia (45 s); test dwóch operatorów zaczyna od czystego stanu
      for (const l of (await api('/api/locks')).filter((x) => x.kind === 'pages')) {
        await api(`/api/unlock/pages/${encodeURIComponent(l.id)}?who=${encodeURIComponent(l.who)}`, { method: 'POST' });
      }
      const ctxA = await browser.newContext({ viewport: { width: 1600, height: 950 } });
      const ctxB = await browser.newContext({ viewport: { width: 1600, height: 950 } });
      await ctxA.addInitScript(() => localStorage.setItem('vizrs.who', 'Anna'));
      await ctxB.addInitScript(() => localStorage.setItem('vizrs.who', 'Jan'));
      const pa = await ctxA.newPage(), pb = await ctxB.newPage();
      await pa.goto(B + '/trio?token=' + TOKEN); await pb.goto(B + '/trio?token=' + TOKEN);
      await sleep(900);
      for (const p of [pa, pb]) { await p.fill('#filter', '9200'); await sleep(150); }
      await pa.click('#pages .item'); await sleep(500);
      ok((await api('/api/locks')).some((l) => l.who === 'Anna' && l.kind === 'pages'), 'blokada: Anna zajęła stronę 9200');
      await pb.click('#pages .item'); await sleep(700);
      ok(await pb.evaluate(() => document.querySelector('#estatus').innerText.includes('Anna')), 'blokada: Jan widzi, że stronę edytuje Anna');
      ok(await pb.evaluate(() => document.querySelector('#pages').innerText.includes('Anna')), 'blokada: lista stron pokazuje 🔒 Anna');
      await pb.click('#eSave');
      ok(await pb.locator('.dlg-text').innerText().then((t) => t.includes('Anna')), 'blokada: okno pytania (nie okienko przeglądarki) mówi, kto edytuje');
      await pb.click('.dlg [data-dlg="0"]'); await sleep(300);
      const locksAfter = (await api('/api/locks')).filter((l) => l.kind === 'pages');
      ok(locksAfter.length === 1 && locksAfter[0].who === 'Anna', 'blokada: Jan nie przejął blokady', locksAfter);
      await pa.goto(B + '/trio'); // Anna wychodzi (pagehide → unlock)
      // beacon zwalniający dochodzi asynchronicznie – na wolnym runnerze CI po ponad 900 ms; czekamy do 10 s
      let held = true;
      for (let i = 0; i < 50 && held; i++) { await sleep(200); held = (await api('/api/locks')).some((l) => l.id === 'prules'); }
      ok(!held, 'blokada: strona 9200 zwolniona po opuszczeniu jej przez Annę');
      // sygnał z pagehide zginął (sendBeacon nic nie wysyła) – przeładowane Trio Anny samo zwalnia jej blokadę na starcie
      await pa.fill('#filter', '9200'); await sleep(150); await pa.click('#pages .item'); await sleep(500);
      ok((await api('/api/locks')).some((l) => l.id === 'prules' && l.who === 'Anna'), 'blokada: Anna znowu zajęła stronę 9200');
      await pa.evaluate(() => { navigator.sendBeacon = () => true; });
      await pa.goto(B + '/trio');
      held = true;
      for (let i = 0; i < 50 && held; i++) { await sleep(200); held = (await api('/api/locks')).some((l) => l.id === 'prules'); }
      ok(!held, 'blokada: bez sygnału pagehide przeładowane Trio zwalnia blokadę swojego operatora');
      await ctxA.close(); await ctxB.close();
      await trio.goto(B + '/trio'); await sleep(800);
    }

    // --- v1.3: OSC + webhook (osobna instancja bez tokenu) ---
    {
      const http = require('http'); const dgram = require('dgram'); const net = require('net');
      const got = [];
      const hook = http.createServer((rq, rs) => { let b = ''; rq.on('data', (c) => (b += c)); rq.on('end', () => { got.push(JSON.parse(b)); rs.end('ok'); }); });
      await new Promise((r) => hook.listen(0, '127.0.0.1', r));
      const hp = hook.address().port, p2 = PORT + 1, oscPort = PORT + 2, d2 = fs.mkdtempSync(path.join(os.tmpdir(), 'vizrs-e2e2-'));
      const srv2 = spawn(BIN, ['--port', String(p2), '--tcp', '0', '--osc', String(oscPort), '--webhook', `http://127.0.0.1:${hp}/h`, '--data', d2], { stdio: 'ignore' });
      for (let i = 0; i < 50; i++) { try { await fetch(`http://127.0.0.1:${p2}/api/state`); break; } catch (e) { await sleep(100); } }
      const pad = (str) => { const b = Buffer.from(str + '\0'); return Buffer.concat([b, Buffer.alloc((4 - (b.length % 4)) % 4)]); };
      const i32 = (n) => { const b = Buffer.alloc(4); b.writeInt32BE(n); return b; };
      const sendOsc = (addr, tags, ...args) => new Promise((res) => { const u = dgram.createSocket('udp4'); u.send(Buffer.concat([pad(addr), pad(tags), ...args]), oscPort, '127.0.0.1', () => { u.close(); res(); }); });
      await sendOsc('/vizrs/take', ',i', i32(1001));
      await sleep(500);
      let s2 = await fetch(`http://127.0.0.1:${p2}/api/state`).then((r) => r.json());
      ok(s2.layers.some((l) => l.page.number === 1001), 'OSC /vizrs/take 1001 → strona na antenie');
      ok(got.some((g) => g.event === 'onAir' && g.page && g.page.number === 1001), 'webhook: zdarzenie onAir dostarczone');
      await sendOsc('/vizrs/clear', ',');
      await sleep(500);
      s2 = await fetch(`http://127.0.0.1:${p2}/api/state`).then((r) => r.json());
      ok(s2.layers.length === 0, 'OSC /vizrs/clear → antena czysta');
      ok(got.some((g) => g.event === 'offAir'), 'webhook: zdarzenie offAir dostarczone');
      hook.close(); { const g = new Promise((r) => { if (srv2.exitCode !== null) r(); else srv2.once('exit', r); }); srv2.kill(); await Promise.race([g, sleep(5000)]); } fs.rmSync(d2, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
    }

    // --- token wyjścia (tylko odczyt): OBS widzi grafikę, ale nie steruje (osobna instancja) ---
    {
      const p3 = PORT + 3, OUTT = 'e2e-wyjscie-1', d3 = fs.mkdtempSync(path.join(os.tmpdir(), 'vizrs-e2e3-'));
      const B3 = `http://127.0.0.1:${p3}`;
      const srv3 = spawn(BIN, ['--port', String(p3), '--tcp', '0', '--data', d3, '--token', TOKEN, '--output-token', OUTT], { stdio: 'ignore' });
      for (let i = 0; i < 50; i++) { try { await fetch(B3 + '/health', { headers: { 'X-Token': TOKEN } }); break; } catch (e) { await sleep(100); } }
      const ctx3 = await browser.newContext({ viewport: { width: 1920, height: 1080 } });
      const out3 = await ctx3.newPage();
      const errs3 = [];
      out3.on('pageerror', (e) => errs3.push(e.message));
      out3.on('response', (r) => { if (r.status() >= 400) errs3.push(r.status() + ' ' + r.url()); });
      await out3.goto(B3 + '/output?token=' + OUTT);
      await sleep(800);
      ok((await fetch(B3 + '/api/take/1001', { method: 'POST', headers: { 'X-Token': OUTT } })).status === 403, 'token wyjścia: TAKE → 403');
      ok((await fetch(B3 + '/trio?token=' + OUTT)).status === 403, 'token wyjścia: Trio → 403');
      await fetch(B3 + '/api/take/1001?headline=TOKEN%20WYJSCIA', { method: 'POST', headers: { 'X-Token': TOKEN } });
      await sleep(2200);
      ok(await out3.evaluate(() => document.body.innerText.includes('TOKEN WYJSCIA')), 'token wyjścia: Output pokazuje grafikę po TAKE operatora');
      ok(errs3.length === 0, 'token wyjścia: Output bez błędów i odmów (fonty, grafiki, zdarzenia)', errs3);
      await ctx3.close();
      // katalog dopiero po wyjściu serwera (do 5 s) – inaczej ENOTEMPTY, gdy jeszcze dopisuje (CI 2026-11-29)
      const gone3 = new Promise((r) => { if (srv3.exitCode !== null) r(); else srv3.once('exit', r); });
      srv3.kill(); await Promise.race([gone3, sleep(5000)]);
      fs.rmSync(d3, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
    }

    // --- ticker: edytor wiadomości w Trio, UPDATE na antenie bez restartu przewijania, /api/ticker ---
    await trio.reload(); await sleep(900);
    await trio.fill('#filter', '3001'); await sleep(200);
    await trio.click('#pages .item'); await sleep(600);
    ok((await trio.locator('.tkx-row').count()) >= 2, 'Trio: pole tickera jako lista wiadomości', await trio.locator('.tkx-row').count());
    await trio.locator('.tkx-txt').first().click();
    await trio.keyboard.press('End'); await trio.keyboard.press('Enter'); await trio.keyboard.type('E2E nowa wiadomość');
    await trio.locator('.tkx-cat').nth(1).fill('SPORT');
    const tkv = await trio.evaluate(() => document.querySelector('[data-tk]').value);
    ok(tkv.split('\n')[1] === 'SPORT|E2E nowa wiadomość', 'Trio: Enter dodaje wiadomość, kategoria zapisana jako KAT|treść', tkv);
    await trio.keyboard.press('Control+ArrowUp');
    ok((await trio.evaluate(() => document.querySelector('[data-tk]').value)).startsWith('SPORT|E2E nowa wiadomość'), 'Trio: Ctrl+↑ przesuwa wiadomość');
    await trio.keyboard.press('Control+s'); await sleep(600);
    ok(((await api('/api/show')).pages.find((p) => p.number === 3001)?.values.items || '').startsWith('SPORT|E2E nowa wiadomość'), 'Trio: zapis strony z listą wiadomości');
    await trio.click('[data-view="groups"]'); await sleep(200);
    ok((await trio.locator('.tkx-card').count()) >= 2, 'Trio: widok grup po kategoriach');
    await trio.click('[data-view="list"]');
    // kolor należy do kategorii: wybór w okienku obejmuje wszystkie jej wiadomości, „ze sceny” go zdejmuje
    const tkVal = () => trio.evaluate(() => document.querySelector('[data-tk]').value);
    await trio.locator('.tkx-cat').nth(1).fill('SPORT'); await trio.locator('.tkx-txt').nth(1).click();
    await trio.locator('.tkx-dot').first().click();
    ok(await trio.locator('.cpk').isVisible(), 'Trio: pole koloru otwiera okienko wyboru');
    await trio.fill('.cpk-hex', '#1f8a4c');
    let tv = (await tkVal()).split('\n');
    ok(tv[0].startsWith('SPORT#1f8a4c|') && tv[1].startsWith('SPORT#1f8a4c|'), 'Trio: kolor obowiązuje całą kategorię', tv.slice(0, 2));
    await trio.locator('.cpk-sv').click({ position: { x: 40, y: 30 } });
    ok(!(await tkVal()).startsWith('SPORT#1f8a4c|'), 'Trio: pole barwy zmienia kolor na bieżąco');
    await trio.click('.cpk-reset');
    ok((await tkVal()).startsWith('SPORT|'), 'Trio: „ze sceny” usuwa własny kolor', (await tkVal()).split('\n')[0]);
    await trio.keyboard.press('Escape');
    ok((await trio.locator('.cpk').count()) === 0, 'Trio: Esc zamyka okienko koloru');
    await trio.locator('.tkx-cat').nth(1).fill('');
    await trio.locator('.tkx-txt').nth(1).click(); await sleep(100);
    // bez kategorii i etykiety nie ma plakietki: pole koloru prowadzi do wpisania kategorii, a nie jest martwe
    await trio.locator('.tkx-dot').nth(2).click();
    ok((await trio.locator('.cpk').count()) === 0 && await trio.evaluate(() => document.activeElement?.classList.contains('tkx-cat')), 'Trio: pole koloru bez plakietki przechodzi do kategorii');
    await trio.locator('.tkx-txt').nth(1).click();
    // ciągłość crawla: zmiana wiadomości na antenie nie zaczyna przewijania od nowa
    await api('/api/clear'); await sleep(300);
    await api('/api/take/3001'); await sleep(2500);
    const tape = () => out.evaluate(() => { const t = document.querySelector('.vz-ticker > div > div > div'); const m = /translateX\((-?[\d.]+)px\)/.exec(t?.style.transform || ''); return { x: m ? +m[1] : null, first: t?.firstElementChild?.textContent || '', t: performance.now() }; });
    const a1 = await tape();
    const add = await api('/api/ticker/3001/add?item=' + encodeURIComponent('E2E|Dodana na antenie'), { method: 'POST' });
    ok(add.onAir === true && add.items.some((x) => x.text === 'Dodana na antenie'), '/api/ticker add: strona na antenie zaktualizowana', add);
    await sleep(700);
    const a2 = await tape();
    const exp = 150 * (a2.t - a1.t) / 1000;
    ok(a1.x !== null && a2.x < a1.x && Math.abs((a1.x - a2.x) - exp) < exp * 0.5 + 40 && a2.first === a1.first, 'UPDATE tickera na antenie: przewijanie płynie dalej (bez skoku)', [a1, a2, exp]);
    ok((await api('/api/ticker/3001')).items.length >= 3, '/api/ticker: lista wiadomości strony');
    // taśma crawla dla playoutu kanału (window.vizrsTape): stan, oddanie taśmy, film jednej klatki
    {
      // klatki odliczane w stronie (funkcja w każdym evaluate – CSP wyjścia nie wpuszcza eval)
      const frames = (n) => new Promise((r) => { const f = (k) => (k ? requestAnimationFrame(() => f(k - 1)) : r()); f(n); });
      const st = await out.evaluate(async (fr) => { vizrsTape.state(); await ((n) => new Promise((r) => { const f = (k) => (k ? requestAnimationFrame(() => f(k - 1)) : r()); f(n); }))(3); return vizrsTape.state(); }, frames.toString());
      const c = st.crawls[0];
      ok(st.crawls.length === 1 && c.w > 500 && c.h > 0 && Number.isFinite(c.s) && !c.hidden && !!c.key, 'vizrsTape.state(): crawl na antenie z oknem i przesunięciem', st);
      const hid = await out.evaluate(async ([id, fr]) => {
        vizrsTape.external(id, true); await ((n) => new Promise((r) => { const f = (k) => (k ? requestAnimationFrame(() => f(k - 1)) : r()); f(n); }))(3);
        return { c: vizrsTape.state().crawls[0], vis: document.querySelector('.vz-ticker > div > div > div').style.visibility };
      }, [c.id, frames.toString()]);
      ok(hid.c.hidden && hid.vis === 'hidden' && hid.c.s > c.s, 'vizrsTape.external: stojący crawl – taśmę ukrywa strona, przesunięcie rośnie', hid);
      const film = await out.evaluate(async ([id, fr]) => {
        const t = document.querySelector('.vz-ticker > div > div > div');
        const s = vizrsTape.state().crawls[0].s + 400;
        vizrsTape.film(id, s); await ((n) => new Promise((r) => { const f = (k) => (k ? requestAnimationFrame(() => f(k - 1)) : r()); f(n); }))(1);
        const during = { cls: document.documentElement.classList.contains('vz-film'), tape: getComputedStyle(t).visibility, label: getComputedStyle(document.querySelector('.vz-rect')).visibility, tf: t.style.transform };
        await ((n) => new Promise((r) => { const f = (k) => (k ? requestAnimationFrame(() => f(k - 1)) : r()); f(n); }))(1);
        return { during, after: document.documentElement.classList.contains('vz-film'), tape: getComputedStyle(t).visibility };
      }, [c.id, frames.toString()]);
      ok(film.during.cls && film.during.tape === 'visible' && film.during.label === 'hidden' && !film.after && film.tape === 'hidden',
        'vizrsTape.film: jedna klatka z samą taśmą, potem zwykła', film);
      const back = await out.evaluate(async ([id, fr]) => { vizrsTape.external(id, false); await ((n) => new Promise((r) => { const f = (k) => (k ? requestAnimationFrame(() => f(k - 1)) : r()); f(n); }))(2); return { c: vizrsTape.state().crawls[0], vis: document.querySelector('.vz-ticker > div > div > div').style.visibility }; }, [c.id, frames.toString()]);
      ok(!back.c.hidden && back.vis === 'visible', 'vizrsTape.external(false): strona znów rysuje taśmę', back);
      // element za crawlem: liczy się to, co maluje nad oknem – litery napisu nad belką nie, prostokąt tak
      const withNode = async (node) => {
        const show = await api('/api/show');
        const scn = show.scenes.find((x) => x.id === show.pages.find((p) => p.number === 3001).scene);
        const find = (ns) => { for (const n of ns) { if (n.type === 'ticker') return [n, ns]; const f = n.children && find(n.children); if (f) return f; } };
        const [cr, sib] = find(scn.nodes);
        const original = JSON.parse(JSON.stringify(scn));
        sib.splice(sib.indexOf(cr) + 1, 0, { ...node, props: { x: cr.props.x, y: cr.props.y - 88, w: 400, h: 100, ...node.props } });
        await fetch(B + '/api/scenes/' + scn.id, { method: 'PUT', headers: { 'X-Token': TOKEN }, body: JSON.stringify(scn) });
        await api('/api/clear'); await sleep(300);
        await api('/api/take/3001'); await sleep(2500);
        const res = await out.evaluate(async (fr) => {
          const id = vizrsTape.state().crawls[0]?.id; vizrsTape.external(id, true); await ((n) => new Promise((r) => { const f = (k) => (k ? requestAnimationFrame(() => f(k - 1)) : r()); f(n); }))(3);
          const c = vizrsTape.state().crawls[0]; vizrsTape.external(id, false); return c;
        }, frames.toString());
        const cur = (await api('/api/show')).scenes.find((x) => x.id === original.id);
        await fetch(B + '/api/scenes/' + cur.id, { method: 'PUT', headers: { 'X-Token': TOKEN }, body: JSON.stringify({ ...original, rev: cur.rev }) });
        return res;
      };
      const txt = await withNode({ id: 'e2e_nad', type: 'text', name: 'nad', props: { text: 'NAD BELKĄ', size: 30, color: '#ffffff' } });
      ok(txt?.hidden === true, 'vizrsTape: pole napisu nad belką zachodzi na okno crawla, litery nie – taśma oddana', txt);
      const rect = await withNode({ id: 'e2e_rect', type: 'rect', name: 'rect', props: { color: '#00ff00' } });
      ok(rect?.hidden === false, 'vizrsTape: prostokąt nad oknem crawla – taśmę rysuje strona', rect);
    }
    await api('/api/clear');

    // --- tekst zmierzony przed wczytaniem fontu mierzy się ponownie także bez zdarzenia `loadingdone` (jak w WebKit) ---
    {
      const ctxF = await browser.newContext({ viewport: { width: 1920, height: 1080 } });
      await ctxF.addInitScript(() => {
        const fs = document.fonts, add = fs.addEventListener.bind(fs);
        fs.addEventListener = (type, ...rest) => (type === 'loadingdone' ? undefined : add(type, ...rest));
      });
      // fonty dochodzą z opóźnieniem: pierwszy pomiar trafia na font zastępczy
      await ctxF.route('**/fonts/*.woff2', async (route) => { await sleep(2500); await route.continue(); });
      const outF = await ctxF.newPage();
      await outF.goto(B + '/output?token=' + TOKEN);
      await sleep(300);
      await api('/api/clear'); await sleep(200);
      await api('/api/take/2001');
      await sleep(5500);
      const sxF = await outF.evaluate(() => {
        const n = [...document.querySelectorAll('.vz-node.vz-text')].find((e) => e.textContent.trim() === 'NA ŻYWO');
        return n ? [n, ...n.querySelectorAll('*')].map((e) => e.style.transform).filter(Boolean).join(' ') : 'brak węzła';
      });
      ok(sxF === '', 'font wczytany po pierwszym pomiarze: „NA ŻYWO” bez zbędnego ściśnięcia (bez loadingdone)', sxF);
      await api('/api/clear');
      await ctxF.close();
    }

    // --- Trio: zmiana warstwy szablonu, także na antenie ---
    {
      await api('/api/clear');
      // osobny kontekst: otwarte karty z SSE wyczerpały już limit 6 połączeń do hosta
      const ctxL = await browser.newContext({ viewport: { width: 1920, height: 1080 } });
      const ol = await ctxL.newPage(); await ol.goto(B + '/output?checker=1&token=' + TOKEN);
      const tl = await ctxL.newPage(); tl.on('pageerror', (e) => errs.push('/trio: ' + e.message));
      await tl.goto(B + '/trio');
      await sleep(800);
      await tl.fill('#cmd', '1001'); await tl.press('#cmd', 'Enter');
      await sleep(300);
      ok(await tl.evaluate(() => document.querySelector('#elayer').value === 'main'), 'warstwa: wybór w Trio pokazuje warstwę szablonu');
      await api('/api/take/1001'); await sleep(1500);
      const shown = () => ol.evaluate(() => [...document.querySelectorAll('.vz-layer')].filter((d) => d.querySelector('.vz-node')).map((d) => d.dataset.layer + ':' + d.style.zIndex).join());
      await ol.evaluate(() => { const n = document.querySelector('.vz-layer[data-layer="main"] .vz-node'); if (n) n.dataset.same = '1'; });
      await tl.selectOption('#elayer', 'front');
      await sleep(700);
      const st = await api('/api/state');
      ok(st.layers.length === 1 && st.layers[0].layer === 'front' && !st.layers[0].pending, 'warstwa: grafika przechodzi na nową warstwę bez znacznika nowej wersji', st.layers);
      ok((await shown()) === 'front:3000', 'warstwa: wyjście ma grafikę na nowej pozycji', await shown());
      ok(await ol.evaluate(() => !!document.querySelector('.vz-layer[data-layer="front"] .vz-node[data-same="1"]')), 'warstwa: te same węzły – bez ponownego wejścia');
      ok(await tl.evaluate(() => document.querySelector('#elayer').value === 'front'), 'warstwa: wybór w Trio po zmianie');
      const pgs = (await api('/api/show')).pages;
      const back = pgs.find((p) => p.number === 3001) || pgs.find((p) => p.number !== 1001);
      const busyNum = back.number;
      const busyLayer = (await api(`/api/take/${busyNum}`)).layer;
      await sleep(500);
      await tl.selectOption('#elayer', busyLayer);
      await tl.click('.dlg [data-dlg="0"]');
      await sleep(500);
      ok((await api('/api/state')).layers.length === 2, 'warstwa: Anuluj przy zajętej warstwie niczego nie zdejmuje');
      ok(await tl.evaluate(() => document.querySelector('#elayer').value === 'front'), 'warstwa: po anulowaniu wybór wraca do bieżącej');
      await tl.selectOption('#elayer', busyLayer);
      await tl.waitForSelector('.dlg'); await tl.keyboard.press('Enter'); // Enter = główny przycisk („Zastąp”)
      await sleep(500);
      const st2 = await api('/api/state');
      ok(st2.layers.length === 1 && st2.layers[0].page.number === 1001 && st2.layers[0].layer === busyLayer, 'warstwa: OK zastępuje grafikę na warstwie docelowej', st2.layers);
      await tl.keyboard.press('F3'); await sleep(400);
      ok((await api('/api/state')).layers.length === 0, 'warstwa: F3 zdejmuje stronę z nowej warstwy');
      await tl.selectOption('#elayer', '+nowa');
      await tl.fill('.dlg-input', 'z7_nowa');
      await tl.click('.dlg button.acc');
      await sleep(500);
      ok((await api('/api/show')).scenes.find((s) => s.id === (pgs.find((p) => p.number === 1001).scene)).layer === 'z7_nowa', 'warstwa: nowa nazwa z okienka trafia do szablonu');
      await tl.selectOption('#elayer', 'main');
      await sleep(400);
      await ctxL.close();
    }

    // --- Trio: okno pytania (dialogs.js) – Esc anuluje, skróty strony nie działają pod oknem, Enter zatwierdza ---
    await api('/api/take/1001'); await sleep(400);
    const onAir = (await api('/api/state')).layers.length;
    await trio.click('#bClear');
    ok(await trio.locator('.dlg button.dlg-danger').innerText() === 'Zdejmij wszystko', 'okno pytania: przycisk nazywa czynność');
    await trio.keyboard.press('F3'); await sleep(300);
    ok((await api('/api/state')).layers.length === onAir && await trio.locator('.dlg').count() === 1, 'okno pytania: skrót strony (F3) nie działa pod otwartym oknem');
    await trio.keyboard.press('Escape'); await sleep(300);
    ok(await trio.locator('.dlg').count() === 0 && (await api('/api/state')).layers.length === onAir, 'okno pytania: Esc anuluje');
    await trio.click('#bClear'); await trio.waitForSelector('.dlg'); await trio.keyboard.press('Enter'); await sleep(500);
    ok((await api('/api/state')).layers.length === 0, 'okno pytania: Enter zatwierdza (antena czysta)');

    // --- Trio: adres wyjścia dla OBS (okno natywne nie ma paska adresu, port wybiera samo) ---
    await trio.click('#pgmObs');
    const obsUrl = await trio.locator('.dlg-input').inputValue();
    ok(obsUrl === B + '/output?token=TOKEN', 'adres dla OBS: host i port serwera, przypomnienie o tokenie', obsUrl);
    ok(/1920/.test(await trio.locator('.dlg-text').innerText()), 'adres dla OBS: wymiary źródła Przeglądarka');
    await trio.context().grantPermissions(['clipboard-read', 'clipboard-write']);
    await trio.click('.dlg button.acc'); await sleep(300);
    ok(await trio.evaluate(() => navigator.clipboard.readText()) === obsUrl, 'adres dla OBS: Kopiuj kładzie adres do schowka');

    // --- Trio: okno Stan systemu ---
    await trio.click('#bSys');
    await sleep(600);
    ok(await trio.evaluate(() => document.querySelector('#sysBox').innerText.includes('Stan systemu')), 'Trio: okno Stan systemu otwiera się');
    await trio.keyboard.press('Escape');

    // --- kopie zapasowe ---
    const bk = await api('/api/backups');
    ok(Array.isArray(bk) && bk.length > 0, 'kopie zapasowe show istnieją');

    ok(errs.length === 0, 'brak błędów JS w UI' + (errs.length ? ': ' + errs.join('; ') : ''));
  } catch (e) {
    console.error(e);
    failures++;
  } finally {
    if (browser) await browser.close();
    srv.kill();
    fs.rmSync(data, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
  console.log(failures ? `\n${failures} NIEUDANYCH` : '\nWszystkie testy E2E zaliczone');
  process.exit(failures ? 1 : 0);
})();
