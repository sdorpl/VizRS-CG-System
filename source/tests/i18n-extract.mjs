// Narzędzie słownika (tools/i18n-extract.mjs): co jest tekstem interfejsu, a co kodem. Pliki w katalogu tymczasowym.
//   node tests/i18n-extract.mjs
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import assert from 'node:assert/strict';
import { extract, human } from '../tools/i18n-extract.mjs';

const dir = mkdtempSync(join(tmpdir(), 'i18n-extract-'));
const put = (name, src) => { const p = join(dir, name); writeFileSync(p, src); return p; };
const has = (found, ...keys) => keys.forEach((k) => assert.ok(found.has(k), `brak: ${JSON.stringify(k)} – są: ${JSON.stringify([...found.keys()])}`));
const not = (found, ...keys) => keys.forEach((k) => assert.ok(!found.has(k), `niepotrzebny: ${JSON.stringify(k)}`));

try {
  // szablon zagnieżdżony we wstawce – osobny tekst; wstawka ze znacznikiem dzieli tekst jak znacznik
  {
    const f = extract([put('nested.js', [
      'let h = html`<div>`;',
      'h = html`${h}${html`<div class="kf" title="Klucz ${k.t}s = ${esc(k.v)}">Usuń klucz</div>`}`;',
      'h = html`${h}<label>czas s${open ? html`<b>◆</b>` : \'\'}</label>`;',
      'const t = `Wpisów: ${n}${q ? ` (razem ${all})` : \'\'}.`;',
    ].join('\n'))]);
    has(f, 'Klucz {t}s = {x2}', 'Usuń klucz', 'czas s', 'Wpisów: {n}{x2}.', '(razem {all})');
    not(f, 'czas s{x1}', 'czas s{open}');
    const g = extract([put('names.js', 'const a = `Playlista: ${ok.length} pozycji z ${rows.length} w pliku, ${t} i znów ${t}`;')]);
    has(g, 'Playlista: {length} pozycji z {x2} w pliku, {t} i znów {t}');
  }
  // wyrażenie regularne we wstawce nie rozsynchronizowuje skanera (cudzysłów w /"/g)
  {
    const f = extract([put('regex.js', [
      'export const csv = (s) => `"${s.replace(/"/g, \'""\')}"`;',
      'const a = `Plik ${x.replace(/`/g, \'\')} gotowy`;',
      'toast(\'Zapisano scenę\');',
    ].join('\n'))]);
    has(f, 'Zapisano scenę');
    assert.ok([...f.keys()].every((k) => k.length < 60), 'bez kawałków kodu: ' + JSON.stringify([...f.keys()]));
  }
  // obiekt etykiet: wartości (także pojedyncze słowa), bez kluczy
  {
    const f = extract([put('labels.js', "export const ANIM_LABELS = { fade: 'przenikanie', zoom: 'zoom', 'zoom-in': 'zoom z bliska' };\nconst other = { a: 'tekstowy' };")]);
    has(f, 'przenikanie', 'zoom', 'zoom z bliska');
    not(f, 'fade', 'zoom-in', 'tekstowy');
    const g = extract([put('props.js', "export const PROPS = { spacing: { label: 'odstęp liter', t: 'num' }, mask: { label: 'maska', d: 'brak' } };")]);
    has(g, 'odstęp liter', 'maska');
    has(extract([put('short.js', "const G = [{ props: ['w', 'h'], short: ['szer.', 'wys.'] }];")]), 'szer.', 'wys.');
    has(extract([put('tpl.js', "const T = { full: { name: 'Ticker pełny ekran (crawl)', g: {} } };")]), 'Ticker pełny ekran (crawl)');
    not(g, 'num', 'brak');
  }
  // HTML: data-hint, wersaliki; atrybuty techniczne i fragment samych atrybutów – nie tekst
  {
    const f = extract([put('page.html', '<section data-hint="Kanwa: przeciągnij element"><span class="cap">SEKWENCJA</span></section>')]);
    has(f, 'Kanwa: przeciągnij element', 'SEKWENCJA');
    const g = extract([put('attrs.js', [
      "const e = h('div', { class: 'bar pad pager' }, 'Następna strona');",
      'const r = html`<rect ${dash ? html`stroke-dasharray="6 4"` : \'\'}/>`;',
      'const b = html`<i ${off ? html`title="Nie działa teraz"` : \'\'}></i>`;',
    ].join('\n'))]);
    has(g, 'Następna strona', 'Nie działa teraz');
    not(g, 'bar pad pager', 'stroke-dasharray="6 4"', 'title="Nie działa teraz"');
  }
  // Rust: adres w napisie to nie komentarz; moduł testów i nazwy plików pomijane
  {
    const f = extract([put('menu.rs', [
      'fn about() { let s = lang::t("Powered by ErsatzTV (https://ersatztv.org) – playout kanałów"); } // komentarz',
      'const F: &str = "VizRS-Trio-{v}-macos-x86_64.dmg";',
      '#[cfg(test)]',
      'mod tests { fn t() { assert!(true, "brak języka – angielska"); } }',
    ].join('\n'))]);
    has(f, 'Powered by ErsatzTV (https://ersatztv.org) – playout kanałów');
    not(f, 'VizRS-Trio-{v}-macos-x86_64.dmg', 'brak języka – angielska');
  }
  assert.equal(human('VizRS.CG.Artist_{v}_x64.dmg'), false);
  assert.equal(human('Zapisz scenę'), true);
  for (const c of ['0 .16em', 'inset(0 {x1}% 0 0)', '{fontStyle} {size}px "{font}"', 'transform {dur}s {x2}', 'translateX({x1}%) skewX(-20deg)']) assert.equal(human(c), false, c);
  for (const t of ['Skala 100% (Shift+2)', '25 kl./s (PAL, TV w Polsce)', '0 = bez automatycznego skanu', '{label}: tryb', '{message} – ponawiam za 3 s', 'Kod QR', 'Rozmiar {n} px – za duży', 'Top', '{n} plików']) assert.equal(human(t), true, t);
  console.log('i18n-extract: ok');
} finally {
  rmSync(dir, { recursive: true, force: true });
}
