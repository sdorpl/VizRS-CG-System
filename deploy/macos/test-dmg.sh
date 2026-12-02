#!/bin/sh
# Obraz .dmg z dist/ na prawdziwym macOS – tak, jak użytkownik: montowanie, „VizRS Trio.app” skopiowana do katalogu
# programów (tu tymczasowego), okno z paczki bez --data i --vizrs (source/tests/e2e/native-smoke.js --installed),
# odmontowanie. Wspólny dla CI (shell-smoke) i wydania (release.yml – obraz, który trafia do wydania).
#   deploy/macos/test-dmg.sh   (z katalogu głównego repo; Node.js w PATH)
set -e
ARCH=$(uname -m)
DMG=$(ls dist/VizRS-Trio-*-macos-"$ARCH".dmg | head -1)
[ -f "$DMG" ] || { echo "brak dist/VizRS-Trio-*-macos-$ARCH.dmg" >&2; exit 1; }
MNT=$(mktemp -d); APPS=$(mktemp -d)
trap 'hdiutil detach "$MNT" -quiet >/dev/null 2>&1 || true; rm -rf "$APPS"' EXIT
hdiutil attach "$DMG" -nobrowse -readonly -mountpoint "$MNT" >/dev/null
[ -L "$MNT/Applications" ] || { echo "obraz bez skrótu do Applications" >&2; exit 1; }
cp -R "$MNT/VizRS Trio.app" "$APPS/"
APP="$APPS/VizRS Trio.app"
for f in vizrs vizrs-shell; do [ -x "$APP/Contents/MacOS/$f" ] || { echo "brak Contents/MacOS/$f" >&2; exit 1; }; done
codesign --verify --deep --strict "$APP"
[ "$(defaults read "$APP/Contents/Info" CFBundleIdentifier)" = pl.vizrs.Trio ] || { echo "zły CFBundleIdentifier" >&2; exit 1; }
node source/tests/e2e/native-smoke.js "$APP/Contents/MacOS/vizrs" "$APP/Contents/MacOS/vizrs-shell" --installed
echo "obraz .dmg: zamontowany, okno z paczki działa"
