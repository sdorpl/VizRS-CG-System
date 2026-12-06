// Wzorzec UI (/ui-kit): galeria komponentów vizrs-ui.css (PLAN-ui U2). Tylko pokaz zachowań – bez API serwera.
// Poza HTML, bo CSP stron nie wpuszcza skryptów inline.
import { ask, askText, choose } from '/dialogs.js';
import { toast } from '/toast.js';
import { openMenu, buildMenu } from '/menu.js';

const $ = (s) => document.querySelector(s);

const TOASTS = { '': 'Komunikat: krótka informacja o wyniku czynności.', ok: 'Zapisano zmiany.', bad: 'Nie udało się zapisać: serwer nie odpowiada.' };
for (const b of document.querySelectorAll('[data-toast]')) b.addEventListener('click', () => toast(TOASTS[b.dataset.toast], b.dataset.toast));

// wybór jednego z grupy: pasek narzędzi, segmenty, zakładki, wiersze listy i tabeli
function single(container, itemSel, cls, onPick) {
  container.addEventListener('click', (e) => {
    const it = e.target.closest(itemSel);
    if (!it || !container.contains(it) || it.classList.contains('acc')) return;
    for (const x of container.querySelectorAll(itemSel)) x.classList.toggle(cls, x === it);
    onPick?.(it);
  });
}
single($('#tbDemo'), 'button', 'on');
single($('[data-seg-demo]'), 'button', 'on');
single($('#tabsDemo'), 'button', 'on', (b) => { $('#tabsInfo').textContent = b.textContent; });
single($('#listDemo'), '.item', 'sel');
single($('#tableDemo'), 'tr', 'sel');

// okna pytań dialogs.js
$('#bAsk').addEventListener('click', async () => {
  const yes = await ask('Usunąć stronę 1001? Tej czynności nie da się cofnąć.', { title: 'Usuń stronę', ok: 'Usuń', danger: true });
  toast(yes ? 'Usunięto (pokaz)' : 'Anulowano', yes ? 'ok' : '');
});
$('#bAskText').addEventListener('click', async () => {
  const name = await askText('Np. nazwa audycji', { title: 'Nowy show', ok: 'Utwórz' });
  if (name) toast(`Nazwa: ${name}`, 'ok');
});
$('#bChoose').addEventListener('click', async () => {
  const v = await choose('Na którą warstwę?', [{ label: 'back', value: 'back' }, { label: 'main', value: 'main', main: true }, { label: 'front', value: 'front' }], { title: 'Warstwa' });
  if (v) toast(`Warstwa: ${v}`, 'ok');
});

// okno z formularzem (.overlay / .dialog)
const overlay = $('#overlay');
const closeDialog = () => { overlay.hidden = true; };
$('#bDialog').addEventListener('click', () => { overlay.hidden = false; overlay.querySelector('input').focus(); });
overlay.addEventListener('click', (e) => { if (e.target === overlay || e.target.closest('[data-close]')) closeDialog(); });
addEventListener('keydown', (e) => { if (e.key === 'Escape' && !overlay.hidden) closeDialog(); });

// menu kontekstowe (.ctxmenu) – wspólny moduł menu.js (zamykanie: klik obok, Esc, utrata fokusu)
const MENU = [
  { h: 'Strona 1001' },
  { label: 'TAKE', key: 'F1' },
  { label: 'CONTINUE', key: 'F2' },
  { label: 'OUT', key: 'F3', disabled: true },
  '-',
  { label: 'Duplikuj stronę', key: 'Ctrl+D' },
  { label: 'Usuń stronę…', key: 'Del', danger: true },
];
const openAt = (x, y) => openMenu(buildMenu(MENU, (it) => toast(`${it.label} (pokaz)`)), x, y);
$('#ctxArea').addEventListener('contextmenu', (e) => { e.preventDefault(); openAt(e.clientX, e.clientY); });
$('#bMenu').addEventListener('click', (e) => { e.stopPropagation(); const r = e.currentTarget.getBoundingClientRect(); openAt(r.left, r.bottom + 4); });
