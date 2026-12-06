#!/bin/sh
# Bramka języków interfejsu (VizRS CG System: strony serwera i okno Trio): każdy słownik `i18n-<język>.js` ma przekład każdego tekstu z polską literą
# (tools/i18n-extract.mjs check), a `data-langs` stron = polski + języki słowników. Plan: sdorpl/VizRS PLAN-i18n.md.
# Nowy język: słownik (i18n-extract.mjs missing / merge) i kod w data-langs stron.
set -e
cd "$(dirname "$0")/.."
DICTS="$(ls web/i18n-*.js | grep -v '/i18n\.js$')"
want="pl $(for d in $DICTS; do basename "$d" .js | sed 's/^i18n-//'; done | sort | tr '\n' ' ')"
bad=0
for d in $DICTS; do
  node tools/i18n-extract.mjs check "$d" web/trio.html web/trio web/index.html web/index.js web/ui-kit.html web/ui-kit.js web/login.html web/login.js web/dialogs.js web/ticker-items.js web/pack-ui.js web/artist.html web/artist.js web/output.html shell/src/menu.rs shell/src/tray.rs shell/src shell/ui/connect.html || bad=1
done
for p in web/index.html web/ui-kit.html web/login.html web/trio.html web/artist.html; do
  got="$(sed -n 's/.*<script src="\/i18n.js" data-langs="\([^"]*\)".*/\1/p' "$p")"
  got="pl $(echo "$got" | tr ' ' '\n' | grep -v '^pl$' | sort | tr '\n' ' ')"
  [ "$got" = "$want" ] || { echo "$p: data-langs=\"$got\" – słowniki: $want" >&2; bad=1; }
done
exit $bad
