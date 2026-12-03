// Rdzeń języków interfejsu (web/i18n.js): wybór języka, t(), tn(), wzorce {nazwa}. Bez przeglądarki (vm).
//   node tests/i18n.mjs
import { readFileSync } from 'node:fs';
import vm from 'node:vm';
import assert from 'node:assert/strict';

const SRC = readFileSync(new URL('../web/i18n.js', import.meta.url), 'utf8');

function load({ search = '', stored = null, langs = ['pl-PL'], have = 'pl en' } = {}) {
  const store = new Map(stored ? [['vizrs.lang', stored]] : []);
  const ctx = {
    URLSearchParams,
    Intl,
    VIZRS_LANGS: have,
    location: { search },
    navigator: { languages: langs, language: langs[0] },
    localStorage: { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) },
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  vm.runInContext(SRC, ctx);
  return { i: ctx.VizRSI18n, store };
}

// wybór języka
assert.equal(load().i.lang, 'pl');
assert.equal(load({ langs: ['en-US'] }).i.lang, 'en');
assert.equal(load({ langs: ['de-DE', 'pl'] }).i.lang, 'pl', 'pierwszy z języków przeglądarki, który strona ma');
assert.equal(load({ langs: ['de-DE', 'fr'] }).i.lang, 'en', 'żaden – angielski');
assert.equal(load({ langs: ['de-DE', 'fr'], have: 'pl' }).i.lang, 'pl', 'żaden i bez angielskiego – polski');
assert.equal(load({ langs: ['de-AT', 'en'], have: 'en de' }).i.lang, 'de', 'region pomijany');
assert.equal(load({ langs: ['uk'], have: 'en,uk  XX x1' }).i.lang, 'uk', 'lista języków strony: przecinki, śmieci pomijane');
assert.deepEqual([...load({ have: 'en uk x1 e en-US' }).i.langs], ['pl', 'en', 'uk']);
{
  const a = load({ langs: ['de'], have: 'en de' }).i;
  assert.equal(a.auto, true);
  assert.equal(a.detected, 'de');
  assert.equal(a.name('de'), 'Deutsch');
  assert.equal(a.name('xx'), 'xx');
  const b = load({ langs: ['de'], have: 'en de', stored: 'en' }).i;
  assert.equal(b.lang, 'en');
  assert.equal(b.auto, false);
  const { i, store } = load({ search: '?lang=auto', langs: ['de'], have: 'en de', stored: 'en' });
  assert.equal(i.lang, 'de', '?lang=auto – wybór automatyczny');
  assert.equal(store.has('vizrs.lang'), false, '?lang=auto kasuje zapamiętany wybór');
  assert.equal(load({ search: '?lang=de', have: 'pl en' }).i.lang, 'pl', 'język spoza strony – pomijany');
}
assert.equal(load({ langs: [] }).i.lang, 'pl');
assert.equal(load({ langs: ['en'], stored: 'pl' }).i.lang, 'pl', 'zapamiętany wybór wygrywa z przeglądarką');
assert.equal(load({ langs: ['en'], stored: 'xx' }).i.lang, 'en', 'nieznany zapamiętany – pomijany');
{
  const { i, store } = load({ search: '?lang=en', stored: 'pl' });
  assert.equal(i.lang, 'en', '?lang= wygrywa');
  assert.equal(store.get('vizrs.lang'), 'en', '?lang= zapamiętywany');
}
assert.equal(load({ search: '?lang=fr' }).i.lang, 'pl', 'nieznany ?lang= – pomijany');

// po polsku słownik nie działa, {nazwa} tak
{
  const { i } = load();
  i.add('en', { Zapisz: 'Save' });
  assert.equal(i.t('Zapisz'), 'Zapisz');
  assert.equal(i.t('Plik {f}', { f: 'a.mp4' }), 'Plik a.mp4');
  assert.equal(i.tr('Zapisz'), 'Zapisz');
  assert.equal(i.tn(1, 'plik', 'pliki', 'plików'), 'plik');
  assert.equal(i.tn(3, '{n} plik', '{n} pliki', '{n} plików'), '3 pliki');
  assert.equal(i.tn(12, '{n} plik', '{n} pliki', '{n} plików'), '12 plików');
  assert.equal(i.tn(22, '{n} plik', '{n} pliki', '{n} plików'), '22 pliki');
  assert.equal(i.tn(0, '{n} plik', '{n} pliki', '{n} plików'), '0 plików');
}

// angielski
{
  const { i } = load({ langs: ['en'] });
  i.add('pl', { Zapisz: 'nie to' });
  i.add('en', {
    Zapisz: 'Save',
    'Pobieram {plik} – {a} z {b} MB': 'Downloading {plik} – {a} of {b} MB',
    '{n} plików': '{n} files',
    'Stan: {s}': 'State: {s}',
    'na antenie': 'on air',
    '{n} plik|{n} pliki|{n} plików': '{n} file|{n} files',
    'toString': 'x',
  });
  assert.equal(i.t('Zapisz'), 'Save');
  assert.equal(i.t('Brak przekładu'), 'Brak przekładu');
  assert.equal(i.t('Pobieram {plik} – {a} z {b} MB', { plik: 'x.deb', a: 1, b: 2 }), 'Downloading x.deb – 1 of 2 MB');
  assert.equal(i.tr('  Zapisz \n'), '  Save \n', 'białe znaki zostają');
  assert.equal(i.tr('Pobieram x.deb – 1.5 z 20.0 MB'), 'Downloading x.deb – 1.5 of 20.0 MB', 'wzorzec');
  assert.equal(i.tr('7 plików'), '7 files', 'wzorzec od {…}');
  assert.equal(i.tr('Stan: na antenie'), 'State: on air', 'wartość wzorca też tłumaczona');
  assert.equal(i.tr('Coś innego'), 'Coś innego');
  i.add('en', { 'Kod: {x1}': 'Code: {x1}', 'Możesz też wpisać token.': 'You can also enter the token.' });
  assert.equal(i.tr('Kod: abc. Możesz też wpisać token.'), 'Code: abc. Możesz też wpisać token.', 'wstawka z kodem – bez zmian');
  assert.equal(i.tr('Kod:  Możesz też wpisać token.'), 'Code: You can also enter the token.', 'wstawka-zdanie ze spacją (spacje w środku zwinięte)');
  assert.equal(i.tr('constructor'), 'constructor', 'bez pułapek prototypu');
  i.add('en', { 'Klucz {p}{x2} · prawy klik': 'Key {p}{x2} · right click' });
  assert.equal(i.tr('Klucz x · prawy klik'), 'Key x · right click', 'pusta wstawka (warunkowy dopisek)');
  assert.equal(i.tr('Klucz x (+) · prawy klik'), 'Key x (+) · right click');
  i.add('en', { '{label} ({p}) · prawy klik = wartość domyślna': '{label} ({p}) · right-click = default value', 'maska (węzeł)': 'mask (node)', 'krycie': 'opacity' });
  assert.equal(i.tr('maska (węzeł) (mask) · prawy klik = wartość domyślna'), 'mask (node) (mask) · right-click = default value', 'nawias w wstawce: podział z przekładem');
  assert.equal(i.tr('krycie (opacity) · prawy klik = wartość domyślna'), 'opacity (opacity) · right-click = default value');
  assert.equal(i.tn(1, '{n} plik', '{n} pliki', '{n} plików'), '1 file');
  assert.equal(i.tn(5, '{n} plik', '{n} pliki', '{n} plików'), '5 files');
  assert.equal(i.tn(5, 'a', 'b', 'c'), 'c', 'bez przekładu – forma polska');
  assert.equal(i.t('{x} i {y}', { x: '$&', y: null }), '$& i {y}', 'wartość dosłownie, null zostawia znacznik');
}

// liczba mnoga wg CLDR (Intl.PluralRules): ukraiński one|few|many|other
{
  const { i } = load({ langs: ['uk'], have: 'en uk' });
  i.add('uk', { '{n} plik|{n} pliki|{n} plików': '{n} файл|{n} файли|{n} файлів|{n} файла' });
  assert.equal(i.tn(1, '{n} plik', '{n} pliki', '{n} plików'), '1 файл');
  assert.equal(i.tn(3, '{n} plik', '{n} pliki', '{n} plików'), '3 файли');
  assert.equal(i.tn(5, '{n} plik', '{n} pliki', '{n} plików'), '5 файлів');
  assert.equal(i.tn(1.5, '{n} plik', '{n} pliki', '{n} plików'), '1.5 файла');
  i.add('en', { x: 'nie ten język' });
  assert.equal(i.t('x'), 'x');
}

console.log('i18n: ok');
