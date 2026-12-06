// E2E wzorca UI /ui-kit (sdorpl/VizRS PLAN-ui U2): galeria komponentów vizrs-ui.css – strona z samym rdzeniem stylu,
// wszystkie komponenty wspólne obecne i wyglądające jak w rdzeniu, zachowania (menu kontekstowe, okna pytań, komunikat),
// przekład angielski.
//   node tests/e2e/ui-kit.js [ścieżka-do-vizrs] [katalog-na-zrzuty]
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
const SHOTS = process.argv[3];
const PORT = 19000 + Math.floor(Math.random() * 1000);
const B = `http://127.0.0.1:${PORT}`;
const TOKEN = 'e2e-token-1';
let failures = 0;
const ok = (cond, msg, info) => { console.log((cond ? 'PASS ' : 'FAIL ') + msg + (!cond && info !== undefined ? ' → ' + JSON.stringify(info) : '')); if (!cond) failures++; };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
// komponenty wspólne z PLAN-ui U-D2 – każdy ma sekcję galerii
const COMPS = ['przyciski', 'komendy', 'pasek-narzedzi', 'pola', 'przelaczniki', 'zakladki', 'panel-lista', 'pigulki', 'tabela', 'karty', 'teksty', 'komunikaty', 'menu'];

(async () => {
  const { chromium } = loadPlaywright();
  const data = fs.mkdtempSync(path.join(os.tmpdir(), 'vizrs-e2e-ui-'));
  const srv = spawn(BIN, ['--port', String(PORT), '--tcp', '0', '--data', data, '--token', TOKEN], { stdio: 'ignore' });
  let browser;
  try {
    for (let i = 0; i < 50; i++) { try { await fetch(B + '/health'); break; } catch (e) { await sleep(100); } }
    ok((await fetch(B + '/ui-kit')).status === 401, '/ui-kit bez tokenu → 401');
    const r = await fetch(`${B}/ui-kit?token=${TOKEN}`);
    ok(r.status === 200 && /script-src 'self'/.test(r.headers.get('content-security-policy') || ''), '/ui-kit z tokenem: 200 i CSP stron');

    browser = await chromium.launch();
    const ctx = await browser.newContext({ locale: 'pl-PL', viewport: { width: 1440, height: 1000 } });
    const p = await ctx.newPage();
    const errs = [];
    p.on('pageerror', (e) => errs.push(e.message));
    p.on('console', (m) => { if (m.type() === 'error') errs.push(m.text()); });
    p.on('dialog', (d) => { errs.push('okienko przeglądarki: ' + d.message()); d.dismiss(); });
    await p.goto(`${B}/ui-kit?token=${TOKEN}&lang=pl`);
    await p.waitForLoadState('networkidle');

    const css = await p.$$eval('link[rel=stylesheet]', (l) => l.map((x) => new URL(x.href).pathname));
    ok(css.length === 1 && css[0] === '/vizrs-ui.css', 'strona ładuje tylko wspólny rdzeń stylu', css);
    const comps = await p.$$eval('[data-comp]', (l) => l.map((x) => x.dataset.comp));
    ok(COMPS.every((c) => comps.includes(c)), 'galeria ma każdy komponent wspólny', comps);
    ok(await p.evaluate(() => document.fonts.check('13px Inter')), 'czcionka Inter z pakietu');

    // wygląd z rdzenia: przełącznik bez wyglądu systemowego, segment włączony w akcencie, pasek narzędzi płaski, dioda okrągła
    const look = await p.evaluate(() => {
      const cs = (s) => getComputedStyle(document.querySelector(s));
      const acc = getComputedStyle(document.documentElement).getPropertyValue('--acc').trim();
      return {
        sw: cs('input.switch').appearance, swW: cs('input.switch').width,
        seg: cs('.seg-group > .on').backgroundColor, tb: cs('#tbDemo button:not(.on):not(.acc)').backgroundColor,
        led: cs('.led.on').borderRadius, bar: cs('.statusbar').height, acc,
      };
    });
    ok(look.sw === 'none' && look.swW === '30px', 'przełącznik .switch z rdzenia', look);
    ok(look.seg === 'rgb(245, 165, 36)', 'segment .on w kolorze akcentu', look);
    ok(look.tb === 'rgba(0, 0, 0, 0)', 'pasek narzędzi .tb – przyciski bez tła', look);
    ok(look.led === '50%' && look.bar === '24px', 'dioda .led i pasek stanu .statusbar', look);
    const cmd = await p.evaluate(() => Object.fromEntries(['take', 'cont', 'go', 'stop'].map((k) => [k, getComputedStyle(document.querySelector('button.cmd.' + k)).borderTopColor])));
    ok(cmd.take === 'rgb(239, 68, 68)' && cmd.cont === 'rgb(245, 165, 36)' && cmd.go === 'rgb(34, 197, 94)' && cmd.stop === 'rgb(239, 68, 68)', 'przyciski komend .cmd z rdzenia', cmd);

    // wybór w grupie
    await p.click('[data-seg-demo] button:nth-child(2)');
    ok(await p.$eval('[data-seg-demo] button:nth-child(2)', (b) => b.classList.contains('on')) && !(await p.$eval('[data-seg-demo] button:first-child', (b) => b.classList.contains('on'))), 'segment: jeden włączony');
    await p.click('#tabsDemo button:nth-child(2)');
    ok((await p.textContent('#tabsInfo')) === 'Playlisty', 'zakładki przełączają treść');

    // menu kontekstowe: prawy przycisk otwiera, Esc zamyka; pozycja wyłączona i niebezpieczna
    await p.click('#ctxArea', { button: 'right' });
    ok(await p.isVisible('.ctxmenu'), 'prawy przycisk otwiera .ctxmenu');
    ok(await p.$eval('.ctxmenu', (m) => m.querySelectorAll('button:disabled').length === 1 && !!m.querySelector('button.danger') && !!m.querySelector('hr') && !!m.querySelector('.h')), 'menu: nagłówek, separator, pozycja wyłączona i niebezpieczna');
    const box = await p.$eval('.ctxmenu', (m) => { const r = m.getBoundingClientRect(); return [r.right <= innerWidth, r.bottom <= innerHeight]; });
    ok(box[0] && box[1], 'menu mieści się w oknie', box);
    if (SHOTS) await p.screenshot({ path: path.join(SHOTS, 'ui-kit-menu.png') });
    await p.keyboard.press('Escape');
    ok(!(await p.$('.ctxmenu')), 'Esc zamyka menu');

    // okno pytania dialogs.js: przycisk Usuń w pełnej czerwieni, Esc anuluje
    await p.click('#bAsk');
    await p.waitForSelector('.dlg-back .dlg');
    const del = await p.$eval('.dlg-btns button.dlg-danger', (b) => [b.textContent, getComputedStyle(b).backgroundColor]);
    ok(del[0] === 'Usuń' && del[1] === 'rgb(239, 68, 68)', 'okno pytania: Usuń w pełnej czerwieni', del);
    await p.keyboard.press('Escape');
    await p.waitForSelector('.toast');
    ok(!(await p.$('.dlg-back')) && (await p.textContent('.toast')) === 'Anulowano', 'Esc anuluje pytanie, komunikat .toast');

    // okno z formularzem
    await p.click('#bDialog');
    ok(await p.isVisible('#overlay .dialog'), 'okno .overlay/.dialog otwarte');
    await p.click('#overlay [data-close]');
    ok(await p.isHidden('#overlay'), 'Anuluj zamyka okno');
    await p.click('[data-comp=komunikaty] [data-toast=bad]');
    ok(await p.$eval('.toast', (t) => t.classList.contains('bad') && getComputedStyle(t).color === 'rgb(255, 143, 138)'), 'komunikat o błędzie .toast.bad');
    if (SHOTS) await p.screenshot({ path: path.join(SHOTS, 'ui-kit-pl.png'), fullPage: true });

    // przekład angielski
    await p.goto(`${B}/ui-kit?token=${TOKEN}&lang=en`);
    await p.waitForLoadState('networkidle');
    await sleep(200);
    ok((await p.textContent('h1')) === 'VizRS suite UI kit', 'przekład angielski nagłówka', await p.textContent('h1'));
    ok((await p.textContent('[data-comp=przyciski] h2')) === 'Buttons', 'przekład angielski sekcji');
    // pole wielowierszowe: podpowiedź to tekst UI (przekład), treść – użytkownika (bez przekładu, także dopisana później)
    const ta = await p.evaluate(async () => {
      const t = document.querySelector('#kNote');
      t.value = 'Zapisz'; t.setAttribute('title', 'Notatka');
      const extra = document.createElement('textarea'); extra.placeholder = 'Tekst wielowierszowy'; extra.textContent = 'Zapisz'; document.body.append(extra);
      await new Promise((r) => setTimeout(r, 50));
      const out = { ph: t.placeholder, title: t.title, val: t.value, ph2: extra.placeholder, val2: extra.value };
      extra.remove();
      return out;
    });
    ok(ta.ph === 'Multi-line text' && ta.ph2 === 'Multi-line text' && ta.title === 'Note', 'pole wielowierszowe: podpowiedź i title przetłumaczone', ta);
    ok(ta.val === 'Zapisz' && ta.val2 === 'Zapisz', 'pole wielowierszowe: treść bez przekładu', ta);
    if (SHOTS) await p.screenshot({ path: path.join(SHOTS, 'ui-kit-en.png'), fullPage: true });

    // telefon: nagłówek bez przewijania w bok
    const ph = await browser.newPage({ locale: 'pl-PL', viewport: { width: 390, height: 844 } });
    await ph.goto(`${B}/ui-kit?token=${TOKEN}`);
    await ph.waitForLoadState('networkidle');
    const w = await ph.evaluate(() => document.documentElement.scrollWidth);
    ok(w <= 390, 'telefon: strona bez przewijania w bok', w);

    ok(errs.length === 0, 'bez błędów strony i konsoli', errs);
  } catch (e) {
    ok(false, 'wyjątek: ' + e.message);
  } finally {
    if (browser) await browser.close();
    srv.kill();
    fs.rmSync(data, { recursive: true, force: true });
  }
  console.log(failures ? `\n${failures} niepowodzeń` : '\nwszystko PASS');
  process.exit(failures ? 1 : 0);
})();
