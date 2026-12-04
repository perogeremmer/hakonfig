#!/usr/bin/env bash
# Tangkap ulang screenshot dokumentasi.
#
#   ./shot.sh                 # config asli di $HOME, tema terang
#   ./shot.sh --dark          # config asli, tema gelap (Providers + Pengaturan)
#   ./shot.sh --fresh         # HOME kosong: tampilan instalasi baru, semua layar
#   ./shot.sh --fresh --dark  # instalasi baru, tema gelap
#
# Koordinat diukur pada skala tampilan bawaan 1.15. Kalau skala bawaan di
# palette.rs berubah, ukur ulang: gear kanan atas, tiga baris kotak AKSI, dan
# tombol "‹ Providers" ikut bergeser.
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

cargo build -j 6 >/dev/null
pkill -x hakonfig-spike 2>/dev/null || true
sleep 0.4

DARK_ENV=(); [ "$DARK" = 1 ] && DARK_ENV=(SPIKE_DARK=1)
if [ -n "$HOME_DIR" ]; then
  env HOME="$HOME_DIR" "${DARK_ENV[@]}" ./target/debug/hakonfig-spike >/tmp/shot-app.log 2>&1 &
else
  env "${DARK_ENV[@]}" ./target/debug/hakonfig-spike >/tmp/shot-app.log 2>&1 &
fi
sleep 5

WIN=$(xdotool search --name "spike gpui-kit" | tail -1)
OUT="docs/fresh-install"
[ "$FRESH" = 0 ] && OUT="docs"
mkdir -p "$OUT"

click() { xdotool mousemove --window "$WIN" "$1" "$2"; sleep 0.3; xdotool click 1; sleep 1.5; }
grab() {
  local name="$1" path
  if [ "$FRESH" = 1 ]; then
    path="$OUT/fresh-$name"
    [ "$DARK" = 1 ] && path="$path-dark"
  elif [ "$name" = providers ]; then
    # README memakai nama lama: providers terang/gelap = ui-light / ui-dark.
    if [ "$DARK" = 1 ]; then path="$OUT/ui-dark"; else path="$OUT/ui-light"; fi
  else
    path="$OUT/ui-$name"
    [ "$DARK" = 1 ] && path="$path-dark"
  fi
  import -window "$WIN" "$path.png"
  echo "$path.png"
}

xdotool windowactivate "$WIN"; sleep 0.6

if [ "$FRESH" = 1 ]; then
  # HOME kosong: belum ada harness sama sekali → kartu onboarding di tengah.
  # Alurnya: onboarding → picker "Tambah harness baru" → pilih Pi → Pengaturan.
  grab providers
  click 736 505; grab picker
  click 600 334; grab harness
  click 1160 28; grab settings
  exit 0
fi

grab providers
if [ "$DARK" = 1 ]; then
  click 1160 28; grab settings      # tema gelap cukup dua layar ini
  exit 0
fi

# Kotak AKSI di layar Providers: Tambah provider / Diff / Riwayat.
# Tombol kembali ada di kiri atas setiap layar (330 90).
click 400 412; grab add-1
click 400 300; grab add-2
click 1130 784; grab add-3
click 330 90
click 400 473; grab diff
click 330 90
click 400 534; grab history
click 330 90
click 1160 28; grab settings
