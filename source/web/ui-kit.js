// Wzorzec UI (/ui-kit): galeria komponentów vizrs-ui.css (PLAN-ui U2). Tylko pokaz zachowań – bez API serwera.
// Poza HTML, bo CSP stron nie wpuszcza skryptów inline.
import { ask, askText, choose } from '/dialogs.js';

const $ = (s) => document.querySelector(s);

// komunikat (.toast): jeden naraz, znika po kilku sekundach
let toastEl, toastTimer;
function toast(text, kind) {
  if (!toastEl) { toastEl = document.createElement('div'); document.body.append(toastEl); }
  toastEl.className = 'toast' + (kind ? ' ' + kind : '');
  toastEl.textContent = text;
  toastEl.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { toastEl.hidden = true; }, kind === 'bad' ? 6000 : 3000);
}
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

// menu kontekstowe (.ctxmenu)
const MENU = [
  { h: 'Strona 1001' },
  { label: 'TAKE', key: 'F1' },
  { label: 'CONTINUE', key: 'F2' },
  { label: 'OUT', key: 'F3', disabled: true },
  '-',
  { label: 'Duplikuj stronę', key: 'Ctrl+D' },
  { label: 'Usuń stronę…', key: 'Del', danger: true },
];
let menu;
function closeMenu() { menu?.remove(); menu = null; }
function openMenu(x, y) {
  closeMenu();
  menu = document.createElement('div');
  menu.className = 'ctxmenu';
  menu.setAttribute('role', 'menu');
  for (const it of MENU) {
    if (it === '-') { menu.append(document.createElement('hr')); continue; }
    if (it.h) { const h = document.createElement('div'); h.className = 'h'; h.textContent = it.h; menu.append(h); continue; }
    const b = document.createElement('button');
    b.type = 'button';
    b.setAttribute('role', 'menuitem');
    if (it.danger) b.className = 'danger';
    b.disabled = !!it.disabled;
    const l = document.createElement('span'); l.textContent = it.label;
    const k = document.createElement('kbd'); k.textContent = it.key;
    b.append(l, k);
    b.addEventListener('click', () => { closeMenu(); toast(`${it.label} (pokaz)`); });
    menu.append(b);
  }
  document.body.append(menu);
  // menu nie wychodzi poza okno
  const r = menu.getBoundingClientRect();
  menu.style.left = Math.max(4, Math.min(x, innerWidth - r.width - 4)) + 'px';
  menu.style.top = Math.max(4, Math.min(y, innerHeight - r.height - 4)) + 'px';
}
$('#ctxArea').addEventListener('contextmenu', (e) => { e.preventDefault(); openMenu(e.clientX, e.clientY); });
$('#bMenu').addEventListener('click', (e) => { e.stopPropagation(); const r = e.currentTarget.getBoundingClientRect(); openMenu(r.left, r.bottom + 4); });
addEventListener('mousedown', (e) => { if (menu && !menu.contains(e.target)) closeMenu(); });
addEventListener('keydown', (e) => { if (e.key === 'Escape') closeMenu(); });
addEventListener('blur', closeMenu);
