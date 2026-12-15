#!/usr/bin/env bash
# Tangkap ulang screenshot dokumentasi.
#
#   ./shot.sh                 # config asli di $HOME, tema terang
#   ./shot.sh --dark          # config asli, tema gelap (Providers + Pengaturan)
#   ./shot.sh --fresh         # HOME kosong: tampilan instalasi baru
#   ./shot.sh --fresh --dark  # instalasi baru, tema gelap
#
# Koordinat TIDAK ditulis mati di sini: layout berubah tiap revamp, jadi
# posisi tombol dicari dari tangkapan layar (warna brand_soft untuk ikon AKSI,
# warna surface untuk kartu). Cara ini yang dipakai selama revamp dan tahan
# perubahan tata letak.
set -euo pipefail
cd "$(dirname "$0")"

FRESH=0; DARK=0; HOME_DIR=""
for arg in "$@"; do
  case "$arg" in
    --fresh) FRESH=1; HOME_DIR=$(mktemp -d) ;;
    --dark)  DARK=1 ;;
    *) echo "argumen tidak dikenal: $arg" >&2; exit 2 ;;
  esac
done

cargo build -j 6 -p hakonfig >/dev/null
pkill -x hakonfig 2>/dev/null || true
sleep 0.4

DARK_ENV=(); [ "$DARK" = 1 ] && DARK_ENV=(HAKONFIG_DARK=1)
if [ -n "$HOME_DIR" ]; then
  env HOME="$HOME_DIR" "${DARK_ENV[@]}" ../target/debug/hakonfig >/tmp/shot-app.log 2>&1 &
else
  env "${DARK_ENV[@]}" ../target/debug/hakonfig >/tmp/shot-app.log 2>&1 &
fi
sleep 5

PID=$(pgrep -x hakonfig | head -1)
WIN=$(xdotool search --pid "$PID" | tail -1)
OUT="docs"
if [ "$FRESH" = 1 ]; then OUT="docs/fresh-install"; fi
mkdir -p "$OUT"

click() { xdotool mousemove --window "$WIN" "$1" "$2"; sleep 0.35; xdotool click 1; sleep 1.8; }
grab()  { import -window "$WIN" "$OUT/$1.png"; echo "$OUT/$1.png"; }

xdotool windowactivate "$WIN"; sleep 0.6

# Cari posisi ikon AKSI (Tambah provider / Riwayat) dari tangkapan layar.
# Ikon itu diisi warna brand_soft (247,229,232) pada tema terang.
find_actions() {
  python3 - "$1" <<'PY'
import sys
from PIL import Image
im = Image.open(sys.argv[1]).convert('RGB')
pts = [(x, y) for x in range(270, 1180) for y in range(56, 820)
       if im.getpixel((x, y)) == (247, 229, 232)]
boxes = []
xs = sorted(set(p[0] for p in pts))
for i, x in enumerate(xs):
    if boxes and x - boxes[-1][1] <= 6:
        boxes[-1][1] = x
    else:
        boxes.append([x, x])
out = []
for x0, x1 in boxes:
    sel = [p for p in pts if x0 <= p[0] <= x1]
    ys = sorted(set(p[1] for p in sel))
    rows = []
    for y in ys:
        if rows and y - rows[-1][1] <= 4:
            rows[-1][1] = y
        else:
            rows.append([y, y])
    for y0, y1 in rows:
        out.append((x0, x1, y0, y1))
# Ikon AKSI: kotak brand_soft yang kecil (ikon 28-32 px), bukan kotak lebar
# (hover kartu atau panel lain). Ambil baris paling bawah yang punya >=2 ikon.
icons = [o for o in out if 24 <= (o[1] - o[0]) <= 70 and (o[3] - o[2]) <= 40]
if icons:
    bottom = max(o[3] for o in icons)
    acts = sorted(o for o in icons if o[3] == bottom)
    if len(acts) >= 2:
        print(f"{acts[0][0] + (acts[0][1] - acts[0][0]) // 2} {acts[0][2] + (acts[0][3] - acts[0][2]) // 2}")
        print(f"{acts[1][0] + (acts[1][1] - acts[1][0]) // 2} {acts[1][2] + (acts[1][3] - acts[1][2]) // 2}")
PY
}

import -window "$WIN" /tmp/shot-cur.png
read -r ADD_X ADD_Y <<<"$(find_actions /tmp/shot-cur.png | head -1)"
read -r HIST_X HIST_Y <<<"$(find_actions /tmp/shot-cur.png | tail -1)"


# Salin ke screenshot landing (README repo). Nama file di sana stabil:
# home/add/providers/history/settings/dark.
publish() {
  case "$FRESH$DARK" in
    00) cp docs/ui-light.png ../../docs/screenshots/providers.png
        cp docs/ui-add-1.png ../../docs/screenshots/add.png
        cp docs/ui-history.png ../../docs/screenshots/history.png
        cp docs/ui-settings.png ../../docs/screenshots/settings.png ;;
    10) cp docs/fresh-install/fresh-providers.png ../../docs/screenshots/home.png
        mkdir -p ../../docs/fresh-install
        cp docs/fresh-install/*.png ../../docs/fresh-install/ ;;
    01) cp docs/ui-dark.png ../../docs/screenshots/dark.png ;;
  esac
}

if [ "$FRESH" = 1 ]; then
  # HOME kosong: belum ada harness → kartu onboarding, picker, lalu Pengaturan.
  grab fresh-providers
  click 736 505; grab fresh-picker
  click 600 334; grab fresh-harness
  click 1160 28; grab fresh-settings
  publish
  exit 0
fi

if [ "$DARK" = 1 ]; then
  grab ui-dark
  click 1160 28; grab ui-settings-dark
  publish
  exit 0
fi

grab ui-light

click "$ADD_X" "$ADD_Y"; grab ui-add-1     # kotak AKSI → Tambah provider
click 400 347; grab ui-add-2               # pilih preset
click 1130 784; grab ui-add-3              # lanjut ke model
click 390 100                              # ‹ Providers
click "$HIST_X" "$HIST_Y"; grab ui-history
click 390 100
click 1160 28; grab ui-settings
publish
