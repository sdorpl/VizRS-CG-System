#!/bin/sh
# Buduje pakiet Fedora/openSUSE vizrs-<wersja>-1.x86_64.rpm z gotowych binarek – ta sama zawartość co .deb
# (deploy/deb/build.sh): serwer vizrs, okno natywne vizrs-shell, skrypt okna, skróty w menu, ikona, usługa systemd (wyłączona).
# Artist to osobny pakiet VizRS CG Artist. Paczka dla VizRS AppManagera (instalacja systemowa przez dnf / zypper).
# Użycie: deploy/rpm/build.sh ŚCIEŻKA/vizrs ŚCIEŻKA/vizrs-shell WERSJA [katalog-wyjściowy]
# Wymaga rpmbuild (Ubuntu: apt install rpm). Binarki z Ubuntu 22.04 (glibc 2.35) działają na Fedorze 36+ i openSUSE 15.5+.
set -e
HERE="$(cd "$(dirname "$0")" && pwd)"
VIZRS="$(realpath "$1")"; SHELLBIN="$(realpath "$2")"; VER="$3"; OUT="$(realpath -m "${4:-.}")"
[ -x "$VIZRS" ] && [ -x "$SHELLBIN" ] && [ -n "$VER" ] || { echo "Użycie: $0 vizrs vizrs-shell wersja [wyjście]" >&2; exit 1; }
# rpm nie dopuszcza „-” w Version: wydanie wstępne 26.12.1-rc1 → 26.12.1~rc1 (starsze od 26.12.1)
RPMVER=$(printf %s "$VER" | tr - '~')
case "$RPMVER" in *[!0-9A-Za-z.~]*|'') echo "build.sh: zła wersja: $VER" >&2; exit 1 ;; esac
mkdir -p "$OUT"
TOP="$(mktemp -d)"; trap 'rm -rf "$TOP"' EXIT
R="$TOP/root"
mkdir -p "$R/usr/bin" "$R/usr/lib/vizrs" "$R/usr/share/applications" "$R/usr/share/icons/hicolor/scalable/apps" \
  "$R/usr/share/icons/hicolor/256x256/apps" "$R/usr/lib/systemd/system" "$R/usr/share/doc/vizrs"
install -m755 "$VIZRS" "$SHELLBIN" "$R/usr/bin/"
install -m644 "$HERE/../vizrs.svg" "$R/usr/share/icons/hicolor/scalable/apps/vizrs.svg"
install -m644 "$HERE/../vizrs-256.png" "$R/usr/share/icons/hicolor/256x256/apps/vizrs.png"
cat > "$R/usr/lib/vizrs/vizrs-window" <<'S'
#!/bin/sh
: "${VIZRS_DATA:=${XDG_DATA_HOME:-$HOME/.local/share}/vizrs}"
export VIZRS_DATA
mkdir -p "$VIZRS_DATA"
exec /usr/bin/vizrs-shell --vizrs /usr/bin/vizrs "$@"
S
chmod 755 "$R/usr/lib/vizrs/vizrs-window"
desktop() { # plik nazwa opis argumenty [NoDisplay]
  cat > "$R/usr/share/applications/$1.desktop" <<D
[Desktop Entry]
Type=Application
Name=$2
Comment=$3
Exec=/usr/lib/vizrs/vizrs-window $4
Icon=vizrs
Terminal=false
Categories=AudioVideo;Video;
StartupWMClass=vizrs-shell
D
  [ -z "$5" ] || echo "NoDisplay=true" >> "$R/usr/share/applications/$1.desktop"
}
desktop vizrs-trio "VizRS Trio" "Playout grafiki CG na żywo" trio
desktop vizrs-trio-zdalnie "VizRS Trio – serwer zdalny" "Trio sterujące serwerem VizRS na VPS (adres i token)" connect
desktop vizrs-shell "VizRS" "Okno natywne VizRS" trio hidden
{ echo "# Usługa VizRS z pakietu vizrs – włączenie: systemctl edit vizrs (VIZRS_TOKEN), systemctl enable --now vizrs"
  sed -e 's#/opt/vizrs/vizrs#/usr/bin/vizrs#' -e '1,/^\[Unit\]/{/^#/d}' "$HERE/../vizrs.service"; } > "$R/usr/lib/systemd/system/vizrs.service"
cp "$HERE/../../CHANGELOG.md" "$R/usr/share/doc/vizrs/changelog"
cat > "$TOP/vizrs.spec" <<SPEC
Name: vizrs
Version: $RPMVER
Release: 1
Summary: grafika telewizyjna CG na żywo (Trio) dla OBS
License: MIT
URL: https://github.com/sdorpl/VizRS-CG-System
BuildArch: x86_64
Requires: webkit2gtk4.1, gtk3
Recommends: libayatana-appindicator-gtk3, hunspell-pl
AutoReqProv: no
%description
VizRS wydaje strony grafiki na antenę (Trio); sceny projektuje VizRS CG Artist.
Wyjście to przezroczysta strona 1920x1080 dla źródła Przeglądarka w OBS, vMix, Tricaster.
%install
cp -a $R/. %{buildroot}/
%post
getent passwd vizrs >/dev/null || useradd --system --home-dir /var/lib/vizrs --create-home --shell /sbin/nologin vizrs || true
command -v systemctl >/dev/null && systemctl daemon-reload >/dev/null 2>&1 || true
command -v update-desktop-database >/dev/null && update-desktop-database -q /usr/share/applications || true
%preun
if [ "\$1" = 0 ] && command -v systemctl >/dev/null; then systemctl disable --now vizrs >/dev/null 2>&1 || true; fi
%files
%attr(755,root,root) /usr/bin/vizrs
%attr(755,root,root) /usr/bin/vizrs-shell
%attr(755,root,root) /usr/lib/vizrs/vizrs-window
/usr/share/applications/vizrs-trio.desktop
/usr/share/applications/vizrs-trio-zdalnie.desktop
/usr/share/applications/vizrs-shell.desktop
/usr/share/icons/hicolor/scalable/apps/vizrs.svg
/usr/share/icons/hicolor/256x256/apps/vizrs.png
/usr/lib/systemd/system/vizrs.service
%doc /usr/share/doc/vizrs/changelog
SPEC
rpmbuild --quiet --define "_topdir $TOP/build" --define "_build_id_links none" -bb "$TOP/vizrs.spec"
cp "$TOP"/build/RPMS/x86_64/vizrs-*.rpm "$OUT/vizrs-$VER-1.x86_64.rpm"
echo "$OUT/vizrs-$VER-1.x86_64.rpm"
