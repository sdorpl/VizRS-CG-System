// Strona /output (wyjście grafiki): poza HTML, bo CSP stron nie wpuszcza skryptów inline.
  import { LayerHost, ScenePlayer, connectEvents, fitStage, ensureFont, setOutputMode, tapeApi } from '/renderer.js';
  // Parametry URL:
  //   ?layers=main,front   – renderuj tylko wybrane warstwy (osobne źródła w OBS)
  //   ?w=1920&h=1080       – rozdzielczość kanału
  //   ?bg=%2300ff00        – tło (np. chroma key); domyślnie przezroczyste
  //   ?checker=1           – szachownica (podgląd przezroczystości)
  //   ?status=1            – pokaż wskaźnik braku połączenia
  //   ?bus=preview         – wyjście Preview (strony uzbrojone ARM, bez wejścia na antenę)
  //   ?bus=ch-2            – antena kanału playoutu 2 (komendy TCP `@2 …`)
  //   ?mode=fill | key     – Fill (kolor na czerni) i Key (alfa jako luma) dla ATEM/Tricaster
  //   ?fps=25              – lekkie wyjście: animacje najwyżej N klatek/s (klatkaż kanału, bezgłowy Chromium)
  //   ?fx=step             – lekkie wyjście: miganie i efekty uwagi schodkami, efekty ruchowe wyłączone
  const q = new URLSearchParams(location.search);
  setOutputMode({ fps: +q.get('fps') || 0, step: q.get('fx') === 'step' });
  // taśma crawla rysowana przez sidecar VizRS CG Playout (DevTools); bez wywołań nic nie zmienia
  window.vizrsTape = tapeApi;
  const W = +q.get('w') || 1920, H = +q.get('h') || 1080;
  const stage = document.getElementById('stage');
  // podgląd (?checker=1): szachownica albo tło w kadrze kanału (#stage), poza kadrem ciemne pasy (body.preview)
  const preview = !!q.get('checker');
  const bgEl = preview ? stage : document.body;
  if (preview) document.body.classList.add('preview');
  if (q.get('bg')) bgEl.style.background = q.get('bg');
  if (preview) stage.classList.add('checker');
  // podgląd (?checker=1 bez ?bg): tło jak w panelu Trio (ten sam localStorage), zmiana w panelu działa na żywo; OBS (bez checker) zostaje przezroczysty
  if (preview && !q.get('bg')) {
    const applyPanelBg = () => {
      let bg = 'checker';
      try { const v = localStorage.getItem('vizrs.pgmBg') || 'checker'; bg = v === 'custom' ? localStorage.getItem('vizrs.pgmBgCol') || '#808080' : v; } catch { /* brak localStorage */ }
      stage.classList.toggle('checker', bg === 'checker');
      stage.style.background = bg === 'checker' ? '' : bg;
    };
    applyPanelBg();
    addEventListener('storage', (e) => { if (!e.key || e.key.startsWith('vizrs.pgmBg')) applyPanelBg(); });
  }
  const box = document.getElementById('box');
  if (q.get('mode') === 'fill' || q.get('mode') === 'key') document.body.classList.add(q.get('mode'));
  const host = new LayerHost(stage, { bus: /^(preview|ch-.+)$/.test(q.get('bus') || '') ? q.get('bus') : 'program', layers: q.get('layers') ? q.get('layers').split(',').map((s) => s.trim()) : null });
  // błędy scen trafiają do serwera (Trio pokazuje je operatorowi); wizja gra dalej
  const reported = new Map();
  ScenePlayer.onError = (e) => {
    const key = e.scene + '|' + e.message, now = Date.now();
    if (now - (reported.get(key) || 0) < 10000) return;
    reported.set(key, now);
    console.error('[vizrs]', e);
    fetch('/api/report', { method: 'POST', body: JSON.stringify({ scene: e.scene, layer: e.node, message: e.message }) }).catch(() => {});
  };
  // tekst nie mieści się mimo ściśnięcia do squeezeMin – operator widzi to w Trio (⚠ błędy scen); tylko program, nie podgląd
  if (q.get('bus') !== 'preview') ScenePlayer.onOverflow = (e) => ScenePlayer.onError({ scene: e.scene, node: e.node, message: `tekst nie mieści się (ściśnięcie poniżej ${Math.round(e.min * 100)}%): „${e.text.slice(0, 80)}”` });
  const resize = () => fitStage(stage, box, W, H);
  addEventListener('resize', resize); resize();
  // czcionki z assets (np. z paczki belek .cgpack) ładowane z serwera zawczasu – komputer z OBS nie musi ich mieć,
  // a pierwszy TAKE nie czeka na pobranie fontu; nowe pliki (import paczki w trakcie pracy) dochodzą co 30 s
  const preloadFonts = () => fetch('/api/assets').then((r) => (r.ok ? r.json() : [])).then((list) => {
    for (const a of list) if (/\.(ttf|otf|woff2?)$/i.test(a.name)) ensureFont(a.name);
  }).catch(() => {});
  preloadFonts(); setInterval(preloadFonts, 30000);
  const status = document.getElementById('status');
  connectEvents((ev) => host.handle(ev), (ok) => {
    // wskaźnik tylko w trybie podglądu – nigdy na antenie
    if (q.get('status') === '1' || q.get('checker')) status.style.display = ok ? 'none' : 'block';
  });
