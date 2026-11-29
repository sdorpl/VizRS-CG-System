// E2E okna natywnego vizrs-shell (WebKitGTK / WebView2 / WKWebView):
//   node tests/e2e/shell.js [ścieżka-do-vizrs] [ścieżka-do-vizrs-shell]
// Sprawdza: Trio ładuje się w WebView i łączy z serwerem (Artist to osobny program – `artist` odrzucony); powłoka uruchamia `vizrs serve --idle-exit`,
// który po zamknięciu okna kończy pracę sam (gdy nie ma wyjść), a dopóki OBS jest podłączony – działa;
// drugie okno dołącza do działającego serwera; okno „Połącz z serwerem” przełącza Trio na serwer zdalny. Otwiera na kilka sekund widoczne okna (w CI: xvfb-run).
const { spawn, spawnSync } = require('child_process');
const fs = require('fs');
const http = require('http');
const os = require('os');
const path = require('path');
// okna w teście po polsku (lang.rs: VIZRS_LANG wygrywa z językiem systemu, a CI ma en-US); dziedziczą je procesy potomne
process.env.VIZRS_LANG = 'pl';

const BIN = path.resolve(process.argv[2] || path.join(__dirname, '../../target/release/vizrs'));
const SHELL = path.resolve(process.argv[3] || path.join(__dirname, '../../shell/target/release/vizrs-shell'));
const PORT = 19600 + Math.floor(Math.random() * 300);
let failures = 0;
const ok = (cond, msg, info) => { console.log((cond ? 'PASS ' : 'FAIL ') + msg + (!cond && info !== undefined ? ' → ' + JSON.stringify(info) : '')); if (!cond) failures++; };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'vizrs-shell-e2e-'));
const data = path.join(tmp, 'data');

// sonda: czeka na połączenie z serwerem, zwraca tytuł, wskaźnik i liczbę scen/stron
const PROBE = path.join(tmp, 'probe.js');
fs.writeFileSync(PROBE, `(async () => {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  for (let i = 0; i < 50 && document.querySelector('#conn')?.textContent !== 'połączono'; i++) await sleep(100);
  await sleep(500);
  const r = { title: document.title, conn: document.querySelector('#conn')?.textContent, scenes: document.querySelectorAll('#sceneSel option').length, pages: document.querySelectorAll('#pages .item').length };
  (window.__vizrsPost || ((m) => window.ipc.postMessage(m)))('probe:' + JSON.stringify(r));
})();`);
const health = () => new Promise((res) => {
  http.get(`http://127.0.0.1:${PORT}/health`, (r) => { let b = ''; r.on('data', (c) => (b += c)); r.on('end', () => res(JSON.parse(b))); }).on('error', () => res(null));
});
const probe = (kind) => {
  const out = path.join(tmp, kind + '.json');
  fs.rmSync(out, { force: true });
  const r = spawnSync(SHELL, [kind, '--data', data, '--port', String(PORT), '--vizrs', BIN, '--probe', PROBE, '--probe-out', out], { encoding: 'utf8', timeout: 60000 });
  return fs.existsSync(out) ? JSON.parse(fs.readFileSync(out, 'utf8')) : { error: r.status, stderr: r.stderr };
};

(async () => {
  let obs;
  try {
    // 0. Artist to osobny program VizRS CG Artist: `artist` i plik .cgpack kończą się komunikatem, bez okna
    const art = spawnSync(SHELL, ['artist', '--data', data], { encoding: 'utf8', timeout: 20000 });
    ok(art.status === 2 && /VizRS CG Artist/.test(art.stderr), 'vizrs-shell artist odsyła do VizRS CG Artist', { status: art.status, stderr: art.stderr });

    // 0a. most okna: pytanie przy zamykaniu (Trio)
    const P2 = path.join(tmp, 'native.js');
    fs.writeFileSync(P2, `(async () => {
      const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
      for (let i = 0; i < 50 && !document.querySelector('#pages .item'); i++) await sleep(100);
      await sleep(400);
      const r = { cmd: typeof window.__vizrsCmd };
      window.__vizrsCmd('close'); await sleep(50);
      r.modal = !!document.querySelector('#nativeClose');
      document.querySelector('[data-nc="stay"]')?.click();
      (window.__vizrsPost || ((m) => window.ipc.postMessage(m)))('probe:' + JSON.stringify(r));
    })();`);
    const natOut = path.join(tmp, 'native.json');
    spawnSync(SHELL, ['trio', '--data', data, '--port', String(PORT), '--vizrs', BIN, '--probe', P2, '--probe-out', natOut], { encoding: 'utf8', timeout: 60000 });
    const nat = fs.existsSync(natOut) ? JSON.parse(fs.readFileSync(natOut, 'utf8')) : {};
    ok(nat.cmd === 'function' && nat.modal, 'pytanie o niezapisane zmiany przy zamykaniu', nat);
    for (let i = 0; i < 60 && await health(); i++) await sleep(500);

    // 0b. pojedyncza instancja: drugie uruchomienie przekazuje prośbę i kończy pracę
    const siEnv = { ...process.env, XDG_RUNTIME_DIR: tmp };
    const first = spawn(SHELL, ['trio', '--data', data, '--port', String(PORT), '--vizrs', BIN], { env: siEnv, stdio: 'ignore' });
    await sleep(3000);
    const second = spawnSync(SHELL, ['output', '--data', data, '--port', String(PORT), '--vizrs', BIN], { env: siEnv, timeout: 5000 });
    ok(second.status === 0 && first.exitCode === null, 'drugie uruchomienie kończy się od razu, pierwsze działa', second.status);
    first.kill();
    // serwer poprzedniego okna kończy się po --idle-exit; krok 1 dołączyłby do niego i stracił go przy starcie WebKitGTK.
    // Zabite okno (SIGTERM, nie zamknięcie) zostawia proces sieciowy WebKitGTK, który trzyma /events jeszcze 15–20 s.
    for (let i = 0; i < 120 && await health(); i++) await sleep(500);
    ok(!(await health()), 'serwer po zamknięciu okna kończy pracę przed kolejnym krokiem');

    // 1. Trio: powłoka uruchamia serwer, okno łączy się z nim
    const a = probe('trio');
    ok(a.title === 'VizRS Trio' && a.conn === 'połączono' && a.pages > 0, 'Trio w oknie natywnym: strona, połączenie, strony', a);
    const h1 = await health();
    ok(!!h1, 'serwer uruchomiony przez powłokę działa po zamknięciu okna (czeka na --idle-exit)');
    ok(fs.existsSync(path.join(data, '.vizrs.lock')), 'serwer trzyma blokadę katalogu danych');

    // 2. Trio dołącza do tego samego serwera (ta sama instancja). Podłączone „wyjście” trzyma serwer:
    //    start WebKitGTK na runnerze CI trwa dłużej niż --idle-exit (10 s) i serwer kończył się w trakcie.
    //    probe() używa spawnSync (blokuje pętlę zdarzeń), więc najpierw czekamy na odpowiedź /events.
    obs = await new Promise((res) => {
      const req = http.get(`http://127.0.0.1:${PORT}/events`, () => res(req));
      req.on('error', () => res(req));
    });
    const t = probe('trio');
    ok(t.title === 'VizRS Trio' && t.conn === 'połączono' && t.pages > 0, 'drugie okno Trio dołącza do działającego serwera', t);
    const h2 = await health();
    ok(h2 && h1 && h2.instance === h1.instance, 'to ten sam serwer (instance)', [h1?.instance, h2?.instance]);

    // 3. „OBS” (podłączony w kroku 2) – serwer żyje dłużej niż --idle-exit; po odłączeniu kończy pracę
    await sleep(14000);
    ok(!!(await health()), 'z podłączonym wyjściem serwer działa dalej');
    obs.destroy();
    let gone = false;
    for (let i = 0; i < 40 && !gone; i++) { await sleep(1000); gone = !(await health()); }
    ok(gone, 'bez okien i wyjść serwer kończy pracę sam');
    ok(!fs.existsSync(path.join(data, '.vizrs.lock')), 'blokada zwolniona');

    // 4. Plik → Połącz z serwerem: zły token → komunikat, dobry → Trio sterujące serwerem „zdalnym”
    const RPORT = PORT + 1, TOKEN = 'zdalny-token-1234567', cfg = path.join(tmp, 'cfg');
    const remote = spawn(BIN, ['--port', String(RPORT), '--tcp', '0', '--data', path.join(tmp, 'remote'), '--token', TOKEN], { stdio: 'ignore' });
    try {
      await sleep(800);
      const CPROBE = path.join(tmp, 'connect.js');
      fs.writeFileSync(CPROBE, `(async () => {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const $ = (id) => document.getElementById(id);
  if (document.title === 'Połącz z serwerem') {
    $('url').value = 'http://127.0.0.1:${RPORT}'; $('token').value = 'zly-token-12345678'; $('go').click();
    for (let i = 0; i < 50 && !$('err').textContent; i++) await sleep(100);
    $('token').value = '${TOKEN}'; $('keep').checked = true; $('go').click();
    return;
  }
  // strona serwera nie może przełączyć okien na inny adres
  (window.__vizrsPost || ((m) => window.ipc.postMessage(m)))(JSON.stringify({ action: 'connect', url: 'http://127.0.0.1:1' }));
  for (let i = 0; i < 100 && (document.querySelector('#conn')?.textContent !== 'połączono' || !document.querySelector('#pages .item')); i++) await sleep(100);
  (window.__vizrsPost || ((m) => window.ipc.postMessage(m)))('probe:' + JSON.stringify({ href: location.href, title: document.title, conn: document.querySelector('#conn')?.textContent, pages: document.querySelectorAll('#pages .item').length }));
})();`);
      const out = path.join(tmp, 'connect.json');
      spawnSync(SHELL, ['connect', '--data', path.join(tmp, 'local'), '--port', String(PORT + 2), '--vizrs', BIN, '--probe', CPROBE, '--probe-out', out], { encoding: 'utf8', timeout: 60000, env: { ...process.env, VIZRS_CONFIG: cfg } });
      const c = fs.existsSync(out) ? JSON.parse(fs.readFileSync(out, 'utf8')) : {};
      ok(c.title?.startsWith('VizRS Trio') && c.conn === 'połączono' && c.pages > 0 && c.href?.startsWith(`http://127.0.0.1:${RPORT}/trio`), 'okno połączenia przełącza Trio na serwer zdalny z tokenem', c);
      const saved = JSON.parse(fs.readFileSync(path.join(cfg, 'connections.json'), 'utf8'));
      ok(saved.servers[0]?.url === `http://127.0.0.1:${RPORT}` && saved.servers[0]?.token === TOKEN, 'serwer i token na liście zapisanych', saved);
      if (process.platform !== 'win32') ok((fs.statSync(path.join(cfg, 'connections.json')).mode & 0o077) === 0, 'lista zapisanych tylko dla właściciela');
      // 5. ekran logowania w aplikacji: inny serwer → okno „Połącz z serwerem” z wpisanym adresem i tokenem (bez łączenia)
      const LPROBE = path.join(tmp, 'login.js');
      fs.writeFileSync(LPROBE, `(async () => {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const $ = (id) => document.getElementById(id);
  const post = (m) => (window.__vizrsPost || ((x) => window.ipc.postMessage(x)))(m);
  if (document.title === 'Połącz z serwerem') {
    await sleep(300);
    post('probe:' + JSON.stringify({ url: $('url').value, token: $('token').value }));
    return;
  }
  for (let i = 0; i < 50 && !$('server'); i++) await sleep(100);
  if (!$('server')) return post('probe:' + JSON.stringify({ error: 'brak ekranu logowania', href: location.href }));
  $('server').value = 'cg.example.pl'; $('token').value = 'tok-z-logowania';
  $('tok').requestSubmit();
})();`);
      const lout = path.join(tmp, 'login.json');
      // osobny serwer z innym tokenem: ciasteczko z punktu 4 (ten sam host) go nie otwiera – okno pokazuje ekran logowania
      const LPORT = PORT + 3;
      const locked = spawn(BIN, ['--port', String(LPORT), '--tcp', '0', '--data', path.join(tmp, 'locked'), '--token', 'inny-token-987654321'], { stdio: 'ignore' });
      await sleep(800);
      spawnSync(SHELL, ['trio', '--connect', `http://127.0.0.1:${LPORT}`, '--probe', LPROBE, '--probe-out', lout], { encoding: 'utf8', timeout: 60000, env: { ...process.env, VIZRS_CONFIG: path.join(tmp, 'cfg2') } });
      locked.kill();
      const l = fs.existsSync(lout) ? JSON.parse(fs.readFileSync(lout, 'utf8')) : {};
      ok(l.url === 'https://cg.example.pl' && l.token === 'tok-z-logowania', 'ekran logowania: inny serwer otwiera okno połączenia z adresem i tokenem', l);
    } finally {
      remote.kill();
    }
  } catch (e) {
    console.error(e);
    failures++;
  } finally {
    obs?.destroy();
    fs.rmSync(tmp, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
  console.log(failures ? `\n${failures} NIEUDANYCH` : '\nWszystkie testy okna natywnego zaliczone');
  process.exit(failures ? 1 : 0);
})();
