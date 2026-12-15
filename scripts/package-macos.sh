#!/usr/bin/env bash
# Bungkus binary desktop Hakonfig (universal) menjadi Hakonfig.app + .dmg.
#
# Pakai:
#   scripts/package-macos.sh <version> <binary-universal> <outdir>
set -euo pipefail

VERSION="${1:?versi butuh}"
BIN="${2:?binary butuh}"
OUT="${3:?outdir butuh}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$OUT"

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
APP="$STAGE/Hakonfig.app"

mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
install -m 755 "$BIN" "$APP/Contents/MacOS/hakonfig"
install -m 644 "$ROOT/app/icons/icon.icns" "$APP/Contents/Resources/Icon.icns"
install -m 644 "$ROOT/LICENSE" "$APP/Contents/Resources/LICENSE"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Hakonfig</string>
  <key>CFBundleDisplayName</key><string>Hakonfig</string>
  <key>CFBundleIdentifier</key><string>dev.perogeremmer.hakonfig</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleExecutable</key><string>hakonfig</string>
  <key>CFBundleIconFile</key><string>Icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

ln -s /Applications "$STAGE/Applications"
DMG="$OUT/Hakonfig_${VERSION}_universal.dmg"
hdiutil create -volname "Hakonfig" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null
echo "$DMG"
