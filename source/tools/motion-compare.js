// Zgodność ruchu (`node.motion`) i animowanych obrazów w rendererze natywnym (source/render) z Chromium.
//   node tools/motion-compare.js [--only in,out,text-in,text-out,loop,bg,webp] [--vizrs …] [--render …] [--out katalog] [--limit 0.02]
// Plansza: siatka komórek, w każdej element z innym efektem (listy z web/motion.js); Chromium odtwarza ją w wirtualnym zegarze
// (`ScenePlayer.tick` w rytmie 25 kl./s), natywnie – `vizrs-render frame --time`. Piksel różni się, gdy suma różnic kanałów > 24
// (na tle #303036). Dwa warunki, oba z progiem --limit: cała klatka – wszystkie różne piksele (jak native-compare.js);
// każda komórka osobno – piksele, których nie ma też w sąsiedztwie 1 px (bez różnic samego wygładzania krawędzi liter).
const { spawn, execFile } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { pathToFileURL } = require('url');

function loadPlaywright() {
  const dirs = [process.env.PLAYWRIGHT_DIR].filter(Boolean);
  for (const d of dirs) { try { return require(require.resolve('playwright', { paths: [d] })); } catch (e) { /* dalej */ } }
  return require('playwright');
}
const args = process.argv.slice(2);
const opt = (k, d) => { const i = args.indexOf('--' + k); return i >= 0 ? args[i + 1] : d; };
const SRC = path.resolve(__dirname, '..');
const VIZRS = path.resolve(opt('vizrs', path.join(SRC, 'target/release/vizrs')));
const RENDER = path.resolve(opt('render', path.join(SRC, 'render/target/release/vizrs-render')));
const OUT = opt('out', '');
const LIMIT = +opt('limit', '0.02');
const ONLY = opt('only', '') ? opt('only', '').split(',') : null;
const FONTS = path.join(SRC, 'web/fonts');
const FPS = 25, W = 1920, H = 1080, COLS = 5, ROWS = 6, CW = W / COLS, CH = H / ROWS;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** Element w komórce `i`: belka z ramką i dzieckiem, tekst albo inny typ; ruch `motion`. */
function cell(i, name, motion, over = {}) {
  const x = (i % COLS) * CW + 60, y = Math.floor(i / COLS) * CH + 45, w = CW - 120, h = CH - 90;
  const base = { id: 'c' + i, name, motion };
  if (over.text != null) return { ...base, type: 'text', props: { x: x - 40, y: y - 15, w: w + 80, h: h + 30, size: 34, weight: 700, color: '#fff', shadow: 6, align: 'center', textFit: 'squeeze', ...over } };
  const { kids, type = 'rect', ...props } = over;
  return { ...base, type, props: { x, y, w, h, color: '#1257a8', color2: '#4fb3ff', gradAngle: 90, radius: 14, shadow: 10, borderWidth: 3, borderColor: '#ffd23f', ...props },
    children: kids ?? [{ id: 'k' + i, type: 'rect', props: { x: 20, y: 20, w: 90, h: 40, color: '#e11d2e' } }, { id: 't' + i, type: 'text', props: { x: 120, y: 15, w: 120, h: 50, text: 'Źdźbło', size: 30, color: '#fff' } }] };
}
const TEXTS = ['Ala ma kota AVA', 'Wynik 1 250,5 zł', 'Zażółć {b}gęślą{/b} [[jaźń]]', 'Pierwszy wiersz tekstu i drugi'];
/** Treść i układ dobrane tak, żeby efekty trafiły na tekst zwykły, sformatowany, łamany, ściśnięty i ściskany wierszami. */
const textOf = (type, i) => {
  if (type === 'counter') return { text: TEXTS[1] };
  if (/^lines-/.test(type)) return { text: TEXTS[3], maxLines: 2, size: 28 };
  return [{ text: TEXTS[0] }, { text: TEXTS[2] }, { text: TEXTS[0] + ' ściśnięte', size: 40 }, { text: 'Lewy ' + TEXTS[0] + ' i dalej', align: 'left', textFit: 'squeeze-lines', maxLines: 2, size: 30 }, { text: TEXTS[0], align: 'right', spacing: 2 }][i % 5];
};

/** Animowany WebP 40×30, 3 klatki (bezstronny wzorzec dla obu stron), bez zewnętrznych narzędzi: rysuje i koduje przeglądarka. */
async function webp(page) {
  const frames = await page.evaluate(async () => {
    const out = [];
    for (const [c, x] of [['#e11d2e', 0], ['#12a857', 80], ['#ffd23f', 160]]) {
      const k = document.createElement('canvas'); k.width = 240; k.height = 90;
      const g = k.getContext('2d'); g.fillStyle = c; g.fillRect(x, 0, 80, 90); g.fillStyle = 'rgba(255,255,255,.5)'; g.fillRect(0, 60, 240, 30);
      const b = await new Promise((r) => k.toBlob(r, 'image/webp', 1));
      out.push([...new Uint8Array(await b.arrayBuffer())]);
    }
    return out;
  });
  const le = (v, n) => Buffer.from(Array.from({ length: n }, (_, i) => (v >> (8 * i)) & 255));
  const chunk = (id, d) => Buffer.concat([Buffer.from(id), le(d.length, 4), d, Buffer.alloc(d.length & 1)]);
  const body = [Buffer.from('WEBP'), chunk('VP8X', Buffer.concat([Buffer.from([0x12, 0, 0, 0]), le(239, 3), le(89, 3)])), chunk('ANIM', Buffer.alloc(6))];
  for (const f of frames) {
    const b = Buffer.from(f), parts = [];
    for (let i = 12; i + 8 <= b.length;) { const n = b.readUInt32LE(i + 4), e = i + 8 + n + (n & 1); if (['ALPH', 'VP8 ', 'VP8L'].includes(b.toString('latin1', i, i + 4))) parts.push(b.subarray(i, e)); i = e; }
    body.push(chunk('ANMF', Buffer.concat([le(0, 6), le(239, 3), le(89, 3), le(400, 3), Buffer.from([2]), ...parts])));
  }
  const all = Buffer.concat(body);
  return Buffer.concat([Buffer.from('RIFF'), le(all.length, 4), all]);
}

/** Plansze: nazwa grupy, węzły, chwile (s od TAKE) i ewentualny OUT. Stop na 2 s, wyjście do 3 s. */
function boards(MO) {
  const out = [];
  const add = (group, list, times, outAt) => {
    for (let a = 0; a < list.length; a += COLS * ROWS) out.push({ group, nodes: list.slice(a, a + COLS * ROWS).map((f, i) => f(i)), times, outAt });
  };
  const D = { dur: 0.8, delay: 0.2 };
  const own = MO.ANIM_TYPES.filter((t) => !['none', 'slide', 'skew', 'slide-overshoot'].includes(t));   // te jadą przez cały kadr
  const two = own.flatMap((t) => (['flip-x', 'mask-diag'].includes(t) ? [[t, 'left'], [t, t === 'flip-x' ? 'bottom' : 'right']] : [[t, 'left']]));
  add('in', two.map(([t, dir]) => (i) => cell(i, `${t} ${dir}`, { in: { type: t, dir, ...D } })), [0.32, 0.48, 0.72, 1.4]);
  add('out', two.map(([t, dir]) => (i) => cell(i, `${t} ${dir}`, { out: { type: t, dir, ...D } })), [2.52, 2.72, 2.92], 2.2);
  add('text-in', MO.TEXT_IN.slice(1).map((t, k) => (i) => cell(i, t, { textIn: { type: t, ...D, from: MO.STAGGER_FROM[k % 4] } }, textOf(t, k))), [0.32, 0.52, 0.8, 1.6]);
  add('text-out', MO.TEXT_OUT.slice(1).map((t, k) => (i) => cell(i, t, { textOut: { type: t, ...D } }, textOf(t, k))), [2.52, 2.72, 2.92], 2.2);
  const loops = MO.LOOP_TYPES.slice(1).flatMap((t) => [[t, {}], [t, { text: 'Pilne AVA' }]]);
  add('loop', loops.map(([t, o]) => (i) => cell(i, t + (o.text ? ' (tekst)' : ''), { loop: { type: t } }, o)), [0.6, 1.0, 1.72, 2.2]);
  const kinds = [['rect', {}], ['elipsa', { type: 'ellipse', kids: [] }], ['tekst', { text: 'Pilne AVA' }]];
  add('bg', MO.BG_TYPES.slice(1).flatMap((b) => kinds.map(([n, o]) => (i) => cell(i, `${b} ${n}`, { bg: b }, o))), [0.52, 1.0, 1.4, 2.0]);
  add('webp', ['fill', 'contain', 'cover'].map((f) => (i) => cell(i, 'webp ' + f, undefined, { type: 'image', src: 'anim.webp', fitMode: f, kids: [], borderWidth: 0 })), [0.2, 0.6, 1.0, 1.4]);
  return out.filter((b) => !ONLY || ONLY.includes(b.group));
}

(async () => {
  const MO = await import(pathToFileURL(path.join(SRC, 'web/motion.js')));
  const data = fs.mkdtempSync(path.join(os.tmpdir(), 'vizrs-motion-cmp-'));
  fs.mkdirSync(path.join(data, 'assets'));
  fs.writeFileSync(path.join(data, 'show.json'), JSON.stringify({ scenes: [], pages: [], playlists: [] }));
  const port = 19000 + Math.floor(Math.random() * 900), B = `http://127.0.0.1:${port}`;
  const srv = spawn(VIZRS, ['--port', String(port), '--tcp', '0', '--data', data], { stdio: 'ignore' });
  if (OUT) fs.mkdirSync(OUT, { recursive: true });
  const { chromium } = loadPlaywright();
  // chrome-headless-shell domyślnie dopasowuje litery do siatki pikseli (hinting „full”), zwykły Chrome – nie
  const browser = await chromium.launch({ args: ['--font-render-hinting=none'], ...(process.env.PW_CHANNEL ? { channel: process.env.PW_CHANNEL } : {}) });
  const worst = new Map(), whole = [];
  let frames = 0;
  try {
    for (let i = 0; i < 80; i++) { try { await fetch(B + '/api/state'); break; } catch (e) { await sleep(100); } }
    const page = await browser.newPage({ viewport: { width: W, height: H } });
    page.on('pageerror', (e) => { console.log('BŁĄD STRONY ' + e.message); process.exitCode = 1; });
    // zegar strony ustawia test: żadna klatka nie rysuje się sama
    await page.addInitScript(() => { let now = 0; window.setNow = (v) => { now = v; }; performance.now = () => now; window.requestAnimationFrame = () => 0; });
    await page.route(B + '/plansza', (r) => r.fulfill({ contentType: 'text/html', body: '<!doctype html><style>html,body{margin:0;background:transparent;overflow:hidden}</style><div id="s"></div>' }));
    await page.goto(B + '/plansza');
    await page.evaluate(async () => { window.R = await import('/renderer.js'); });
    const anim = await webp(page);
    fs.writeFileSync(path.join(data, 'assets/anim.webp'), anim);
    const list = boards(MO);
    const show = path.join(data, 'plansze.json');
    fs.writeFileSync(show, JSON.stringify({ pages: [], scenes: list.map((b, i) => ({ id: 's' + i, name: 's' + i, width: W, height: H, duration: 3.4, stops: [2], fieldMeta: {}, nodes: b.nodes })) }));
    // natywnie: osobny proces na klatkę, kilka naraz
    const jobs = list.flatMap((b, i) => b.times.map((t) => ({ b, i, t, file: path.join(data, `n${i}-${t}.png`) })));
    const queue = [...jobs];
    const native = Promise.all(Array.from({ length: 3 }, async () => {
      for (let j; (j = queue.shift());) {
        await new Promise((ok, no) => execFile(RENDER, ['frame', '--show', show, '--scene', 's' + j.i, '--time', String(j.t), ...(j.b.outAt ? ['--out-at', String(j.b.outAt)] : []),
          '--fonts', FONTS, '--assets', path.join(data, 'assets'), '-o', j.file], (e, so, se) => {
          if (e) return no(new Error(se || e.message));
          if (/poza rendererem/.test(se)) { console.log(se.trim()); process.exitCode = 1; }
          ok();
        }));
      }
    }));
    const scenes = JSON.parse(fs.readFileSync(show, 'utf8')).scenes;
    for (const [i, b] of list.entries()) {
      // fonty wczytane przed pomiarem tekstu
      await page.evaluate(async () => { await Promise.all([400, 700, 900].map((w) => document.fonts.load(`${w} 30px Inter`, 'Aąż'))); await document.fonts.ready; });
      await page.evaluate(({ s, webpAnim }) => {
        window.setNow(0);
        window.P?.destroy();
        window.P = new window.R.ScenePlayer(document.getElementById('s'), s, {});
        window.P.take();
        window.K = 0;
        window.gone = false;
        window.imgs = webpAnim ? [...document.querySelectorAll('#s img')] : [];
      }, { s: scenes[i], webpAnim: b.group === 'webp' });
      for (const t of b.times) {
        await page.evaluate(async ({ t, outAt, FPS }) => {
          for (; window.K <= Math.round(t * FPS); window.K++) {
            const now = window.K * 1000 / FPS;
            window.setNow(now);
            if (outAt && !window.gone && now >= outAt * 1000 - 1e-6) { window.P.out(); window.gone = true; }
            window.P.tick(window.K ? 1 / FPS : 0, now);
          }
          // animowany obraz ma w przeglądarce własny zegar: klatkę na daną chwilę rozkodowuje ImageDecoder
          for (const im of window.imgs) {
            window.dec ??= new ImageDecoder({ data: await (await fetch(im.src)).arrayBuffer(), type: 'image/webp' });
            await window.dec.tracks.ready;
            const { image } = await window.dec.decode({ frameIndex: Math.floor(t / 0.4) % 3 });
            const k = document.createElement('canvas'); k.width = image.displayWidth; k.height = image.displayHeight;
            k.getContext('2d').drawImage(image, 0, 0); image.close();
            im.dataset.src ??= im.src;
            const u = k.toDataURL('image/png');
            await new Promise((ok) => { im.onload = ok; im.src = u; });
          }
        }, { t, outAt: b.outAt, FPS });
        const shot = await page.screenshot({ omitBackground: true });
        const file = jobs.find((j) => j.i === i && j.t === t).file;
        for (let k = 0; k < 600 && queue.some((j) => j.file === file); k++) await sleep(50);
        for (let k = 0; k < 200; k++) { try { const f = fs.readFileSync(file); if (f.subarray(-8, -4).toString() === 'IEND') break; } catch (e) { /* jeszcze nie ma */ } await sleep(50); }
        const res = await page.evaluate(async ({ a, b, n, COLS, CW, CH, want }) => {
          const px = async (u) => {
            const m = await createImageBitmap(await (await fetch('data:image/png;base64,' + u)).blob());
            const k = new OffscreenCanvas(m.width, m.height), x = k.getContext('2d', { willReadFrequently: true });
            x.fillStyle = '#303036'; x.fillRect(0, 0, k.width, k.height); x.drawImage(m, 0, 0);
            return x.getImageData(0, 0, k.width, k.height);
          };
          const [A, N] = await Promise.all([px(a), px(b)]);
          const D = new ImageData(A.width, A.height), cells = new Array(n).fill(0);
          const diff = (i, j) => Math.abs(A.data[i] - N.data[j]) + Math.abs(A.data[i + 1] - N.data[j + 1]) + Math.abs(A.data[i + 2] - N.data[j + 2]);
          let all = 0;
          for (let y = 0; y < A.height; y++) for (let x = 0; x < A.width; x++) {
            const i = (y * A.width + x) * 4, d = diff(i, i);
            if (d > 24) {
              all++;
              const c = Math.floor(y / CH) * COLS + Math.floor(x / CW);
              let near = false;
              for (let v = Math.max(0, y - 1); v <= Math.min(A.height - 1, y + 1) && !near; v++) for (let u = Math.max(0, x - 1); u <= Math.min(A.width - 1, x + 1); u++) if (diff(i, (v * A.width + u) * 4) <= 24) { near = true; break; }
              if (!near && c < n) { cells[c]++; D.data[i + 2] = 255; }
            }
            D.data[i] = Math.min(255, d * 2); D.data[i + 1] = d > 24 ? 60 : 0; D.data[i + 3] = 255;
          }
          let png = '';
          if (want) {
            const k = document.createElement('canvas'); k.width = A.width; k.height = A.height * 3;
            const x = k.getContext('2d'); [A, N, D].forEach((im, j) => x.putImageData(im, 0, j * A.height));
            png = k.toDataURL('image/png').split(',')[1];
          }
          return { cells: cells.map((c) => c / (CW * CH)), all: all / (A.width * A.height), png };
        }, { a: shot.toString('base64'), b: fs.readFileSync(file).toString('base64'), n: b.nodes.length, COLS, CW, CH, want: !!OUT });
        if (OUT) fs.writeFileSync(path.join(OUT, `${b.group}-${i}-${t}.png`), Buffer.from(res.png, 'base64'));
        frames++;
        whole.push({ k: `${b.group} t = ${t} s`, r: res.all });
        res.cells.forEach((r, c) => {
          const key = `${b.group}: ${b.nodes[c].name}`, w = worst.get(key);
          if (!w || r > w.r) worst.set(key, { r, t });
        });
      }
    }
    await native;
  } finally {
    await browser.close();
    const gone = new Promise((r) => srv.once('exit', r));
    srv.kill();
    await gone;
    fs.rmSync(data, { recursive: true, force: true, maxRetries: 5 });
  }
  const bad = [...worst].filter(([, v]) => v.r > LIMIT);
  for (const [k, v] of worst) console.log(`${v.r > LIMIT ? 'RÓŻNE  ' : 'ZGODNE '} ${k}: ${(v.r * 100).toFixed(2)}% komórki (t = ${v.t} s)`);
  const badF = whole.filter((v) => v.r > LIMIT), top = whole.reduce((a, b) => (b.r > a.r ? b : a), { k: '-', r: 0 });
  for (const v of badF) console.log(`RÓŻNE   cała klatka ${v.k}: ${(v.r * 100).toFixed(2)}%`);
  console.log(`\n${worst.size} efektów, ${frames} klatek (najgorsza ${top.k}: ${(top.r * 100).toFixed(2)}%), powyżej ${(LIMIT * 100).toFixed(1)}%: ${bad.length} efektów, ${badF.length} klatek`);
  if (bad.length || badF.length || !worst.size) process.exitCode = 1;
})();
