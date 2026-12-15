#!/usr/bin/env bash
# Bungkus binary desktop Hakonfig menjadi paket .deb.
#
# Pakai:
#   scripts/package-linux.sh <version> <binary> <outdir> [arch]
set -euo pipefail

VERSION="${1:?versi butuh}"
BIN="${2:?binary butuh}"
OUT="${3:?outdir butuh}"
ARCH="${4:-amd64}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$OUT"

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT

install -Dm755 "$BIN" "$STAGE/usr/bin/hakonfig"
install -Dm644 "$ROOT/app/icons/128x128@2x.png" \
  "$STAGE/usr/share/icons/hicolor/256x256/apps/hakonfig.png"
install -Dm644 "$ROOT/app/icons/128x128.png" \
  "$STAGE/usr/share/icons/hicolor/128x128/apps/hakonfig.png"
install -Dm644 "$ROOT/app/icons/32x32.png" \
  "$STAGE/usr/share/icons/hicolor/32x32/apps/hakonfig.png"
install -Dm644 "$ROOT/LICENSE" "$STAGE/usr/share/doc/hakonfig/copyright"
install -d "$STAGE/usr/share/applications"

cat > "$STAGE/usr/share/applications/hakonfig.desktop" <<'DESKTOP'
[Desktop Entry]
Name=Hakonfig
Comment=Manage AI coding harness provider configs
Exec=hakonfig
Icon=hakonfig
Terminal=false
Type=Application
Categories=Development;Utility;
DESKTOP

install -d "$STAGE/DEBIAN"
SIZE="$(du -sk "$STAGE/usr" | cut -f1)"
cat > "$STAGE/DEBIAN/control" <<CONTROL
Package: hakonfig
Version: ${VERSION}
Architecture: ${ARCH}
Installed-Size: ${SIZE}
Depends: libc6, libxcb1, libxkbcommon0, libxkbcommon-x11-0
Section: devel
Priority: optional
Maintainer: perogeremmer <https://github.com/perogeremmer/hakonfig>
Homepage: https://github.com/perogeremmer/hakonfig
Description: Manage AI coding harness provider configs (native desktop UI)
CONTROL

# Hakonfig butuh GTK? Tidak: renderer-nya GPUI + wgpu, dependency cukup yang
# tercantum di Depends di atas.

DPKG_OUT="$OUT/Hakonfig_${VERSION}_${ARCH}.deb"
dpkg-deb --build --root-owner-group "$STAGE" "$DPKG_OUT"
echo "$DPKG_OUT"
