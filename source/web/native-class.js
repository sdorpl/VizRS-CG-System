// W oknie natywnym (vizrs-shell, VizRS CG Artist) klasa `native` na <html> przed pierwszym rysowaniem;
// osobny plik, bo CSP stron nie wpuszcza skryptów inline.
if (window.__vizrsShell) document.documentElement.classList.add('native');
