// Strona startowa: poza HTML, bo CSP stron nie wpuszcza skryptów inline.
document.getElementById('outUrl').textContent = location.origin + '/output';
