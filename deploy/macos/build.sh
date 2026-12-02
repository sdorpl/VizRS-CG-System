#!/bin/sh
# Buduje paczkę macOS „VizRS Trio.app” w obrazie VizRS-Trio-<wersja>-macos-<arch>.dmg (PLAN-natywne-i-serwer N4.5;
# <arch> = arm64 na Apple Silicon, x86_64 na Intel – architektura maszyny budującej):
# okno natywne vizrs-shell i serwer vizrs obok niego w Contents/MacOS (okno szuka serwera obok siebie), ikona, Info.plist.
# Bez certyfikatu Apple Developer ID: podpis ad hoc (Apple Silicon wymaga podpisu), bez notaryzacji – Gatekeeper pyta
# przy pierwszym uruchomieniu (DOKUMENTACJA §12.2). Dane okna: ~/Library/Application Support/VizRS/data, logi: ~/Library/Logs/VizRS.
# Użycie: deploy/macos/build.sh ŚCIEŻKA/vizrs ŚCIEŻKA/vizrs-shell WERSJA [katalog-wyjściowy]
# Wymaga macOS (codesign, hdiutil).
set -e
HERE="$(cd "$(dirname "$0")" && pwd)"
VIZRS="$1"; SHELLBIN="$2"; VER="$3"; OUT="${4:-.}"
[ -x "$VIZRS" ] && [ -x "$SHELLBIN" ] && [ -n "$VER" ] || { echo "Użycie: $0 vizrs vizrs-shell wersja [wyjście]" >&2; exit 1; }
case "$VER" in *[!0-9A-Za-z.-]*|-*) echo "build.sh: zła wersja: $VER" >&2; exit 1 ;; esac
# Info.plist przyjmuje tylko liczby z kropkami: wydanie wstępne 26.12.1-rc1 → 26.12.1 (nazwa obrazu – pełna wersja)
NUM=${VER%%-*}
case "$NUM" in *[!0-9.]*|'') echo "build.sh: wersja bez części liczbowej: $VER" >&2; exit 1 ;; esac
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
STAGE="$OUT/VizRS-Trio-dmg"
APP="$STAGE/VizRS Trio.app"
rm -rf "$STAGE"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
install -m755 "$SHELLBIN" "$APP/Contents/MacOS/vizrs-shell"
install -m755 "$VIZRS" "$APP/Contents/MacOS/vizrs"
install -m644 "$HERE/../../source/shell/icons/icon.icns" "$APP/Contents/Resources/vizrs.icns"
YEAR=$(date +%Y)
cat > "$APP/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>pl</string>
  <key>CFBundleDisplayName</key><string>VizRS Trio</string>
  <key>CFBundleName</key><string>VizRS Trio</string>
  <key>CFBundleExecutable</key><string>vizrs-shell</string>
  <key>CFBundleIdentifier</key><string>pl.vizrs.Trio</string>
  <key>CFBundleIconFile</key><string>vizrs</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$NUM</string>
  <key>CFBundleVersion</key><string>$NUM</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.video</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSHumanReadableCopyright</key><string>Copyright (c) $YEAR sdorpl, licencja MIT</string>
</dict>
</plist>
P
plutil -lint "$APP/Contents/Info.plist"
# podpis ad hoc: najpierw serwer (zagnieżdżony program), potem cała paczka
codesign --force --sign - "$APP/Contents/MacOS/vizrs"
codesign --force --sign - --identifier pl.vizrs.Trio "$APP"
codesign --verify --deep --strict "$APP"
"$APP/Contents/MacOS/vizrs-shell" --version
ln -s /Applications "$STAGE/Applications"
case "$(uname -m)" in arm64) ARCH=arm64 ;; x86_64) ARCH=x86_64 ;; *) echo "nieznana architektura $(uname -m)" >&2; exit 1 ;; esac
DMG="$OUT/VizRS-Trio-$VER-macos-$ARCH.dmg"
rm -f "$DMG"
hdiutil create -volname "VizRS Trio $VER" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null
hdiutil verify "$DMG" >/dev/null
rm -rf "$STAGE"
echo "$DMG"
