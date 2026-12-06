// Menu kontekstowe (.ctxmenu z vizrs-ui.css) wspólne dla stron pakietu VizRS (sdorpl/VizRS PLAN-ui U5): jedno otwarte
// naraz, w granicach okna, zamyka je klik obok, Esc, utrata fokusu okna albo wybór pozycji. Kopie: VizRS CG Artist
// (tools/sync-cg.sh), panel VizRS CG Playout (panel/scripts/sync-ui.sh) – zmiana tylko tutaj.
//   openMenu(el, x, y, { onClose })  – pokaż gotowy element (treść i obsługę kliknięć daje aplikacja)
//   openMenu(buildMenu(items, onPick), x, y) – menu z listy pozycji:
//     { label, key?, danger?, disabled?, sel?, value? } · { h: 'nagłówek' } · '-' (separator)
//   closeMenu(), menuOpen()
let cur = null;

export function closeMenu() {
  if (!cur) return;
  const c = cur;
  cur = null;
  if (c.temp) c.el.remove();
  else c.el.hidden = true;
  c.onClose?.();
}

export const menuOpen = () => !!cur;

export function openMenu(el, x, y, { onClose } = {}) {
  closeMenu();
  el.classList.add('ctxmenu');
  el.setAttribute('role', 'menu');
  const temp = !el.isConnected;
  if (temp) document.body.append(el);
  el.hidden = false;
  el.style.left = '0px';
  el.style.top = '0px';
  const r = el.getBoundingClientRect();
  el.style.left = Math.max(4, Math.min(x, innerWidth - r.width - 4)) + 'px';
  el.style.top = Math.max(4, Math.min(y, innerHeight - r.height - 4)) + 'px';
  cur = { el, temp, onClose };
  return closeMenu;
}

export function buildMenu(items, onPick) {
  const m = document.createElement('div');
  for (const it of items) {
    if (it === '-') { m.append(document.createElement('hr')); continue; }
    if (it.h !== undefined) {
      const h = document.createElement('div');
      h.className = 'h';
      h.textContent = it.h;
      m.append(h);
      continue;
    }
    const b = document.createElement('button');
    b.type = 'button';
    b.setAttribute('role', 'menuitem');
    b.className = [it.danger && 'danger', it.sel && 'sel'].filter(Boolean).join(' ');
    b.disabled = !!it.disabled;
    const l = document.createElement('span');
    l.textContent = it.label;
    b.append(l);
    if (it.key) {
      const k = document.createElement('kbd');
      k.textContent = it.key;
      b.append(k);
    }
    b.addEventListener('click', () => { closeMenu(); onPick?.(it); });
    m.append(b);
  }
  return m;
}

// zamykanie: klik poza menu, Esc (przed obsługą klawiszy strony), utrata fokusu okna
addEventListener('mousedown', (e) => { if (cur && !cur.el.contains(e.target)) closeMenu(); }, true);
addEventListener('keydown', (e) => {
  if (cur && e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); closeMenu(); }
}, true);
addEventListener('blur', closeMenu);
